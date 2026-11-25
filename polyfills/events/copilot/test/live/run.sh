#!/bin/sh
# A live run of mcp-events in the real Copilot CLI TUI, on this machine, with no GitHub sign-in:
# an isolated HOME (nothing of yours is read or written), the scripted fake model, the fixture
# events server, and a pseudo-terminal that types, answers Copilot's two prompts and the plugin's
# question about the watch, emits an event
# while the session is idle, and saves screen snapshots. See docs/live-run.md.
#
#   sh test/live/run.sh [out-dir]
#
# Needs: Node 22.18+, Python 3 with pyte (pip install pyte; PYTHON names another python), and npm access to fetch @github/copilot.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/mcp-events-copilot-live.XXXXXX")
out=${1:-$tmp/out}
version=${COPILOT_VERSION:-1.0.115}
port=${FAKE_MODEL_PORT:-18555}
model=

# On any exit, failures included: stop the stand-in model, keep the screens and the two logs (in
# the out-dir), and remove the rest of the run's folder, an npm-installed Copilot and its cache
# among it (about 740 MB). With the out-dir inside that folder, only the out-dir stays.
cleanup() {
  if [ -n "$model" ]; then kill "$model" 2>/dev/null || true; wait "$model" 2>/dev/null || true; fi
  mkdir -p "$out"
  cp "$tmp/home/.copilot/mcp-events/mcp-events.log" "$out/mcp-events.log" 2>/dev/null || true
  cp "$tmp/model.log" "$out/model.log" 2>/dev/null || true
  rm -rf "${tmp:?}/cli" "${tmp:?}/npm" "${tmp:?}/home" "${tmp:?}/work"
  case "$out" in
    "$tmp"/*) ;;
    *) rm -rf "${tmp:?}" ;;
  esac
}
trap cleanup EXIT
# dash, /bin/sh on Linux, doesn't run the EXIT trap when a signal ends the script: exit on them, so it does.
trap 'exit 130' INT
trap 'exit 143' TERM

export HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/home/.config" XDG_CACHE_HOME="$tmp/home/.cache" \
  XDG_DATA_HOME="$tmp/home/.local/share" XDG_STATE_HOME="$tmp/home/.local/state" \
  COPILOT_HOME="$tmp/home/.copilot" GH_CONFIG_DIR="$tmp/home/.config/gh" npm_config_cache="$tmp/npm" \
  COPILOT_AUTO_UPDATE=false COPILOT_OFFLINE=true COPILOT_PROVIDER_BASE_URL="http://127.0.0.1:$port/v1" \
  COPILOT_MODEL=gpt-4.1 COPILOT_PROVIDER_API_KEY=none
unset GH_TOKEN GITHUB_TOKEN COPILOT_GITHUB_TOKEN || true
mkdir -p "$COPILOT_HOME" "$tmp/work"

npm install --silent --prefix "$tmp/cli" "@github/copilot@$version" >/dev/null
export PATH="$tmp/cli/node_modules/.bin:$PATH"
copilot --version

work=$(cd "$tmp/work" && pwd -P)
printf '{ "trustedFolders": ["%s"] }\n' "$work" > "$COPILOT_HOME/config.json"
: > "$tmp/upstream.jsonl"
node -e 'const [f, fx, up, log] = process.argv.slice(1); require("fs").writeFileSync(f, JSON.stringify({ mcpServers: { tickets: { type: "local", command: process.execPath, args: ["--no-warnings", fx], env: { FIXTURE_UPSTREAM: up, FIXTURE_LOG: log, FIXTURE_POLL_MS: "300" } } } }))' \
  "$COPILOT_HOME/mcp-config.json" "$root/../claude-code/test/fixture-events-server.ts" "$tmp/upstream.jsonl" "$tmp/fixture.jsonl"

FAKE_MODEL_LOG="$tmp/model.log" PORT=$port node "$here/fake-model.mjs" &
model=$!

sed -e "s|@PLUGIN@|$root/plugin|" -e "s|@WORK@|$work|" -e "s|@UPSTREAM@|$tmp/upstream.jsonl|" "$here/events-tui.json" > "$tmp/scenario.json"
"${PYTHON:-python3}" "$here/pty-run.py" "$root/../claude-code/tools/pty-drive.py" "$tmp/scenario.json" "$out"
echo "screens, the extension's log (mcp-events.log) and what Copilot sent the model (model.log): $out"

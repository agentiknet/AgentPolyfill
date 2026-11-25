# Live runs in Copilot CLI and VS Code

## In Copilot CLI

25 November 2026, macOS, GitHub Copilot CLI 1.0.115 (npm `@github/copilot`),
the plugin at 0.1.0, in the real TUI.

**How it was run.** As in [mcp-events' live run](../../../events/copilot/docs/live-run.md#how-it-was-run-without-a-github-sign-in):
Copilot offline (`COPILOT_OFFLINE=true`) with a scripted stand-in model on
127.0.0.1, which called the tools the script named, so this shows Copilot's
side of each step, not a model's choices. `HOME`, the XDG folders and
`COPILOT_HOME` were a throwaway folder, and `GH_TOKEN`, `GITHUB_TOKEN` and
`COPILOT_GITHUB_TOKEN` were unset: nothing of the user's `~/.copilot` was
read or written, and there was no GitHub sign-in. A pseudo-terminal typed the
message and answered the prompts
([`../../../events/claude-code/tools/pty-drive.py`](../../../events/claude-code/tools/pty-drive.py)).
The scenario for this run wasn't kept; the screens below are from its
record. neon.com's catalog and cards were the real, published ones.

**1. Copilot's tool prompt, before the read-only `discover_mcp_servers`.**
Copilot CLI asked before this tool, though it is marked read-only:

```
○ discover_mcp_servers (MCP: mcp-server-cards) · domain: "neon.com"
discover_mcp_servers
…
Do you want to use this tool?
❯ 1. Yes
↑/↓ to navigate · enter to select · esc to cancel
```

**2. Discovery, then the add: Copilot's tool prompt, then the plugin's form.**
Answered **Yes** to each tool prompt. The plugin's form, as Copilot drew it
(the throwaway home's path shortened):

```
● discover_mcp_servers (MCP: mcp-server-cards) · domain: "neon.com" Discovery for https://neon.com (MCP Server Cards, SEP-2127; AI Catalog v0.9)
○ add_mcp_server (MCP: mcp-server-cards) · https://neon.com/docs/mcp · domain: "neon.com", identifier: "urn:air:neon.com:mcp:neon-docs", url: "…
mcp-server-cards needs information.
neon.com: add the MCP server "neon-docs" to Copilot?
It connects to the host neon.com
URL: https://neon.com/docs/mcp (streamable HTTP)
Headers: none
From the Server Card com.neon/docs-mcp, listed in https://neon.com's catalog.
Written to (throwaway home)/.copilot/mcp-config.json (all your projects).
To undo: copilot mcp remove neon-docs
Your answer:
❯ Don't add it
  Add it
↑/↓ select · enter accept · ctrl+d decline · esc cancel
```

**3. Added.** Answered **Add it**:

```
● add_mcp_server (MCP: mcp-server-cards) · https://neon.com/docs… Added "neon-docs" (https://neon.com/docs/mcp) to …
● RESULT: Added "neon-docs" (https://neon.com/docs/mcp) to (throwaway home)/.copilot/mcp-config.json with copilot mcp add, from the Server Card com.neon/docs-mcp,
  listed in https://neon.com's catalog. To remove it: copilot mcp remove neon-docs
  Copilot connects new servers after /mcp reload, or in the next session. If the server asks for a sign-in, Copilot offers it then (/mcp auth
  neon-docs).
```

`neon-docs` was then in the throwaway home's `mcp-config.json`, written by
`copilot mcp add`.

**Also seen, recorded here in words only:** in `copilot -p`, with
`--allow-all-tools` and with `--yolo`, Copilot declined the plugin's form and
nothing was written.

## In VS Code

VS Code 1.147.0's Copilot harness, in the same throwaway VS Code profile as
mcp-events' VS Code run, signed in by the user themselves
([who, how, and which profile](../../../events/copilot/docs/live-run.md#in-vs-code)),
with GitHub's Claude Haiku 4.5. The plugin was installed from a clone as a
marketplace into that profile's throwaway `COPILOT_HOME`; the user's real
`~/.copilot` was neither read nor written.

- `discover_mcp_servers` for neon.com ran with no prompt: VS Code's harness
  runs a read-only tool without asking, unlike Copilot CLI above.
- `add_mcp_server` stopped at VS Code's tool prompt ("Allow tool from
  mcp-server-cards?"), answered **Allow in this Session**.
- VS Code then showed the plugin's form, headed "Your answer", with the
  question and the two choices, **Don't add it** first. It ran the
  question's lines together in one paragraph.
- **Add it** wrote `neon-docs` to that `mcp-config.json`. The harness's log
  recorded the request as `Elicitation request: … mode=form,
  source=mcp-server-cards`.

## Not run

- A server added through `ard_search` (the [ARD form](../../../ard/copilot/docs/live-run.md)
  shares this add flow).
- The form under `--yolo`, allow-all or autopilot in the interactive session.
- Windows and Linux in the real TUI (the tests run on Linux in CI).

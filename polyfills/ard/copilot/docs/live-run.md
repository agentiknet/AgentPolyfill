# A live run in Copilot CLI

25 November 2026, macOS, GitHub Copilot CLI 1.0.115 (npm `@github/copilot`),
the plugin at 0.1.0, in the real TUI.

**How it was run.** As in [mcp-events' live run](../../../events/copilot/docs/live-run.md#how-it-was-run-without-a-github-sign-in):
Copilot offline with a scripted stand-in model on 127.0.0.1, which called the
tools the script named, so this shows Copilot's side of each step, not a
model's choices. `HOME`, the XDG folders and `COPILOT_HOME` were a throwaway
folder, with no GitHub sign-in; nothing of the user's `~/.copilot` was read
or written. A pseudo-terminal typed the messages and answered the prompts.
The scenario for this run wasn't kept; the screens below are from its record.

**The registry was this repository's demo registry** on 127.0.0.1
([`../../claude-code/demo/registry.mjs`](../../claude-code/demo/registry.mjs)),
so no query left the machine. No other registry was searched (contract rule
3 isn't met for search: [conformance](conformance.md#against-someone-elses-server-contract-rule-3)).

**1. A search: Copilot's tool prompt, then the plugin's form.** After
Copilot's tool prompt (answered **Yes**), the plugin's form, as Copilot drew
it:

```
○ ard_search (MCP: ard-discovery) · check why my CI build failed · query: "check why my CI build failed", registry: "http://127.0.0.1:9011"
ard-discovery needs information.
127.0.0.1:9011: send this search to http://127.0.0.1:9011/search, and to up to three registries it refers to?
Query: "check why my CI build failed"
A registry is a service someone else runs, and it sees the query.
Your answer:
❯ Don't send it
  Send the search
↑/↓ select · enter accept · ctrl+d decline · esc cancel
```

**2. The results.** Answered **Send the search**. Each result was checked
against its publisher's own catalog (part of the answer):

```
   2. Netlify MCP Server
      identifier: urn:air:netlify.com:mcp:netlify
      found in: http://127.0.0.1:9011/search (the finder's relevance 17)
      …
      publisher: CONFIRMED: netlify.com's own catalog (https://netlify.com/.well-known/ai-catalog.json) lists this server
      name: com.netlify/mcp  version: 1.22.1  title: Netlify
      …
      remote #0: streamable-http https://mcp.netlify.com/mcp
```

Buildkite, the first result, was confirmed the same way by buildkite.com's
catalog.

**Also seen, recorded here in words only:**

- `ard_discover` for buildkite.com read `ai-catalog.json` and `ard.json`, one
  entry each, and returned Buildkite's valid card.
- A search with no registry named or set was refused, naming
  `ARD_DISCOVERY_REGISTRY`, and nothing was sent.

## Not run

- A search to a public registry, and an add through `ard_search`, in Copilot
  itself. The add form is the Server Cards form, which was run
  ([its record](../../../server-cards/copilot/docs/live-run.md)); the tests
  cover both over stdio.
- A search or an add in VS Code. The plugin's server loaded in VS Code
  1.147.0's Copilot harness.
- The search form under `copilot -p`, `--yolo`, allow-all or autopilot.

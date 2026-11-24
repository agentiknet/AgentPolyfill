# Interop: Events servers written by others

25 November 2026, macOS, Node 22.23. Each run drives the extension as Copilot
starts it (a child process with `SESSION_ID`, joining through a stand-in for
`@microsoft/copilot-sdk/extension` that records each `session.send`), with the
server in a throwaway `COPILOT_HOME`'s `mcp-config.json`, as
`copilot mcp add` writes it. The runner is
[`test/interop/run.ts`](../test/interop/run.ts). The live run in Copilot itself
is [`live-run.md`](live-run.md).

| Server | Who wrote it | Ran | Result |
|---|---|---|---|
| [NHTanvir/hookbench](https://github.com/NHTanvir/hookbench) reference server (`hookbench serve`), at `0df78ef871` | NHTanvir | yes, locally | 7 of 7 |
| [`servers/event-feeds`](../../../../servers/event-feeds) (this repository), the hosted copy | this repository | yes | 3 of 3 |
| [hookdeck/mcp-events-outpost-demo](https://github.com/hookdeck/mcp-events-outpost-demo) | Hookdeck | no: run for the Codex form against the same shared client ([its interop](../../codex/docs/interop.md#mcp-events-outpost-demo)) | n/a |

## hookbench

`hookbench serve --allow-loopback-callbacks` (its strict defaults refuse a
callback on 127.0.0.1), events fired with `hookbench fire`. hookbench has no
dependencies; its committed `dist/` was read before it was run (no child
processes, no file writes outside its `check` command, loopback only). The
server's entry gave it its dev token as a header, as a user would with
`copilot mcp add --header`.

```
HOOKBENCH=<checkout> node --no-warnings test/interop/run.ts hookbench
pass  discovery: events/list over Streamable HTTP, protocol 2026-07-28, the extension declared  (ticket.created, build.finished, alert.fired)
pass  watch: ticket.created {priority: high} by webhook, build.finished {branch: main} by push  (w-e65ca5 webhook, w-0d712a push)
pass  webhook delivery: signed by the server, verified, stored, and the session woken with ids only
pass  filtering: a ticket that does not match the watch's arguments does not arrive
pass  push delivery and routing headers: build.finished {branch: main} over events/stream (Mcp-Param-Branch)
pass  termination: the server ends build.finished subscriptions; the watch is removed and the session told  (notice: [mcp-events] Watch w-0d712a (hookbench · build.finished) ended: the server ended the subscription (error -32024 (forbidd)
pass  unwatch: the webhook subscription is ended with events/unsubscribe
```

The webhook watch went to the extension's own receiver through
`MCP_EVENTS_PUBLIC_URL` on loopback (`MCP_EVENTS_DEV=1` allows plain http
there, for tests only), not through a relay.

## event-feeds

```
node --no-warnings test/interop/run.ts feeds
pass  discovery: the hosted event-feeds server lists its event types
pass  a demo button, watched by poll
pass  a press wakes the session; get_event returns it
```

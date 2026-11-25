# Hosts and forms we built and don't ship

We tried these polyfills in more hosts than the README lists. Some forms were
built, tested against fixtures, and then left out, because the host gave a
plugin no way to do what the spec asks of a client, or because the form only
worked through a workaround. This page says what was missing in each, and
what would change the answer.

Each entry describes the host as we found it, in the version named, in
November 2026. Hosts change quickly, so check the host's own documentation
before relying on any of this. None of the code described here is on the
main branch. The Muse Code and resource-links work is in unmerged branches of
this repository, the removed Claude Code Skills form is in its history, and
the rest was never published.

The bar is the [polyfill contract](polyfill-contract.md), plus two rules we
hold every form to:

- The host's own way of asking the person is the security boundary. A
  polyfill never approves a step for you, and never invents its own substitute
  for the host's question.
- A host primitive is used for what the host documents it for. A form that
  only works by leaning on a quirk isn't shipped.

## Muse Code

Tried with Muse Code 1.4.25. Forms built: Events, Skills, Server Cards, ARD.
None is shipped.

What a plugin can do there: bring an MCP server, hooks and skills. Muse reads
a Codex marketplace, and holds a plugin's servers and hooks back until you
approve them.

What was missing:

- **No way for a plugin to ask you.** Muse's MCP client declares no
  capabilities, so a plugin's server can't show a form (MCP elicitation). A
  tool call that isn't read-only goes to Muse's approval judge, which is a
  model: it may approve the call with nobody asked, and the card it shows when
  it does ask names the tool, not its arguments. A hook's `ask` goes to the
  same judge.
- **No way for a plugin to start a turn in an idle session.** New events could
  only reach the session with your next message.
- **No way for a plugin to add an MCP server.**

What we built instead, and why it isn't here: the forms took consent as a
phrase you type, checked by a `UserPromptSubmit` hook, and handed you a
`muse mcp add` command to run yourself. That is a substitute for the host's
question, not the host's question. The phrase was checked against the ways a
model can put text into a session through Muse itself (a scheduled prompt, a
monitor, a subagent, a message from another session, a goal, a workflow):
none of them ran the hook. It was never checked against a model that uses its
shell or file tools: one that writes the approval record, a plain file in the
plugin's data folder, or runs the hook's script, or runs `muse mcp add`
itself. Without a question before a search, the ARD form had no registry
search at all. No run used a real model.

What would change it: MCP elicitation in Muse's client, or an approval that a
person always answers and that shows the call's arguments; and a documented
way for a plugin to start a turn.

## Grok Bot

Looked at with Grok Bot 1.3.0. Pieces built: Events, Skills, a Server Cards
helper. None is shipped, and none was run against a live Grok Bot.

What a plugin can do there: a plugin is an uploaded zip of skills and an MCP
connector's address. No third-party code runs in the Bot. A routine can be
started by a webhook. There is no API that adds a connector.

What was missing: anywhere for the client side of an extension to run.

What we built instead, and why it isn't here: a Cloudflare Worker you host
that watches events and starts a routine run for each one, and that is also a
remote MCP server offering the watch tools and the Skills extension as plain
tools. That is a gateway, the weaker form the README describes under "Other
hosts", not a polyfill:

- The Worker is the client. It can't see or control what the Bot's model has
  in context, what its other connectors do, or what you are asked.
- Skills came back as tool results with no question before a load, so the
  rules in SEP-2640 that need the person's approval for each skill, and
  before a read from another server, couldn't be met.
- It added things no spec defines: a `routine` argument, its own event
  envelope, and limits on runs.
- Events were pushed into a run with their content, not fetched by the model
  as a tool result.
- The Worker's access key went into the plugin zip a team shares.

What would change it: a plugin runtime in Grok Bot, or the extensions in Grok
Bot itself.

## Grok Build

Tried with Grok Build 1.0.92. Forms built: Events, Skills, Server Cards, ARD.
Events and Skills are not shipped. Server Cards and ARD are on hold.

What a plugin can do there: bring an MCP server and hooks. Grok shows a
server's form (MCP elicitation), tells the server which session it serves
(`GROK_SESSION_ID`), and has `grok mcp add`.

**Events.** Grok gives a plugin no way to start a turn. The form's wake had
the model start Grok's `monitor` tool on a command that prints one line per
new event, since each line a monitor prints becomes a message in the session;
where no monitor ran, a `Stop` hook handed the waiting lines over when a turn
ended. A wake that depends on the model choosing to start a monitor, and on a
Stop hook used to deliver messages, is a workaround. What would change it: a
way for a plugin to start a turn in an idle session, marked as the plugin's.

**Skills.** Grok's skill names can't carry a server, so served skills couldn't
be in Grok's own skill list and were reachable only through the plugin's
tools. The form asked before each load with Grok's form, but it had nothing
that could ask before a read from another server (SEP-2640's rule X8) or
refuse a plain resource read of a loaded skill's files (V4), and it didn't
say so. What would change it: a hook that can put another server's resource
read to the person, and a way for a plugin to add an entry to Grok's skill
list that names its server.

**Server Cards and ARD.** The design is sound: Grok's form asks, and only an
accepted choice adds a server with `grok mcp add`. They are on hold because
they have no table of the spec's client rules, the Server Cards form names
no spec revision, and neither was run against a server someone else wrote. One host point to note:
`grok mcp add` replaces a server of the same name without asking.

No run used a real model.

## OpenClaw

Tried with OpenClaw 2026.11.8. Forms built: Events, Skills, Server Cards, ARD.
Events is not shipped. The other three are on hold.

What a plugin can do there: run a service inside the Gateway, register tools,
put a tool call to OpenClaw's own approval, and start a turn in a session.
OpenClaw ships an Events plugin of its own, off by default, which takes
webhook delivery and runs an Automation for each event.

**Events.** The form covered push and poll and left webhooks to OpenClaw's own
plugin. It isn't shipped for two reasons:

- It stood down by delivery mode, not by server or event type, because a
  plugin can't ask which event types OpenClaw's own plugin has taken. An event
  type that offers both webhook and push could end up in an Automation and in
  a watch at once.
- For a session you drive from a client, OpenClaw refuses a plugin's turn
  once the client disconnects. The form captured the session's event target
  during your own turns and woke the session with it anyway. A polyfill
  doesn't work around the host's own decision.

What would change it: a way for a plugin to ask which servers and event types
OpenClaw's Events plugin handles, and a supported way to deliver a message to
the session that set a watch. Or push and poll in OpenClaw's own plugin.

**Skills, Server Cards and ARD.** On hold: none has a table of the spec's
client rules or a run against a server someone else wrote, and the Skills
form isn't finished. Two things to settle before they could ship: the Skills
form adds its stub folder to `skills.load.extraDirs` in your configuration at
startup without asking, and the folder stays after an uninstall.

No run used a real model.

## Forms removed or on hold in hosts we do support

- **Skills in Claude Code.** Removed on 25 November 2026. Claude Code lists
  skills from MCP servers itself, in beta from 2.1.332, so a polyfill there
  had to stand down, and it couldn't know at the start of a session whether
  to. [What it was and what it left on your
  machine](../polyfills/claude-code/skills/README.md).
- **Resource links in Codex.** On hold. Resource links are part of the core
  MCP specification, not an extension, and the specification puts no rules on
  a client for them. So there is nothing for a polyfill to conform to: every
  rule the form followed was its own. It was also only tested against its own
  fixture server. Claude Code reads resource links itself.

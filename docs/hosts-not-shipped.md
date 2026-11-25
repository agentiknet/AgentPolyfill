# Hosts and forms we built and don't ship

We tried these polyfills in more hosts than the README lists. Some forms were
built, tested against fixtures, and then left out: because the host gave a
plugin no way to do what the spec asks of a client, because the form only
worked through a workaround, or because the form isn't finished yet. This page
says what was missing in each, and what would change the answer.

Each entry describes the host as we found it, in the version named, in
November 2026. Hosts change quickly, so check the host's own documentation
before relying on any of this. None of the code described here is on the main
branch or offered for install. The Muse Code and resource-links work is in
unmerged branches of this repository, the removed Claude Code Skills form is
in its history, and the rest was never published.

The bar is the [polyfill contract](polyfill-contract.md). Two working rules of
ours also decided several of these; they aren't in the contract's text:

- The host's own way of asking the person is the security boundary. A
  polyfill never approves a step for you, and doesn't put a substitute of its
  own in place of the host's question.
- A host primitive is used for what the host documents it for. A form that
  only works through something undocumented isn't shipped.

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
- **No documented way for a plugin to start a turn in an idle session.** By
  default new events waited for your next message, and an opt-in wake relied
  on two undocumented Muse launch gates (`muse attach`).
- **No way to ask you before adding an MCP server,** so the forms handed you a
  `muse mcp add` command to run yourself.

What we built instead, and why it isn't here: the forms took consent as a
phrase you type, checked by a `UserPromptSubmit` hook. That is a substitute
for the host's question, not the host's question. The phrase was checked
against the ways a model can put text into a session through Muse itself (a
scheduled prompt, a monitor, a subagent, a message from another session, a
goal, a workflow): none of them ran the hook. With the two launch gates on, a
turn started through `muse attach` runs the hook as a typed message does. And
it was never checked against a model that uses its shell or file tools: one
that writes the approval record, a plain file in the plugin's data folder, or
runs the hook's script, or runs `muse mcp add` itself. Without a question
before a search, the ARD form had no registry search at all. No run used a
real model.

What would change it: MCP elicitation in Muse's client, or an approval that a
person always answers and that shows the call's arguments; and a documented
way for a plugin to start a turn.

## Grok Bot

Looked at with the Grok Bot 1.3.0 desktop app and Grok Bot's documentation.
Pieces built: Events, Skills, a Server Cards helper. None is shipped, and none
was run against a live Grok Bot.

What a plugin can do there: a plugin is a zip uploaded to a team. Ours held
skills and an MCP server entry (an address and an Authorization header);
whether the Bot reads that entry wasn't confirmed. A routine can be started
by a webhook. There is no API for a plugin to add a connector.

What was missing: anywhere to run code in the Bot's own MCP client, to speak
an extension's protocol over its connections, or to ask you.

What we built instead, and why it isn't here: a Cloudflare Worker you host
that watches events and starts a routine run for each one, and that is also a
remote MCP server offering the watch tools and the Skills extension as plain
tools. That is a gateway, the weaker form the README describes under "Other
hosts": the client side of the extension runs in the Worker, not in the host.

- The Worker can't see or control what the Bot's model has in context, what
  its other connectors do, or what you are asked.
- There was no question before a skill was loaded (the Worker relied on Grok
  Bot's own tool approvals), so SEP-2640's approval for each skill (X5) and
  before a read from another server (X8) weren't implemented.
- It had additions of its own: a `routine` argument, its own event envelope,
  and run limits set under Grok Bot's limits on runs per hour.
- Events were pushed into a run with their content, not fetched by the model
  as a tool result.
- By default the Worker's access key went into the plugin zip a team shares;
  adding the Worker as a custom connector instead avoided that.
- The Server Cards helper was a skill and a script that tell you what to type
  into "Add a custom connector"; whether the script reaches the Bot's
  computer wasn't verified.

What would change it: a plugin runtime in Grok Bot that can use the Bot's own
MCP connections and ask you, and a way for a plugin to add a connector. Or
the extensions in Grok Bot itself.

## Grok Build

Tried with Grok Build 1.0.92. Forms built: Events, Skills, Server Cards, ARD.
Events and Skills are not shipped. Server Cards and ARD are on hold.

What a plugin can do there: bring an MCP server, hooks and skills. Grok shows
a server's form (MCP elicitation) in its terminal UI only; `grok -p` cancels
every form. It tells the server which session it serves (`GROK_SESSION_ID`),
and has `grok mcp add`.

**Events.** We found no way, in 1.0.92, for a plugin to start a turn. The
form's wake had the model start Grok's `monitor` tool on a command that prints
a line each time events arrive, naming the watch and the events' ids, since
each line a monitor prints becomes a message in the session; where no monitor
ran, a `Stop` hook handed the waiting lines over when a turn ended. A wake
that depends on the model choosing to start a monitor, and on a Stop hook used
to deliver messages, is a workaround. What would change it: a way for a
plugin to start a turn in an idle session, marked as the plugin's.

**Skills.** Grok's skill names can't carry a server, and its model reaches MCP
tools only through `search_tool`, so served skills couldn't be in Grok's own
skill list and were reachable only through the plugin's tools. You approved
each skill once, in Grok's form, and again if it changed. But the form had no
hook on resource reads: for SEP-2640's rule X8 it only told the model to ask
before reading another server's resources, and for V4 it couldn't refuse a
plain read of a loaded skill's own files. Its README didn't say so. What would
change it: a hook that sees the model's MCP resource reads and can ask about
or refuse one (another server's for X8; a loaded skill's own files for V4),
and a way for a plugin to add an entry to Grok's skill list that names its
server.

**Server Cards and ARD.** Grok's form asks, and only an accepted choice adds a
server with `grok mcp add` (seen against a local catalog; ARD wasn't run in
the terminal UI). They are on hold because they have no table of the spec's
client rules, the Server Cards form names no spec revision, and neither was
run against a server someone else wrote. One host point to note:
`grok mcp add` replaces a server of the same name without asking, so the form
checks the name before and after the question and refuses a taken one.

No run used a real model.

## OpenClaw

Tried with OpenClaw 2026.11.8. Forms built: Events, Skills, Server Cards, ARD.
Events is not shipped. The other three are on hold.

What a plugin can do there: run a service inside the Gateway, register tools,
put a tool call to OpenClaw's own approval, and start a turn in a session.
OpenClaw ships an Events plugin of its own, off by default, which takes
webhook delivery and runs an Automation for each event.

**Events.** The form covered push and poll, and left webhooks to OpenClaw's
own plugin while that plugin is on (with it off, the form used a relay). It
isn't shipped for two reasons:

- It stood down by delivery mode, not by server or event type: it read only
  whether OpenClaw's plugin is on, not which servers or event types it
  covers. An event type that offers both webhook and push could end up in an
  Automation and in a watch at once.
- For a session you drive from a client, OpenClaw refuses a plugin's turn
  once the client disconnects (after a Gateway restart OpenClaw restores the
  session's authority itself). The form kept your authority alive after you
  left, with a target OpenClaw hands out during your own turn and checks on
  each use, held in memory, with no grant OpenClaw stores and can show or
  revoke.

What would change it: a way for a plugin to ask which servers and event types
OpenClaw's Events plugin covers, and a way for a watch to keep the authority
you gave when you approved it, as a grant OpenClaw stores and can show and
revoke. Or push and poll in OpenClaw's own plugin.

**Skills, Server Cards and ARD.** On hold: none has a client-rules table of
its own or a run against a server someone else wrote. Two things to settle
before Skills could ship: it adds its stub folder to `skills.load.extraDirs`
in your configuration at startup without asking, and both the folder and that
entry stay after an uninstall.

No OpenClaw run used a real model; every run used a scripted stand-in.

## Forms removed or on hold in hosts we do support

- **Skills in Claude Code.** Removed on 25 November 2026. Claude Code lists
  skills from MCP servers itself, in beta from 2.1.332, so a polyfill there
  had to stand down, and it couldn't know at the start of a session whether
  to. [What it was and what it left on your
  machine](../polyfills/claude-code/skills/README.md).
- **Resource links in Codex.** On hold. Resource links are part of the core
  MCP specification, not an extension, and the specification puts no MUST or
  SHOULD on a client about resource links themselves. The form followed the
  general client SHOULDs for tools, and its central rule, asking before a
  read from another server, was its own. It was also only tested against its
  own fixture server.

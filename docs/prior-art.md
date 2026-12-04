# Prior art

What exists for putting an agent's work in front of a person, and where
Hudson sits. Surveyed on 2026-11-29; this field moves monthly and details
will have changed since.

How this was done: web searches, read at the level of official pages where
they came up and of secondary write-ups where they did not. Nobody here has
built against these projects. Where sources disagreed, the disagreement is
stated; where a claim rests on one blog post, it says so.

**The short version.** Letting an agent show *a piece of interface* is a
solved problem with several good answers: a sandboxed web view, or a
description the application draws with its own components. What none of the
projects surveyed does is treat the person's whole screen as something the
agent arranges under rules the host sets, and can ask what became of. That
gap is what Hudson is for. For what goes *inside* a pane, Hudson should
adopt one of these answers, not invent a fourth.

## Three layers

It helps to separate three things that are often all called "agent UI".

| Layer | The question | Who answers it today |
| --- | --- | --- |
| **Content** | What does one piece of interface look like? | MCP Apps, A2UI, json-render, Adaptive Cards |
| **Conversation** | How do events, state and questions move between agent and front end? | AG-UI, MCP elicitation, the Agent Client Protocol |
| **Workspace** | What is on the screen, where, and what must stay there? | Terminal multiplexers, for people; nothing surveyed, for agents |

Hudson's built parts are all in the third layer.

## The survey

### Content: a piece of interface

| Project | What it is | How the host keeps control | Status when surveyed |
| --- | --- | --- | --- |
| [MCP Apps](https://modelcontextprotocol.io/seps/1865-mcp-apps-interactive-user-interfaces-for-mcp) (SEP-1865) | A tool's result links to a `ui://` resource: HTML the host shows in a sandboxed frame, talking to the host over an auditable channel | Mandatory sandboxing. The host offers display modes (inline, fullscreen, picture-in-picture) and decides whether a requested one is granted | Final as a proposal; the [specification](https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx) is marked stable, dated 2026-01-26. Reported in several hosts |
| [Apps in ChatGPT](https://developers.openai.com/apps-sdk/concepts/ui-guidelines) (Apps SDK) | The same idea in one product: a widget inline in the conversation, able to ask for fullscreen or picture-in-picture | The product decides; picture-in-picture may become fullscreen on a phone | Shipping. One secondary source says it is compatible with MCP Apps |
| [A2UI](https://github.com/a2ui-project/a2ui) | The agent sends a declarative description; the application draws it with components from a catalog it trusts, on web or native | The agent cannot ask for a component that is not in the catalog, and sends no code | v1.0, marked current in the repository's own `versions.json` (read 2026-11-29; an earlier search summary had called it a candidate). Renderers in the repository for React, Lit, Angular, Flutter and SwiftUI |
| [json-render](https://github.com/vercel-labs/json-render) | A model returns JSON constrained to a catalog of components and actions; the application renders it | Output must match the catalog's schema | Described by its maker as experimental |
| [Adaptive Cards](https://learn.microsoft.com/en-us/adaptive-cards/) | A card as JSON, drawn natively by whichever host shows it | No code in a card. The host decides which actions run; a renderer drops element types it does not know | Mature; years in production, schema version 1.5 |

Two families, then. **Shipped interface** (MCP Apps, Apps SDK): the author
writes HTML and the host confines it. It can show anything, it needs a web
view, and it looks like its author. **Described interface** (A2UI,
json-render, Adaptive Cards): the agent picks from what the host already
has. It can show only what the catalog allows, it works where there is no
web view, and it looks like the host.

### Conversation: events, state, questions

| Project | What it is | Status when surveyed |
| --- | --- | --- |
| [AG-UI](https://docs.ag-ui.com/concepts/state) | An event protocol between an agent and a front end: tool lifecycles, state shared both ways as a snapshot and then patches, and events that pause for a person. Described as the transport that A2UI and MCP Apps messages can ride on | Open, MIT-licensed; adopted by at least one large cloud runtime according to secondary sources |
| [MCP elicitation](https://modelcontextprotocol.io/specification/2025-11-25/client/elicitation) | A server asks the person for input through the client. Form mode: structured data against a schema. URL mode: send the person elsewhere for anything sensitive | In the specification. URL mode arrived in the 2025-11-25 revision. A server must not ask for secrets in a form |
| [Agent Client Protocol](https://zed.dev/acp) | How a coding agent and an editor talk: the editor starts the agent, and the agent asks the editor for files and for permission | Open; a registry of agents and editors that implement it. The searches here did not reach its session and permission messages |

### Workspace: the whole screen

| Project | What it is | For agents? |
| --- | --- | --- |
| tmux, [Zellij](https://zellij.dev/documentation/creating-a-layout) | A tree of panes a person arranges. Zellij writes layouts as data, and has [swap layouts](https://zellij.dev/documentation/swap-layouts) that rearrange the same panes as their number changes | An agent can drive them through their command line, as a person would. No rule stops it closing the pane the person is typing in, and what it can read back is terminal text |
| Agent-aware terminals and managers ([one survey](https://flaviocopes.com/herdr-alternatives/), [another](https://agentsroom.dev/blog/best-terminal-for-agentic-coding)) | A multiplexer plus awareness of agents: which one is waiting, which has finished | They show the person the agents. The person still arranges the screen. Vendor and blog comparisons only; not verified |
| Tiling window managers | The same tree, for a desktop | Scriptable, with the same absence of rules. Not searched for this survey; included from general knowledge |

Nothing found in this layer was built for an agent to be the one arranging.

## The closest matches

**A2UI is the nearest in spirit.** Its position is Hudson's: the agent
describes, the application draws, and the agent cannot name what the
application does not offer. It has "surfaces" too. The difference is scale
and subject. An A2UI surface is one piece of generated interface, laid out
by its own components; a Hudson surface is a workspace of many panes, most
of which are not generated at all (a conversation, a terminal, a diff), with
rules about which of them an agent may move, hide or close. They compose:
an A2UI surface is a plausible thing to put in a Hudson pane.

**MCP Apps' display modes are the nearest thing to layout.** A piece of
interface can ask to be inline, fullscreen or floating, and the host
decides. That is one view negotiating its own size. It is not a model of
the screen, and the model that runs the agent is not the one asking.

**Zellij's layouts are the nearest thing to the tree.** Panes, splits and
tabs as data, and swap layouts that are a real answer to "the same panes at
a different width", which Hudson has only designed. What a multiplexer
lacks is everything about a second party: an author who is not the person,
and rules for that author.

## What is new in Hudson

- **A workspace an agent arranges, under rules it cannot change.** An
  anchor that is always present and never behind a tab; protected panes
  that survive every layout and stay visible in an agent's; ids only the
  host can mint; a refused change that changes nothing. Built.
- **Placement by identity.** "Show this" lands in a home region, reuses the
  tab that already shows it, takes a position decided by content and evicts
  by a stated rule, the same way every time. The content projects above
  place one piece of interface; none decides where the twentieth goes.
  Built.
- **Reading back what was drawn, with unknown kept apart from yes.**
  Renderers report what they materialised and an agent can ask how that
  compares with the tree. Nothing surveyed reports rendering back to the
  agent as structure. The first part is built; reading back what a pane
  shows is designed.
- **One model for several displays with different audiences.** A surface
  that says whether it is personal or a shared room, and a rule that
  personal content never reaches the second. Designed, not built. Nothing
  surveyed has the notion, because each assumes one person at one screen.

Being new is not being better. Each of these is unproven outside the one
system Hudson is being extracted from.

## What Hudson should reuse

- **For content, adopt a described-interface vocabulary.** Hudson's roadmap
  has a component vocabulary still to design. A2UI already is one, with
  renderers for web and native toolkits, a catalog model that matches
  Hudson's stance, and more people working on it than Hudson will have. This
  is decided: a pane carries an A2UI described interface, and Hudson designs
  no vocabulary of its own. [content.md](content.md) has the decision, with
  the evaluation that preceded it kept as background.
- **For interface the host did not write, a pane kind that holds an MCP
  App.** Hudson's design already has "native panes" the protocol places but
  does not draw. A sandboxed MCP App is one of those wherever a web view
  exists.
- **For ask, the shapes already agreed.** Structured input against a
  schema, and a separate out-of-band path for anything sensitive, is the
  split MCP elicitation makes. Hudson's "some answers are only a person's"
  is the same instinct and should use the same vocabulary where it can.
- **For transport, nothing of Hudson's own.** Hudson has no wire: a host
  carries trees and reports however it likes. A host that wants a standard
  one has AG-UI's snapshot-then-patches, which is close to how a tree and
  its changes would travel.
- **For width, swap layouts.** When Hudson builds the renderer-side answer
  to different screen sizes, Zellij's rule (rearrange the same panes by
  count) is prior art worth reading before designing another.
- **For leniency, Adaptive Cards' rule.** A renderer drops what it does not
  know and reports it. Hudson's renderer binding already degrades on an
  unknown node kind; the reporting half is worth copying.

## What to watch

- **Whether the content standards converge.** MCP Apps and A2UI are
  described by their own communities as complementary, and AG-UI as the
  transport for both. If that holds, a pane that can carry either covers
  the field. If one absorbs the other, Hudson should follow.
- **Whether a workspace layer appears in one of them.** Display modes could
  grow into a layout model, and a host's application could grow a model of
  itself that agents drive. Either would overlap Hudson directly and would
  have far more adoption.
- **A2UI's pace.** Its v0.9 to v1.0 step broke catalogs and renamed
  messages. Another such step soon would raise the cost of depending on it.

## What this survey did not do

- Read any specification end to end, or build against any of these.
- Verify adoption claims, most of which came from vendors and blogs.
- Look at agent-driven interfaces outside software work and chat: home
  dashboards, in-car and voice-first systems, accessibility tooling that
  already models "what is on screen" as a tree. The last of these is the
  most likely place for prior art on observing that was missed.
- Confirm the absence it reports. "Nothing found" for agent-arranged
  workspaces means nothing these searches turned up.

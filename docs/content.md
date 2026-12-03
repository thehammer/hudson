# Content: a pane carries a described interface

## Decision

Decided 2026-12-03. The spike has run: **a pane carries an A2UI v1.0
described interface, drawn by the official SwiftUI renderer, pinned at tag
`v0.12.0+swift` (revision `0c08d86cc0437474d860533096a1fe127f133e71`).**
Hudson does not design a content vocabulary of its own. It defines the
binding, the trust rules below and a catalog of generic components
([catalogs/](../catalogs/README.md)).

- **What stays native.** Long text that must stay selectable (documents,
  code, diffs, conversations) and terminals are native panes, not described
  interfaces.
- **Approvals and decisions never go through a described interface.** Nothing
  a person grants or decides is asked for inside one.

What follows the decision is the record of the evaluation it rests on.

## A pane and its described interface

### Words

- **Surface:** one screen's layout (unchanged).
- **Pane:** a leaf of that layout.
- **Described interface:** one A2UI tree, its components and its data model.
  A2UI's own messages call it a surface; Hudson's prose never does.
- **Author:** who sent it: the host itself (first-party) or an agent
  (third-party).
- **Intent:** a named action a described interface sends back. A name, never
  a call.
- **Frame:** the host-drawn border and label around third-party content.
- **Catalog:** A2UI's set of components and functions a described interface
  may name.

### The binding

A pane holds at most one described interface.

### The principle

Third-party interface can inform; it cannot instruct. Authorship is decided
by the path content arrived on, never by anything in the message. When the
host builds the structure from data an agent supplied (mixed authorship), the
structure follows the host's rules and every string follows the agent's.

### Trust rules

These are generic; a host maps its own names on. A host may be stricter.

1. **Nothing is fetched because of a described interface:** no image, font,
   media, stylesheet or link preview, by rendering, tapping or scrolling.
   Agents may not show images; a host may show only images it ships.
2. **Agent text is text.** It is shown as written; markdown images never
   load; links follow rule 5. A host may be stricter (no link tappable at
   all).
3. **A closed allowlist of components and functions per author.** Anything
   outside it is refused whole when sent, not drawn with holes. Dropping
   unknown parts is kept only for a newer component reaching an older
   renderer.
4. **An intent is a name returned to the host, never a call.** It is
   delivered to its author as a notice, never as the person's message. An
   unknown intent does nothing, and the control shows it was not accepted. An
   intent is not consent.
5. **Links open only on a tap, only `https:`,** with the destination's host
   visible before the tap.
6. **Third-party content is always framed by the host,** with a label naming
   its real author; the frame cannot be hidden, covered, restyled or scrolled
   away. The host never asks the person, inside a pane, to decide or grant
   anything on an agent's behalf.
7. **Audience is the stricter of the pane's surface and the author's.** It is
   judged when sent, kept with every stored or replayed copy and never
   relaxed later. An author may tighten it. Every described interface counts
   as personal, so none reaches a shared-room display.
8. **Refusals are named, at the author, before anything is drawn** (for
   example `disallowed_component`, `remote_image`, `too_large`). The pane
   keeps its last good state.
9. **What the person types stays on the device until submitted,** then goes
   only to the authoring agent inside a notice. No secret-entry field exists.

### The frame

For third-party content a renderer must draw the frame (rule 6) around the
pane's content, outside anything the content can reach. Its label and look
are the host's.

### Replay

The host holds the current state of each described interface (its components
and its data model) and gives a newly attached renderer that state, never the
history of updates. A renderer may skip intermediate states and converges on
the latest. A host states its own limits and refuses over them by name
(rule 8).

### Style hooks

The basic catalog draws its own card, button and text field. A renderer
restyles them through the renderer's style hooks, or by registering its own
implementation under the same component name and schema. That changes the
look, never the meaning.

---

## The evaluation (the record)

Written before the decision above, and kept unchanged as the record. The
spike it asks for has run. An evaluation, with a recommendation. Hudson's roadmap has a content
vocabulary still to design (what a pane can show). [prior-art.md](prior-art.md)
suggested carrying an existing one instead. This document tests that
suggestion against the one closest in stance, A2UI.

Evaluated on 2026-11-29 against A2UI **v1.0**. The recommendation is a
proposal for whoever owns the roadmap, not a decision already taken (the
decision is above).

## What was read, and what was not

Read, from the project's own repository: its README, the v1.0 protocol
document (the first four fifths in full, the rest through a summary), the
v0.9 to v1.0 evolution guide, its `versions.json`, and the README of its
SwiftUI renderer.

Not read: the basic catalog's schema file, the JSON schemas, the v0.9 and
v0.8 specifications, the transport bindings, and the project's website
(unreachable from where this was written). Nothing was built or run. Every
statement below about what A2UI *does* comes from those documents; every
statement about how well it would *work* here is a judgement, and is marked
as one.

## A2UI in a page

- **An agent describes; the application draws.** The agent sends component
  descriptions and data. The renderer draws them with components it already
  has. No code crosses the wire.
- **Surfaces.** `createSurface`, then `updateComponents` and
  `updateDataModel`, then `deleteSurface`. A surface id is unique for the
  renderer's lifetime.
- **Structure and data are separate.** Components are a flat list with ids
  and one `root`. Data is a JSON document the components point into with
  JSON Pointers, updated on its own. Messages are one JSON object per line
  and may arrive in any order.
- **Catalogs.** A component belongs to a catalog. The basic one has `Text`,
  `Image`, `Icon`, `Video`, `AudioPlayer`, `Row`, `Column`, `List`, `Card`,
  `Tabs`, `Divider`, `Modal`, `Button`, `CheckBox`, `TextField`,
  `DateTimeInput`, `ChoicePicker` and `Slider`, with formatting and
  validation functions. A host can define its own catalog, with its own
  components and functions, and a surface can mix catalogs.
- **Actions come back** as a message naming the action, the surface and the
  component, with context. v1.0 adds function calls in both directions.
- **Errors come back** with a code (validation failed, a child not allowed
  under a parent, an unknown function, and so on). There is no message that
  says a surface was drawn.
- **No theme.** v1.0 removed theming from the protocol: appearance is the
  host framework's.
- **No transport.** The protocol is "designed to be transport-agnostic",
  with bindings for several carriers.
- **Renderers** in the repository: React, Lit and Angular; Flutter; and
  **SwiftUI**, as Swift packages for iOS and iPadOS 17 and macOS 14.
- **Version.** `versions.json` marks v1.0 current, v0.9.1 and v0.9
  previous, v0.8 deprecated. Apache 2.0.

## How it lines up with Hudson

| Hudson's position | A2UI | Fit |
| --- | --- | --- |
| A pane's content travels apart from the layout | Components and data are messages about a surface; nothing says where a surface goes | Exact. A2UI is silent on placement, which is the part Hudson has built |
| Refreshing content must not move anything | Data updates are separate from component updates | Exact |
| The agent can name only what the host offers | A component outside the catalog is not rendered | Exact. A closed catalog is the same idea as a closed set of views |
| Hudson has no wire of its own | Transport-agnostic | Exact |
| Chrome and tokens belong to the renderer | Theming left to the host framework | Exact |
| One model, several displays | Renderers for web and two native toolkits | Good, as far as it has been read |
| Unknown is not yes: a renderer reports what it drew | Errors are reported; success is not | Complementary. Hudson's reports cover what A2UI leaves out |
| Some answers are only a person's | A function can require a user gesture, and can be barred from the renderer side. Nothing marks an action as needing a person's explicit confirmation | Partial. The host still has to hold that rule |
| A shared screen never shows personal content | Nothing about audience or sensitivity on a surface or component | Absent. Hudson's rule would have to wrap it |
| A renderer never fails on what it does not know | An unresolvable component is skipped; siblings stay | Same instinct |

Nothing in the two models conflicts. They divide the problem along the same
line Hudson already drew: **a Hudson pane would hold one A2UI surface**, with
Hudson deciding where the pane is and what may happen to it, and A2UI
deciding what is in it.

## Two kinds of host content

How much A2UI helps depends on what a host shows. Judged from two kinds of
host:

**Composed content** is cards, lists, forms, status tiles, dashboards: small
pieces arranged from typed values. This is what the basic catalog is for.
A host whose panes are mostly this (a household dashboard of cards, each a
few typed fields with live updates) could express nearly all of it in the
basic catalog plus a handful of custom components for things like gauges
and signal bars. Its live updates map onto `updateDataModel` directly. A
host that already describes such components as data, with typed inputs,
could translate its definitions into A2UI components and stop maintaining a
renderer of its own.

**Document content** is a file of code with line numbers, a diff, a long
threaded conversation, a terminal. These are large, virtualised, and
addressed by position (scroll to this line, emphasise this range). The
basic catalog has nothing for them. Each would be a custom catalog
component, which A2UI permits, but then A2UI contributes the envelope and
the data channel, not the drawing. Whether a ten-thousand-line diff is
sensible as a JSON data model is unknown, and is exactly the kind of thing
that reading a specification cannot tell you.

So A2UI is a strong fit for the first kind and an open question for the
second.

## What adopting it would cost

- **Churn.** v0.9 to v1.0 renamed messages, changed the MIME type, removed
  theming and made v0.9 catalogs unusable as they are. v1.0 is months old.
  More breaking changes are plausible.
- **A dependency on someone else's roadmap.** Hudson would carry a format it
  does not control. A custom catalog reduces the surface that can break,
  not the fact.
- **The native renderer is unproven here.** A SwiftUI renderer exists. Its
  completeness, its performance on long lists and how it hosts custom
  components were not examined. There is no AppKit or UIKit renderer, so an
  application built on those would host SwiftUI views.
- **Host side.** A host that is not written in one of the project's SDK
  languages emits the JSON itself. The format is small enough that this is
  judged acceptable, not known to be.

## What not adopting it would cost

Designing a vocabulary, a catalog mechanism, a data-binding scheme, a
streaming format and an action model, then writing a renderer for each
display. All of that exists in A2UI already, with a native renderer for the
platforms Hudson's first renderers target. The only thing a vocabulary of
Hudson's own would buy is control, and Hudson can keep the part of control
that matters (rules, audience, placement) without it.

## Recommendation

1. **Do not design a content vocabulary for Hudson.** Remove it from the
   roadmap as a thing to build.
2. **Carry A2UI in a pane for composed content.** Define the binding in
   Hudson: a pane kind that holds one surface, how a pane's id relates to a
   surface's, and what Hudson's rules add on top (audience, and which
   actions only a person may take).
3. **Keep document content as native panes for now.** The design already has
   panes the protocol places but does not draw. Revisit expressing them as
   custom catalog components after step 2 has been lived with.
4. **Spike before committing.** Reading is not enough for two of the costs
   above. Before any of this is built into Hudson, render two real things
   with the SwiftUI renderer:
   - a composed card with live data, from the basic catalog plus one custom
     component;
   - one document pane as a custom component, at realistic size.

   Adopt if the first is straightforward and looks native. The second only
   decides item 3: if it is poor, document content stays native and nothing
   else changes.

## What would change this

- The SwiftUI renderer turning out to be thin or unmaintained.
- Another breaking revision soon after v1.0.
- A second content standard overtaking this one. The pane kind in item 2
  should be written so that what it holds is a detail: a surface of some
  described-interface format, of which A2UI is the first.

# Design

How Hudson works, what is built and what is only designed. For the why, see
[vision.md](vision.md).

Last updated 2026-11-28.

## At a glance

A host owns sessions and surfaces. Agents change a surface through the
host's tools; the host checks each change against its rules with
`hudson-core`, stores the result and tells its renderers. Renderers draw, and
report back what they drew.

```mermaid
flowchart TB
  subgraph Host
    direction LR
    T[Agent tools<br/>create pane, set layout,<br/>show, ask] --> E[Edge<br/>names, rules,<br/>who may touch what]
    E --> St[Store and broadcast]
  end
  subgraph Hudson
    direction LR
    C[hudson-core<br/>tree, mutations, rules]
  end
  subgraph Renderers
    direction LR
    D[Desk]
    Ph[Phone and tablet]
    W[Wall and television]
    Wb[Web]
  end
  A[Agent session] --> T
  E <--> C
  St -- layout, content --> Renderers
  Renderers -. what was drawn,<br/>a person's answer .-> E
```

| Piece | State |
| --- | --- |
| The pane tree (`Tree`), its serialised form | Built (`hudson-core::tree`) |
| Mutations: create a pane, remove a leaf, close a tab, apply ratios | Built (`hudson-core::tree`) |
| Layout rules: anchor, protected panes, reserved ids, pinned pane | Built (`hudson-core::rules`) |
| Checked change of layout (`Rules::apply`), whole tree or ratio map | Built (`hudson-core::rules`) |
| Declarative layouts and placement into named regions | Designed |
| Content vocabulary: what a pane can show | Designed |
| Observe: what a renderer drew, read back by the agent | Designed |
| Ask: a decision put to a person | Designed |
| Surface profiles: input, size, role, audience | Designed |
| Bindings for other languages, with shared fixtures | Designed |
| Renderers and design tokens | Designed |

## Concepts

| Word | Meaning |
| --- | --- |
| **Host** | The program that runs agents' sessions and owns the surfaces |
| **Surface** | One screen's worth of layout that an agent arranges |
| **Pane** | A leaf of the layout, with an id unique on its surface |
| **Anchor** | The one pane a surface always has, never behind a tab |
| **Region** | A named tabs node a host places panes into |
| **Rules** | What a host requires of a layout whoever writes it |
| **Content** | What a pane shows; it travels apart from the layout |
| **Renderer** | Draws a surface on a device and reports what it drew |
| **Edge** | The host's own code that maps its names onto Hudson's |

## The tree

A surface's layout is a tree.

- A **leaf** is a pane.
- A **split** lays its children out left to right (`horizontal`) or top to
  bottom (`vertical`), with one ratio per child.
- A **tabs** node stacks its children and shows one, `active`. It has a label
  per child and may carry the name of the `region` it is.

```json
{ "kind": "split", "direction": "vertical",
  "children": [
    { "kind": "tabs",
      "children": [ { "kind": "leaf", "pane_id": "plan" },
                    { "kind": "leaf", "pane_id": "diff" } ],
      "labels": ["Plan", "Diff"], "active": 1, "region": "detail" },
    { "kind": "leaf", "pane_id": "main" } ],
  "ratios": [0.6, 0.4] }
```

This form is the contract between a host and its renderers, and what a host
stores. Changes to it are additive. `region` is left out when absent, so a
tree written before regions existed reads and writes unchanged.

Two properties are deliberate:

- **Structure only.** The tree says where panes are, never what they show.
  Content is sent per pane, so refreshing content cannot move a divider the
  person dragged.
- **Deterministic.** The same sequence of calls builds the same tree, byte
  for byte. A host can rebuild a layout and compare.

## Changing a layout

An agent has two ways to change its surface.

**One pane at a time.** `Tree::create_pane(pane_id, position, relative_to)`
splits an existing leaf evenly and puts the new pane on the side named:
`split_left`, `split_right`, `split_above` or `split_below`. A duplicate id
or an unknown neighbour is refused and nothing changes.

**Re-declaring it.** `Rules::apply(current, payload, author)` takes one of two
payloads:

- a whole tree (bare, or wrapped as `{"tree": …}`), which replaces the layout
  once every rule has been checked; or
- a flat ratio map, `{"main": 2, "diff": 1}`, which re-sizes every split whose
  direct children are all leaves named in the map, normalised, and leaves the
  structure alone.

`apply` never changes the tree it is given. It answers with the new tree or
with the first rule the change would break, and the host stores the result.

The host has its own mutations too: `Tree::remove_leaf` (a split left with
one child becomes that child) and `Tree::remove_tab` (which keeps `active`
pointing at a sensible tab). `PaneDiff::between` says which panes a change
removed and added, so a host can clean up what was attached to them.

## Rules

`Rules` is what a host says must stay true of one surface.

| Rule | Field | What it means | Refused as |
| --- | --- | --- | --- |
| One anchor | `anchor` | Present exactly once; never inside a tabs node | `InvalidLayout` |
| Sound structure | (always) | Unique ids; a split has two or more children and a ratio for each; a tabs node has a label per tab and an `active` that names one | `InvalidLayout` |
| Reserved ids | `reserved_prefix` | Only the host introduces an id with this prefix; one already in the layout may stay | `ReservedPaneId` |
| Protected panes are kept | `protected` | Every layout still contains them | `ProtectedRemoved` |
| Protected panes stay visible | `protected`, `min_protected_share` | A layout an agent writes may not put one behind another tab, or leave it less than the minimum share of the whole layout | `ProtectedHidden`, `ProtectedTooSmall` |
| The pinned pane stays on screen | `pinned` | It remains a leaf outside any tabs node | `PinnedRequired` |

Visibility depends on who wrote the layout. `Author::Host` may put a new tab
in front of a protected pane, because the host does that on the person's
behalf; `Author::Agent` may not.

A pane's **share** is the product of the normalised ratios on the way down to
it: 0.3 of 0.3 is 0.09. Every tab of a tabs node has the node's whole share.

The checks run in a fixed order (structure, reserved ids, kept, visible,
pinned), so the same bad layout always gets the same answer.

## What the host keeps

`hudson-core` is pure: no I/O, no threads, no clock. A host supplies
everything else, in its edge.

- **Which surface has which tree**, and which session may change it.
- **The rules for each surface**: its anchor's id, what it protects and why.
- **Default layouts**: what a new surface starts as.
- **Storage and broadcast**: persisting trees and telling renderers.
- **Its own error codes**, mapped from `hudson_core::Error`.
- **What feeds each pane.**

## Declarative layouts and regions (designed)

Agents should not have to place every pane by hand. Two things are planned
on top of the tree.

- **Named layouts.** A layout written as data, with the panes it needs and
  what feeds each, applied in one call.
- **Placement into regions.** A host names regions ("detail") and says what
  kind of thing goes where. An agent then says *show this*, and placement
  decides the region, reuses a tab that already shows it, and evicts the
  least recently viewed when a region is full.

## Content (designed)

What a pane shows is separate from where it is. The design has three parts.

- **A component vocabulary.** A small set of typed components (text, number,
  status, image, list, table, and layout primitives such as stack, row and
  grid), each with a declared input contract, composed as data. A renderer
  implements the vocabulary once; an agent or a host composes from it.
- **Bindings.** A pane can be bound to a source the host keeps fresh, so it
  repaints without an agent turn and survives a restart.
- **Native panes.** Some things do not fit a vocabulary: a terminal, a video
  player, a 3D view, an editor. The protocol places and describes these; the
  host's own renderer draws them, and media flows directly, not through
  Hudson.

## Observe (designed)

An agent needs to know what is actually on screen.

- **Structure, not pixels.** The answer is the tree, each pane's binding, and
  what each renderer reports it materialised.
- **Unknown is not yes.** If no renderer has reported, the pane's visibility
  is unknown, never assumed.
- **Reports die with their window.** A report is dropped when the connection
  that made it closes.
- **Sensitive text is withheld.** Reading back says a pane exists and what
  kind it is before it says what is written in it.

## Ask (designed)

A decision is a structured question: a kind, a set of options each with its
consequence, and who answered. It has no default and no timeout; only an
explicit answer resolves it. Where the host says so, the answer must be a
person's gesture on a trusted device, and neither an agent nor a script
driving the interface can give it.

Hudson shows the question and reports the answer. Getting that answer to the
session that is waiting for it is an event plane's job
([Jonesy](https://github.com/thehammer/jonesy)).

## Surface profiles (designed)

A surface declares its input (pointer, touch, focus, none), its size and
viewing distance, its role (ambient or interactive) and its audience
(personal or shared room). Agents compose against the profile. Content
carries a sensitivity, and the rule that personal content never reaches a
shared-room surface is enforced by the protocol.

## Bindings and renderers (designed)

The core is Rust. A host or renderer in another language needs the same
types, so the plan is a small binding per language (Swift first, then
TypeScript) held to the core by **shared fixtures**: golden trees and golden
change sequences that every implementation must read, write and reproduce
exactly.

Renderers come after the bindings: the containers that draw a tree (splits
and tabs), then the component vocabulary. Design tokens (colour, type,
spacing, radius, motion) and the rule that chrome may be translucent while
content stays opaque live with the renderers.

## Decisions

| Decision | Why |
| --- | --- |
| The core is pure and the host owns state | One model can serve hosts that store, sync and secure things differently |
| Structure and content are separate | Refreshing content must never move the layout |
| `apply` works on a copy | A refused change must change nothing |
| Visibility rules depend on the author | A host acts for the person; an agent does not |
| No sessions in Hudson | Who may touch a surface is the host's decision |
| No delivery in Hudson | Who hears an answer, and when, belongs to an event plane |
| Generic vocabulary only | A second host must not inherit the first one's words |

## Roadmap

1. **The layout model.** The tree, its mutations and the rules. Done.
2. **Declarative layouts and placement into regions.**
3. **A Swift binding** for the tree and the pure layout decisions a renderer
   makes from it, with fixtures shared with the Rust core.
4. **The first renderer components:** split and tab containers.
5. **Content, observe and ask**, and with them surface profiles and the
   audience rule. A second host adopts Hudson here.

Each step is extracted from a running system and leaves it at parity.

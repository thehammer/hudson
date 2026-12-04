# Design

How Hudson works, what is built and what is only designed. For the why, see
[vision.md](vision.md). For what else exists, see [prior-art.md](prior-art.md).

Last updated 2026-11-29.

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
| Region operations on the tree: find, build, replace, remove, insert beside | Built (`hudson-core::tree`) |
| Placement into named regions (`place`), its rules as data, applying a placement | Built (`hudson-core::placement`) |
| Layouts written by hand (`LayoutNode`), converted to a tree | Built (`hudson-core::layout`) |
| Content: a pane carries an A2UI described interface; binding and trust rules | Designed ([content.md](content.md)) |
| Content: the instruments catalog, as a definition only (one component, `KeyValueRow`; no renderer here implements it) | Defined (`catalogs/instruments/v1`) |
| Observe: what each renderer reports it drew, compared with the tree | Built (`hudson-core::observe`) |
| Observe: per described interface, the version a renderer drew and its error count | Designed |
| Observe: reading back what a pane shows, with sensitive text withheld | Designed |
| Ask: which question is open on a surface, what waits, what resolved | Built (`hudson-core::ask`) |
| Ask: the question's shape (kind, options and consequences), human-only answers | Designed |
| Surface profiles: input, size, role, audience | Designed |
| Shared fixtures: the contract for other implementations | Built (`fixtures/`, checked by `hudson-core`) |
| Swift binding, renderer's slice: decode the stored tree (`trees.json`) | Built (`Package.swift`, `swift/`) |
| Swift binding, renderer's slice: the pure layout decisions (region paths, width class, change classifier, layout plan, tab plan, render plan, split ratios: divider positions, persistence policy, application audit) | Built (`swift/Sources/Hudson/`) |
| `isFrontmostPane` environment value and the disabled hidden tab (SwiftUI); first-responder handling for platform views is the host's | Built (`swift/Sources/HudsonSwiftUI/FrontmostPane.swift`) |
| Split and tab containers (SwiftUI) and their style: system values by default, a host-supplied `ContainerStyle` | Built (`swift/Sources/HudsonSwiftUI/`) |
| The translucency rule: chrome may be translucent, content stays opaque | Built (asserted in DEBUG) |
| Split and tab containers (AppKit) | Designed |
| Design tokens: the full vocabulary (colour, type, spacing, radius, motion) | Designed |
| Swift binding, a host's binding. Bindings for other languages | Designed |
*Defined* means the definition ships in this repository (data) and no renderer
here implements it.

## Concepts

| Word | Meaning |
| --- | --- |
| **Host** | The program that runs agents' sessions and owns the surfaces |
| **Surface** | One screen's worth of layout that an agent arranges |
| **Pane** | A leaf of the layout, with an id unique on its surface |
| **Anchor** | The one pane a surface always has, never behind a tab |
| **Region** | A named tabs node a host places panes into |
| **View** | Something a host can show in a pane: a kind and an identity |
| **Subject** | What a region is currently about |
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

## Placement

An agent should not have to place every pane by hand. A host names
**regions** and says which kind of view lives in which; an agent says *show
this*; `placement::place` decides where it lands.

```text
place(&PlacementRules, &ViewState<V>, &V) -> Result<Placement, PlacementError>
```

**The rules are data.** `PlacementRules` has two maps. A region is tabbed or
a single pane, may have a tab cap and an eviction policy, and lists the ways
it can be created when the tree lacks it. A kind of view has one home region,
an `order` among that region's tabs, and may have a fixed pane id or be
pinned. The types deserialise, so a host can keep its rules in a file a
person can edit; `validate` refuses a rule set the engine could only act on
by guessing.

**A host describes its views with one trait.** `View` gives the engine a
kind (the key its rule is filed under), a sort key, a caption and a scope.
Equality is identity: two shows of equal views are the same tab.

**The state is derived.** `ViewState` is what a host reads off its tree and
what its panes show: the tabs of each region, which is in front, which are
pinned, how recently each was focused. Nothing new is stored. A tab the host
does not recognise (made by hand, say) is still counted, ordered and
evictable; it is only never reused.

What `place` guarantees:

| Guarantee | How |
| --- | --- |
| A home region | A view's region comes from the rules; if the tree lacks it, the placement says how to create it, from the first candidate whose pane is live |
| One view, one tab | An equal view already live is reused and brought to the front |
| Position follows content | A new tab goes at `(order, sort key)`, never by arrival |
| A cap with a stated victim | A full region evicts the least recently focused tab that is neither in front nor pinned; if there is none, it runs one over |
| The shown view is in front | Always, new or reused |
| A new subject clears the old | See below |
| Determinism | New panes are `<prefix>.<n>` for the smallest free `n`; no clock, randomness or hash order |

**Subjects.** A region often holds what is being looked at about one thing.
A view's `Scope` says how it relates to that: it is *of* a subject, it
*follows* whichever subject is current, or it *stands* apart. Showing a view
of a different subject closes the views of the old one and the views that
followed it; standing views and unrecognised tabs stay.
`reset_for_subject_change` names the same stale views when the subject
changes without a show.

**A placement is an intent.** It carries the region's whole resulting tab
order, captions and front tab, plus what it evicted and closed.
`Placement::apply` transcribes it into a tree and decides nothing; the host
then checks that tree against its `Rules` like any other layout. A placement
that no longer fits the tree (it moved on since the decision) is refused and
the tree is unchanged.

Focus order is the one thing that is not derivable. `touch_focus` and
`seed_focus` keep it as a plain list a host holds in memory; a host that
loses it evicts in tab order.

## Layouts written by hand

The stored tree is exact but unpleasant to write. `layout::LayoutNode` is the
same structure as a person or an agent writes it in a data file: no `kind`
tags, tabs as `(pane, label)` pairs, and the tab in front named by its pane,
so reordering the tabs cannot silently change which one shows.

```yaml
direction: vertical
ratios: [0.6, 0.4]
children:
  - region: detail
    active: board
    tabs:
      - { pane: board, label: Board }
  - pane: main
```

`LayoutNode::to_tree` converts it and checks nothing; the host checks the
result against its `Rules` like any other layout. `has_tab` lets a host
refuse a layout that would put its anchor behind a tab with an error of its
own, before any tree is built.

A **named layout** is a host's own wrapper around this node: a name, the
tree, and whatever else its layouts carry, such as what feeds each pane.
That wrapper stays with the host.

## Content

What a pane shows is separate from where it is. The decision, taken after a
spike, is to carry an A2UI v1.0 described interface in a pane rather than
design a vocabulary of Hudson's own. [content.md](content.md) has the
decision, the binding, the nine trust rules, the frame, replay and style
hooks.

- **The binding and the trust rules: Designed.** A host implements them;
  Hudson has no code for them.
- **The instruments catalog: Defined**, as a definition only
  (`catalogs/instruments/v1`, one component, `KeyValueRow`). A catalog is
  data that renderers implement; Hudson ships the definition and no renderer
  here implements it, and no Rust or Swift code in Hudson uses A2UI.
- **Native panes: Designed.** Some things do not fit a described interface:
  long selectable text (documents, code, diffs, conversations), a terminal, a
  video player, a 3D view, an editor. The protocol places and describes these;
  the host's own renderer draws them, and media flows directly, not through
  Hudson.
- **Bindings to a source: Designed.** A pane can be bound to a source the
  host keeps fresh, so it repaints without an agent turn and survives a
  restart.

## Observe

An agent needs to know what is actually on screen. A host knows the tree it
told its renderers to build; it does not know what any of them painted, and
accepting a change is not the same as the change being on screen.

So each renderer reports, per surface, the panes it has materialised, and
`observe::Reports` keeps the latest report of each. `Reports::observe`
compares them with the panes the tree has: for each renderer what is missing
and what is extra, and whether every renderer agrees.

- **Structure, not pixels.** The answer is pane ids, not an image.
- **Unknown is not yes.** With no report, `agrees_everywhere` is `None`,
  never `true`, and no pane counts as rendered.
- **Only the latest report means anything.** A renderer's new report for a
  surface replaces its last.
- **Reports die with their connection.** A report is dropped when the
  connection it arrived on closes, and only then, so a renderer that
  reconnected keeps its newer report.
- **No clock.** A report carries the renderer's own stamp, of whatever type
  the host uses; the host works out its age. Reports live in memory only: one
  that outlived its host would claim something nobody can still vouch for.

**Designed: a described interface's report.** For each pane holding a
described interface, a renderer reports the version it drew and its error
count. A pane counts as drawn only when that version was applied to a
materialised pane with no renderer error for it. With no report the pane is
unknown, never drawn. `hudson-core`'s observe types do not carry this yet.

Still designed: reading back what a pane *shows* (its binding and content),
where sensitive text is withheld and the answer says a pane exists and what
kind it is before it says what is written in it.

## Ask

A decision is a question put in front of a person, with a set of choices.
`hudson-core::ask` keeps the bookkeeping for it (`Asks`), and makes four
promises:

- **One question at a time on a surface.** The first is open; later ones
  wait in the order they were asked, and the next opens when the open one
  resolves.
- **Answered once.** A question resolves exactly once: answered, dismissed,
  timed out or cancelled. A second answer is told it came too late, and is
  distinguished from an answer to a question that never existed.
- **Only an offered choice is an answer.** An unknown choice is refused and
  the question stays open.
- **Nothing is decided for the person.** There is no default. A question
  ends unanswered only when the host says its asker stopped waiting
  (`time_out`, `withdraw`) or its surface went away (`cancel_surface`).

`Asks` is generic over what the host shows for a question, and hands that
back when a waiting question opens. The host mints ids, keeps whoever is
waiting for each answer, measures any timeout (the core has no clock), and
decides who may answer.

Still designed: the question's shape (a kind, and options that each state
their consequence), and human-only answers. Where the host says so, the
answer must be a person's gesture on a trusted device, and neither an agent
nor a script driving the interface can give it.

Hudson shows the question and reports the answer. Getting that answer to the
session that is waiting for it is an event plane's job
([Jonesy](https://github.com/thehammer/jonesy)).

## Surface profiles (designed)

A surface declares its input (pointer, touch, focus, none), its size and
viewing distance, its role (ambient or interactive) and its audience
(personal or shared room). Agents compose against the profile. Content
carries a sensitivity, and the rule that personal content never reaches a
shared-room surface is enforced by the protocol.

## Fixtures

`fixtures/` holds the contract for every other implementation: golden trees,
hand-written layouts with the trees they describe, sequences of changes with
the result the rules give each step, and placement decisions. They are plain
JSON. `hudson-core` is the reference: a test runs every input through the
core and fails if a result differs from the file, and a deliberate change of
behaviour is recorded by regenerating the expected results and reviewing the
diff. [fixtures/README.md](../fixtures/README.md) says how to read each file
and how to compare (structure, not bytes; ratios as 32-bit floats).

`Error::code` and `PlacementError::code` give each refusal a stable name, so
a fixture and a binding can name it without sharing a type.

## Bindings and renderers (renderer's slice built)

The core is Rust. A host or renderer in another language needs the same
types, so the plan is a small binding per language (Swift first, then
TypeScript), each held to the core by the fixtures above. A renderer's
binding needs only to decode trees and make its layout decisions from them; a
host's runs the whole model. The renderer's slice of the Swift binding, decoding
the stored tree and the pure layout decisions, is built.
[bindings.md](bindings.md) says what a binding must do and how the Swift one
is built.

The first renderer is built: `HudsonSwiftUI` draws a layout plan's regions in
SwiftUI (split and tab containers), and takes its look from a `ContainerStyle`
whose defaults are the platform's system values. The AppKit containers and the
full token vocabulary (colour, type, spacing, radius, motion) are designed, not
built; described interfaces (see Content) come after them.

Hidden tabs stay resident, so the containers tell each pane whether it is
frontmost (`isFrontmostPane`, the AND down the tree) and disable a hidden
tab's content so SwiftUI controls in it cannot hold focus. Giving the keyboard
to a newly selected pane, and resigning first responder in a pane backed by a
platform view, are the host's: see [bindings.md](bindings.md). The selected
tab's background stays inside the tab's own bounds, so it does not reach under
a title bar; the strip's chrome still does.

The rule that chrome may be translucent while content stays opaque is built:
`ContainerStyle.chromeBackground` accepts any shape style, and
`contentBackground` accepts only an opaque colour (asserted in DEBUG). Both
default to `nil`, so no translucent chrome is on by default.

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
2. **Placement into regions, and layouts written by hand.** Done.
3. **A Swift binding** for the tree and the pure layout decisions a renderer
   makes from it. The fixtures are done; the renderer's slice of the binding is
   built: decoding the stored tree (checked against `trees.json`) and the pure
   layout decisions (region paths, width class, change classification, layout
   and tab plans, the render plan, and the split ratio arithmetic: divider
   positions, whether to persist ratios, whether they landed). The layout decisions are covered by the package's own
   tests, not by fixtures. A host's binding is not built.
4. **The first renderer components:** split and tab containers. The SwiftUI
   containers and their style are done (`HudsonSwiftUI`). The AppKit
   containers and the full token vocabulary are designed, not built.
5. **Content and ask**, the rest of observe, and with them surface profiles
   and the audience rule. A second host adopts Hudson here. The first part
   of observe (what each renderer drew) and the bookkeeping of ask are done.
   Content has moved from open question to decision: a pane carries an A2UI
   described interface, with its binding, trust rules and observe extension
   written down (designed) and the instruments catalog defined (definition
   only, one component). What remains is a host implementing them.

Each step is extracted from a running system and leaves it at parity.

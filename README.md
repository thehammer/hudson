# Hudson

A display layer that agents can work with.

Agents do their work in sessions; people look at screens. Hudson is the part
in between: a model of what is on a screen that an agent can arrange, fill
and read back, that a renderer can draw on whatever device is near the
person, and that a host can put rules on.

## Status

Early. What exists today:

- `hudson-core`: the layout model. The tree a surface is divided into, the
  changes an agent or a host can make to it, and the rules a host sets so
  that no change loses what must stay on screen. Extracted from a system
  that has run it in production for agent-arranged workspaces.
- Placement, also in `hudson-core`: a host names regions and says which
  kind of view lives in which, an agent says "show this", and one pure
  function decides where it lands, what it reuses and what it evicts.
- Layouts written by hand: a friendlier form of the tree for data files,
  converted to the stored tree.
- Observe: each renderer reports the panes it drew, and a host compares
  that with the tree. No report is never read as agreement.
- Ask: one question open on a surface at a time, the rest waiting in
  order, each resolved exactly once and never by default.
- `fixtures/`: golden trees, change sequences and placement decisions as
  plain JSON, checked against the core. The contract for a binding in any
  other language.
- A Swift binding (`Package.swift`, `swift/`): decodes the stored tree for a
  renderer, checked against `fixtures/trees.json`, and makes a renderer's pure
  layout decisions from it (layout plan, tab plan, change classification).

Not built yet: a host's use of described interfaces in a pane (designed; only
the instruments catalog's definition exists), reading back what a pane shows,
the shape of a question and human-only answers, and the renderers themselves.

[docs/vision.md](docs/vision.md) is the why. [docs/design.md](docs/design.md)
is the how, with what is built, what is designed and the roadmap.
[docs/bindings.md](docs/bindings.md) is for whoever writes an implementation
in another language. [docs/prior-art.md](docs/prior-art.md) is what else
exists and what Hudson should reuse. [docs/content.md](docs/content.md)
records the decision on what a pane shows (it carries an A2UI described
interface) and the rules that go with it, with the evaluation kept as
background.

## Ideas

- **Host**: the program that runs agents' sessions and owns the surfaces.
  Hudson has no sessions of its own; a host attaches surfaces to its sessions
  and decides which session may touch which surface.
- **Surface**: one screen's worth of layout that an agent arranges.
- **Pane**: a leaf of the layout, with an id that is unique on its surface.
  What a pane shows travels separately from where it is, so refreshing
  content never moves anything.
- **Anchor**: the one pane every surface always has, and that is never
  hidden behind a tab. It is where the person's hands are.
- **Rules**: what a host requires of a layout whoever writes it. Protected
  panes stay in the layout and visible, reserved ids are the host's to mint,
  a pinned pane stays on screen.
- **Renderer**: draws a surface on a device and reports back what it drew.

## The layout model (`hudson-core`)

A surface's layout is a tree. Leaves are panes; a split lays its children
side by side at given ratios; a tabs node stacks them with one in front.

```rust
use hudson_core::{Author, Position, Rules, Tree};

let rules = Rules::new("main");

// An agent grows its surface one pane at a time…
let mut tree = Tree::leaf("main");
tree.create_pane("diff", Position::Right, "main")?;

// …or re-declares the whole layout, or just its ratios.
let tree = rules.apply(&tree, &serde_json::json!({ "main": 2, "diff": 1 }), Author::Agent)?;
```

`Rules::apply` answers with the new tree or the first rule the change would
break. It never changes the tree it was given: the host stores the result
and tells its renderers.

The serialised tree is the contract between a host and its renderers:

```json
{ "kind": "split", "direction": "horizontal",
  "children": [ { "kind": "leaf", "pane_id": "main" },
                { "kind": "leaf", "pane_id": "diff" } ],
  "ratios": [0.6666667, 0.33333334] }
```

The same sequence of calls always builds the same tree, byte for byte.

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licence

Apache-2.0.

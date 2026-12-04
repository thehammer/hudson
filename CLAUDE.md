# Hudson — project notes for Claude Code

Hudson is a display layer that agents can work with. See `README.md`.

## Layout

```
crates/hudson-core/     The core. Pure: no I/O, threads or clock.
  src/tree.rs           Tree (the pane tree), Direction, Position, the mutations
  src/rules.rs          Rules, Author, Error, the checked change of layout, PaneDiff
  src/layout.rs         LayoutNode: a layout as written by hand, and its tree
  src/observe.rs        Reports: what renderers drew, compared with the tree
  src/ask.rs            Asks: one open question per surface, the queue, what resolved
  src/placement.rs      PlacementRules, View, ViewState, place, Placement, focus order
  tests/tree.rs         The tree and every mutation as a test, through the public API
  tests/rules.rs        Every rule as a test, through the public API
  tests/layout.rs       Hand-written layouts, through the public API
  tests/observe.rs      Renderer reports and agreement, through the public API
  tests/ask.rs          Every promise about a question as a test
  tests/placement.rs    Every placement guarantee as a test, with a toy host
  tests/fixtures.rs     Runs fixtures/ through the core; HUDSON_BLESS=1 regenerates
fixtures/               The contract for other implementations, as JSON (README.md)
catalogs/               Catalogs of generic components for a described interface (README.md)
  instruments/v1/catalog.json  The instruments catalog (definition only): KeyValueRow
Package.swift           The Swift package, at the root so it can be found by URL
swift/Sources/Hudson/   The Swift binding: Foundation only
  Tree.swift            Decodes the stored tree
  RegionPath.swift      The root-relative path convention for a node
  WidthClass.swift      Compact or regular: the one branch in a presentation
  LayoutChangeClassifier.swift  How a new tree differs from the one rendered
  LayoutPlan.swift      layoutPlan: tree + width -> strip or regions; LayoutRegions
  TabPlan.swift         The compact strip's entries; anchor first, captions by lookup
  RenderPlan.swift      PaneRenderPlan: what a drawn tree must contain, by path
  RatioSolver.swift     Divider positions from ratios; refuses at zero size
  SplitExtents.swift    Each region's extent along a split, from its shares
  RatioPersistencePolicy.swift  Whether a set of ratios is a choice worth saving
  RatioApplicationAudit.swift   Whether ratios landed, and whether to retry
swift/Sources/HudsonSwiftUI/  The SwiftUI renderer (macOS and iOS only; not built on Linux)
  FrontmostPane.swift   isFrontmostPane: whether a pane is frontmost, down the tree
  RegionContainer.swift  Draws a RegionNode: splits, tabbed regions, leaves
  TabStrip.swift        A region's strip of tabs, public on its own
  RegionSelection.swift The host's per-region state, as closures
  ContainerStyle.swift  The look, as a value; the containerStyle environment
swift/Tests/HudsonTests/ Checks the binding against fixtures/; every layout decision as a test
swift/Tests/HudsonSwiftUITests/ The style defaults, and the containers building for every node
docs/vision.md          Why: a display agents can work with
docs/design.md          How: what is built, what is designed, the roadmap
docs/bindings.md        What a binding in another language must do; the Swift plan
docs/prior-art.md       What else exists, dated; what Hudson should reuse
docs/content.md         Decided: a pane carries an A2UI described interface; the rules; the evaluation as background
```

## Rules

- **`hudson-core` stays pure.** No file, network, thread, async runtime or
  clock. A function reads a tree and answers with a tree or an error; the
  host stores, persists and broadcasts.
- **Generic vocabulary only.** Host, surface, pane, anchor, region, rules,
  renderer. No host's own words for these (its product names, what it calls
  a surface or which panes it protects) in code, comments or docs. A host
  maps its names on at its edge.
- **The serialised tree is a contract.** Hosts store it and renderers decode
  it. Changes are additive, with `#[serde(default)]` and
  `skip_serializing_if`; `wire_shape_is_stable` pins the shape.
- **Determinism.** The same calls build the same tree, byte for byte. No
  hash-order iteration reaches a result.
- **A refused change changes nothing.** Checks run before any mutation, or
  on a copy.
- **Behaviour changes come with a test** in `tests/`, named as a sentence
  stating the rule.
- **Fixtures are blessed, never hand-edited.** Change or add an input in
  `fixtures/`, run `HUDSON_BLESS=1 cargo test --test fixtures`, and review
  the diff. A diff you did not expect is a behaviour change.
- **Docs say what is built.** `docs/design.md` marks every piece Built or
  Designed; update its table and roadmap in the change that moves one.
- **Nothing private in this repository.** It is public: no organisation,
  host, repository or person names from any deployment.

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
swift build && swift test
```

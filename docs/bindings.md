# Bindings

How an implementation of Hudson's layout model in another language is
built and held to the core. [design.md](design.md) says where bindings sit in
the whole; [../fixtures/README.md](../fixtures/README.md) is the contract a
binding is checked against.

Last updated 2026-11-29. One binding exists: Swift, a renderer's slice. It decodes
the stored tree, passes `trees.json`, and makes a renderer's pure layout
decisions: region paths, width class, change classification, layout plan and
tab plan. A host's binding does not exist yet.

## Two sizes of binding

| | A renderer's binding | A host's binding |
| --- | --- | --- |
| Who needs it | Code that draws a surface | Code that owns surfaces and runs agents |
| What it does | Decodes trees; makes its own layout decisions from them | Runs the whole model: mutations, rules, placement, observe |
| Fixtures it must pass | `trees.json` | All of them |
| First one | Swift | TypeScript |

Start with the small one. A renderer never writes a tree, checks a rule or
places a view: a host does those, and tells the renderer the result.

## What every binding does

- **Decodes the stored tree** as [design.md](design.md) describes it: `leaf`,
  `split`, `tabs`, told apart by `kind`.
- **Keeps `region`.** A tabs node may carry the name of the region it is. A
  type that cannot hold it cannot be checked against the fixtures, and a
  renderer will want it to key per-region state.
- **Lists pane ids** left to right, depth first.
- **Treats ratios as 32-bit.** A binding may hold them in a wider type for
  its own arithmetic, but compares them with the fixtures after narrowing,
  never as wider values and never as text.
- **Stays pure.** No logging, no I/O, no clock, no UI framework in the
  binding's core. What goes wrong is returned to the caller.
- **Uses Hudson's words.** Host, surface, pane, anchor, region. The host
  that adopts the binding maps its own names on at its edge, with aliases
  where that keeps its call sites still.

## What a renderer's binding adds

**It never fails on a node kind it does not know.** A renderer may be older
than the host that feeds it. One unknown node must not make a whole surface
undecodable, so the decoder degrades: the unknown node becomes its first
child if it has children, else a placeholder leaf. It must not invent a
second anchor. The core is strict here and a renderer is lenient, on
purpose: a host writes trees and must be right; a renderer reads them and
must show something.

**Its layout decisions are pure functions of the tree.** What a renderer
decides from a tree (which regions exist at this width, what order a strip
of tabs runs in, whether a new tree is a re-arrangement or a replacement of
the old one) should be written as functions with the tree and a few plain
values in, a plan out, and no view hierarchy anywhere near them. That is
the only form in which those decisions can be tested without a device, and
some devices cannot be tested any other way.

A region rename is content-only: region paths are positional, so a tabs node
whose `region` name alone changed is the same region at the same path. A
renderer that keys state by region NAME must handle a rename itself.

Such functions take what they need from the host as parameters and never
reach for it: the anchor's pane id; a way to ask for a pane's caption. They
do not know what a pane shows.

## The Swift binding

The shape, as built (what exists today and what does not is in
[design.md](design.md)):

```
Package.swift                  At the repository root, beside Cargo.toml
swift/Sources/Hudson/          The binding. Foundation only
swift/Tests/HudsonTests/       Reads ../../fixtures
```

- **`Package.swift` must be at the root.** A package consumed by URL is
  found there and nowhere else. It can point its targets at `swift/…` with
  `path:`.
- **Foundation only.** No `os`, no `SwiftUI`, no `AppKit` or `UIKit`. Such a
  package also builds on Linux, so its tests can run in the same kind of CI
  job as the Rust core's.
- **Decodable first.** Nothing needs to encode a tree until a host is
  written in Swift.
- **Ratios as `Double` in the API** if the renderers that use it do their
  arithmetic in `Double`; narrowed to `Float` when compared with fixtures.
  Decoding a JSON number into `Double` reads the text, so `0.6` becomes the
  `Double` nearest 0.6, which is not the `Float` 0.6 widened. That is
  harmless for layout and wrong to compare.
- **The layout decisions** are pure functions of a `Tree` and plain values,
  with no view hierarchy near them. A host supplies the two things Hudson
  cannot know: `anchor`, the pane every surface has (the compact strip starts
  with it), and `caption: (String) -> String?`, a way to ask for a pane's
  caption by pane id. A caption the tree supplies (a tabs node's `labels`)
  wins, then `caption(paneId)`, then the neutral `"View"`. A host's own
  per-surface state (unread marks, scroll positions) is content state, not
  layout, and is not here.
- **Split ratios.** A split's `ratios` are one share per child, summing to
  about 1. `RatioSolver.dividerPositions` turns them into absolute divider
  positions for a container of a given size and divider thickness. It
  accepts a sum within `0.01` of 1 and otherwise answers `nil`, and it also
  answers `nil` at zero or negative size, for a child count that is not the
  ratio count, and for no children. Refusing to answer is the contract: it
  lets a renderer tell "no real size yet, try again on the next layout
  pass" from "done", so a caller keeps its pending ratios until an answer
  comes back. `RatioApplicationAudit` then judges per child whether the
  split landed where it was asked, and `RatioPersistencePolicy` whether a
  set of ratios is a deliberate user choice worth saving. Thresholds
  (`tolerance`, `convergenceEpsilon`, `minimumShare`) are parameters with
  defaults.
- **CI.** The repository's workflow has a `rust` job, a `swift` job on macOS
  and a `swift-linux` job in a `swift:6.0` container. Each runs `swift build`,
  then `swift test`, which includes the fixture check. The Linux job is what
  enforces "Foundation only" mechanically: a macOS build would accept an
  `import os` or `import SwiftUI`.

## The SwiftUI target

`HudsonSwiftUI` is a second library product and a separate target. It draws a
`RegionNode` (what `layoutPlan` returns at regular width): `RegionContainer`
for splits, tabbed regions and leaves, and `TabStrip`, public on its own for a
host's compact presentation. It is generic over the pane's view, takes the
host's per-region state as closures (`RegionSelection`), and gets its look
from a `ContainerStyle` read from the environment. Every size comes from the
node's shares through `SplitExtents`, which lives in the `Hudson` target so
Linux tests the arithmetic.

The package manifest declares `HudsonSwiftUI` and its tests only on macOS, so
a Linux build does not see them. CI builds the target for the iOS Simulator
with `xcodebuild`.

The rule that keeps the layers apart: the `Hudson` target never imports a UI
framework. A UI framework, design tokens and the translucent-chrome surface
belong to renderer targets; the binding stays free of all three.

### Frontmost panes and the keyboard

A tabbed region keeps every tab's content resident and hides the others with
opacity, hit testing and accessibility, so scroll position and view state
survive a switch. None of those resigns keyboard focus. Hudson therefore:

- sets `EnvironmentValues.isFrontmostPane` on each pane's content: `true` for a
  bare pane and the frontmost tab, `false` inside every hidden tab, however
  deep (the AND down the tree). It defaults to `true` outside a container;
- disables a hidden tab's content (`.disabled(true)`), so a hidden SwiftUI
  control cannot hold or receive focus. `disabled` changes the environment
  only, so the content is not rebuilt and keeps its state;
- never moves focus on a re-render.

Hudson cannot reach a platform view. A pane built on an AppKit or UIKit view
(a terminal, say) manages first responder itself, and that is the host's job.
The host hears `select(regionPath, paneId)`; when the pane it then shows sees
`isFrontmostPane` become `true` following a selection, the host's pane takes
the keyboard if that is what the host wants.

```swift
struct PlatformBackedPane: View {
    @Environment(\.isFrontmostPane) private var isFrontmost
    let model: PaneModel   // host state: holds the platform view, and a
                           // flag the host's select closure sets on a click
    var body: some View {
        PlatformView(model: model)
            .onChange(of: isFrontmost) { _, now in
                if !now { model.resignFirstResponder() }
                else if model.wasJustSelected { model.claimFirstResponder() }
            }
    }
}
```

### Open question: the main actor

The `RegionSelection` closures run on the main actor during `body`, but are
not marked `@MainActor`. The package builds in Swift 5 mode, where that is
not enforced. Marking them `@MainActor` is a source-breaking change for a
host that passes non-isolated closures, so decide it before a 1.0.

## When a binding and the core disagree

The core is the reference and the fixtures are its word. If a binding
disagrees with a fixture, the binding is wrong. If the fixture looks wrong,
that is a bug in the core: fix it there, bless the fixtures, and review the
diff. Do not edit an expected result to make a binding pass.

A fixture that a binding cannot express (a rule about comparison that turns
out not to be enough, a case the format cannot say) is worth an issue of its
own: the README's comparison rules have not yet been tried by a second
language.

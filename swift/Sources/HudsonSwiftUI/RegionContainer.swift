import SwiftUI
import Hudson

/// Draws a `RegionNode`: splits as stacks with a hairline divider, tabbed
/// regions as a strip over resident tab contents, leaves as the host's pane.
///
/// Generic over the pane's view; the host's per-region state comes in through
/// `selection`. Every size comes from the node's `shares`, through
/// `SplitExtents`.
public struct RegionContainer<Pane: View>: View {
    @Environment(\.containerStyle) private var style
    @Environment(\.isFrontmostPane) private var isFrontmostHere
    #if DEBUG
    // Read only for the DEBUG opacity assert. In release the container does
    // not depend on the whole environment, so an unrelated environment change
    // does not re-evaluate it.
    @Environment(\.self) private var environment
    #endif

    public let node: RegionNode
    let selection: RegionSelection
    let pane: (String) -> Pane

    public init(
        node: RegionNode,
        selection: RegionSelection,
        pane: @escaping (String) -> Pane
    ) {
        self.node = node
        self.selection = selection
        self.pane = pane
    }

    public var body: some View {
        switch node {
        case .bare(_, let paneId):
            AnyView(paneView(paneId))
        case .split(let direction, let children, let shares):
            AnyView(splitView(direction: direction, children: children, shares: shares))
        case .tabbed(let path, let tabs):
            AnyView(tabbedView(path: path, tabs: tabs))
        }
    }

    // MARK: - Pane

    private func paneView(_ paneId: String) -> some View {
        #if DEBUG
        style.assertContentBackgroundIsOpaque(in: environment)
        #endif
        return pane(paneId)
            .background(style.contentBackground ?? Color.clear)
    }

    // MARK: - Split

    /// `.horizontal` means a vertical divider (left | right), laid out in an
    /// `HStack`; `.vertical` means a horizontal divider (top over bottom), in
    /// a `VStack`.
    private func splitView(direction: Direction, children: [RegionNode], shares: [Double]) -> some View {
        GeometryReader { geometry in
            let span = direction == .horizontal ? geometry.size.width : geometry.size.height
            let extents = SplitExtents.extents(
                span: Double(span),
                shares: shares,
                dividerThickness: style.dividerThickness,
                count: children.count
            )
            // Each region is sized on the split's axis and fills the cross
            // axis. The arms stay separate: `HStack` and `VStack` are
            // different types.
            if direction == .horizontal {
                HStack(spacing: 0) {
                    ForEach(Array(children.enumerated()), id: \.offset) { index, child in
                        if index > 0 { divider(.vertical) }
                        recurse(child)
                            .frame(width: extents[index], height: geometry.size.height)
                    }
                }
            } else {
                VStack(spacing: 0) {
                    ForEach(Array(children.enumerated()), id: \.offset) { index, child in
                        if index > 0 { divider(.horizontal) }
                        recurse(child)
                            .frame(width: geometry.size.width, height: extents[index])
                    }
                }
            }
        }
    }

    /// A hairline separator, not a handle: no gesture, no hover, no wider hit
    /// area.
    private func divider(_ axis: Axis) -> some View {
        Rectangle()
            .fill(style.dividerColor)
            .frame(
                width: axis == .vertical ? style.dividerThickness : nil,
                height: axis == .horizontal ? style.dividerThickness : nil
            )
            .frame(maxHeight: axis == .vertical ? .infinity : nil)
            .frame(maxWidth: axis == .horizontal ? .infinity : nil)
            .accessibilityHidden(true)
    }

    // MARK: - Tabbed

    private func tabbedView(path: String, tabs: [RegionTab]) -> some View {
        let entries = tabs.map(\.entry)
        let available = entries.map(\.paneId)
        let frontmost = selection.frontmost(path, available)

        return VStack(spacing: 0) {
            TabStrip(
                entries: entries,
                frontmostPaneId: frontmost,
                caption: selection.caption(frontmost),
                isUnread: { selection.isUnread(path, $0) },
                onSelect: { selection.select(path, $0) }
            )

            // Every tab's view is built once and kept alive; switching tabs
            // toggles visibility rather than rebuilding, so scroll position
            // and other view state survive a switch.
            //
            // Opacity, hit testing and accessibility do not take keyboard
            // focus from a hidden tab, so each tab's content also learns
            // whether it is frontmost (`isFrontmostPane`, the AND down the
            // tree) and is disabled while it is not: a disabled SwiftUI
            // control cannot hold or receive focus. `disabled` only changes
            // the environment, never the view's identity, so state survives.
            ZStack {
                ForEach(tabs, id: \.entry.paneId) { tab in
                    let isFrontmostTab = tab.entry.paneId == frontmost
                    let visible = isFrontmostHere && isFrontmostTab
                    recurse(tab.content)
                        .environment(\.isFrontmostPane, visible)
                        .disabled(!visible)
                        .opacity(isFrontmostTab ? 1 : 0)
                        .allowsHitTesting(isFrontmostTab)
                        .accessibilityHidden(!isFrontmostTab)
                }
            }
        }
    }

    // MARK: - Recursion

    /// Type-erased: a view whose `body` names its own opaque type is a
    /// circular reference the compiler refuses.
    private func recurse(_ node: RegionNode) -> AnyView {
        AnyView(RegionContainer(node: node, selection: selection, pane: pane))
    }
}

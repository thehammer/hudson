/// One leaf in the flattened compact tab strip.
public struct TabPlanEntry: Equatable, Sendable {
    public let paneId:     String
    public let label:      String
    public let regionPath: String
    /// This entry's position in the strip: always equal to its index in the
    /// array `TabPlan.build` returns.
    public let tabIndex:   Int

    public init(paneId: String, label: String, regionPath: String, tabIndex: Int) {
        self.paneId = paneId
        self.label = label
        self.regionPath = regionPath
        self.tabIndex = tabIndex
    }
}

/// Flattens a `Tree` into the ordered entries a renderer's compact
/// (single-strip) presentation shows. `Tree.paneIds` discards node boundaries
/// (two `tabs` nodes merge into one undifferentiated depth-first walk), and a
/// label derived from a raw pane id would put an id in front of the user.
public enum TabPlan {

    /// The label a pane gets when neither the tree nor `caption` supplies one.
    static let fallbackCaption = "View"

    /// Flatten `tree` into ordered strip entries. The `anchor` leaf is always
    /// first, regardless of where it sits in the tree: the pane every surface
    /// has stays the head of the strip. Every other leaf follows in tree
    /// (depth-first) order, so two `tabs` nodes' children stay contiguous
    /// rather than interleaving. No leaf is dropped and no leaf is duplicated,
    /// guaranteed structurally by a single depth-first walk over `Tree`'s
    /// indirect-enum shape (no shared references, no cycles), not by post-hoc
    /// deduplication. A tree with no `anchor` leaf is planned in tree order.
    ///
    /// A label the tree supplies (a `tabs` node's `labels`) wins. Otherwise
    /// `caption(paneId)`, which is asked only for such panes (and never for an
    /// empty pane id), and if it answers `nil`, the neutral "View". The anchor's caption comes from
    /// `caption(anchor)` like any other.
    public static func build(
        tree: Tree,
        anchor: String,
        caption: (String) -> String? = { _ in nil }
    ) -> [TabPlanEntry] {
        var collected: [(paneId: String, label: String, regionPath: String)] = []

        func walk(_ node: Tree, path: String, suppliedLabel: String?) {
            switch node {
            case .leaf(let paneId):
                let label = suppliedLabel ?? (paneId.isEmpty ? nil : caption(paneId)) ?? fallbackCaption
                collected.append((paneId, label, path))
            case .split(_, let children, _):
                for (i, child) in children.enumerated() {
                    walk(child, path: RegionPath.splitChild(path, i), suppliedLabel: nil)
                }
            case .tabs(let children, let labels, _, _):
                for (i, child) in children.enumerated() {
                    let label = i < labels.count ? labels[i] : nil
                    walk(child, path: RegionPath.tabChild(path, i), suppliedLabel: label)
                }
            }
        }
        walk(tree, path: RegionPath.root, suppliedLabel: nil)

        let anchorEntries = collected.filter { $0.paneId == anchor }
        let restEntries = collected.filter { $0.paneId != anchor }
        let ordered = anchorEntries + restEntries

        return ordered.enumerated().map { i, e in
            TabPlanEntry(paneId: e.paneId, label: e.label, regionPath: e.regionPath, tabIndex: i)
        }
    }
}

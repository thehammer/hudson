import Foundation

/// Exactly what a drawn tree must contain, by structural path.
///
/// A renderer that walks a `Tree` keeps several pieces of live bookkeeping:
/// every leaf's content view (including those hosted in a tab strip), the set
/// of split-node paths an incremental repair keys off, and the metadata a
/// tabs update targets. Those can fall out of step with the tree the host
/// sent: an incremental repair can fail partway through while the renderer's
/// record of what it drew still advances as though it had succeeded, so
/// nothing notices the divergence.
///
/// `PaneRenderPlan` is the single, pure description of "what should exist,
/// and at what path". A renderer compares its live state against it and
/// rebuilds from scratch the moment they disagree, rather than trusting
/// bookkeeping that might already be wrong.
///
/// Paths follow `RegionPath`: `"root"`, `"root.0"`, `"root.0.1"` for split
/// children and `"root.tab0"` for tabs children.
public struct PaneRenderPlan: Equatable, Sendable {

    /// One `tabs` node's expected shape.
    public struct TabsNode: Equatable, Sendable {
        public let path: String
        public let paneIds: [String]
        public let labels: [String]
        public let activePaneId: String

        public init(path: String, paneIds: [String], labels: [String], activePaneId: String) {
            self.path = path
            self.paneIds = paneIds
            self.labels = labels
            self.activePaneId = activePaneId
        }
    }

    /// path -> pane id, for every leaf in the tree, including a tabs node's
    /// children: a renderer holds every pane's raw content view whether or
    /// not it is hosted inside a tab strip.
    ///
    /// Keyed by path rather than by pane id on purpose: a `[paneId: path]` map
    /// would silently collapse two leaves that (erroneously) share a pane id
    /// into one entry. Keying by path loses neither occurrence, which is what
    /// makes that violated invariant detectable at all.
    public let leafPaths: [String: String]

    /// Path of every `split` node, depth first, left to right.
    public let splitPaths: [String]

    /// Every `tabs` node's expected shape, in the same order `splitPaths`
    /// uses, so a reconciliation step walking both has one traversal to
    /// reason about.
    public let tabsNodes: [TabsNode]

    /// Every pane id this plan expects to be resident somewhere. A `Set`, so
    /// (unlike `leafPaths`) a duplicated pane id collapses here by design:
    /// this is the "how many distinct panes" view, not the "did we lose one"
    /// view.
    public var paneIds: Set<String> { Set(leafPaths.values) }

    /// Walks `tree` and produces the plan it implies.
    public static func build(from tree: Tree) -> PaneRenderPlan {
        var leafPaths: [String: String] = [:]
        var splitPaths: [String] = []
        var tabsNodes: [TabsNode] = []
        walk(tree, path: RegionPath.root, leafPaths: &leafPaths, splitPaths: &splitPaths, tabsNodes: &tabsNodes)
        return PaneRenderPlan(leafPaths: leafPaths, splitPaths: splitPaths, tabsNodes: tabsNodes)
    }

    private static func walk(
        _ node: Tree,
        path: String,
        leafPaths: inout [String: String],
        splitPaths: inout [String],
        tabsNodes: inout [TabsNode]
    ) {
        switch node {
        case .leaf(let paneId):
            leafPaths[path] = paneId

        case .split(_, let children, _):
            splitPaths.append(path)
            for (i, child) in children.enumerated() {
                walk(child, path: RegionPath.splitChild(path, i), leafPaths: &leafPaths, splitPaths: &splitPaths, tabsNodes: &tabsNodes)
            }

        case .tabs(let children, let labels, let active, _):
            // An out-of-bounds `active` resolves to the first child, the same
            // fallback every renderer of a tabs node must make.
            let childPaneIds = children.map { $0.paneIds.first ?? "unknown" }
            let activePaneId = childPaneIds.indices.contains(active) ? childPaneIds[active] : (childPaneIds.first ?? "")
            tabsNodes.append(TabsNode(path: path, paneIds: childPaneIds, labels: labels, activePaneId: activePaneId))
            for (i, child) in children.enumerated() {
                walk(child, path: RegionPath.tabChild(path, i), leafPaths: &leafPaths, splitPaths: &splitPaths, tabsNodes: &tabsNodes)
            }
        }
    }
}

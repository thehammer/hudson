import XCTest
@testable import Hudson

// MARK: - PaneRenderPlanTests

/// Behavioural tests for `PaneRenderPlan`.
///
/// A renderer builds several pieces of bookkeeping while it walks a `Tree`:
/// every leaf's content view (including tab-hosted ones), the split-node path
/// set an incremental repair keys off, and the tabs metadata a tabs update
/// targets. They can silently fall out of step with the tree the host sent.
/// `PaneRenderPlan` is the single pure description of "what should exist, and
/// at what path" that a renderer can compare its live state against. These
/// tests pin its path scheme and traversal order so a renderer cannot drift
/// from it unnoticed.
final class PaneRenderPlanTests: XCTestCase {

    // MARK: - Fixtures

    private func leaf(_ id: String) -> Tree { .leaf(paneId: id) }

    private func split(
        _ direction: Direction = .horizontal,
        _ children: [Tree],
        _ ratios: [Double]
    ) -> Tree {
        .split(direction: direction, children: children, ratios: ratios)
    }

    private func tabs(_ children: [Tree], _ labels: [String], active: Int) -> Tree {
        .tabs(children: children, labels: labels, active: active, region: nil)
    }

    // MARK: 1. Plain leaf tree

    func testAPlainLeafTreeProducesASingleRootLeafAndNothingElse() {
        let plan = PaneRenderPlan.build(from: leaf("main"))
        XCTAssertEqual(plan.leafPaths, ["root": "main"])
        XCTAssertEqual(plan.splitPaths, [])
        XCTAssertEqual(plan.tabsNodes, [])
        XCTAssertEqual(plan.paneIds, ["main"])
    }

    // MARK: 2. Nested split

    func testATwoChildSplitProducesOneSplitPathAndTwoIndexedLeafPaths() {
        let tree = split(.vertical, [leaf("list"), leaf("main")], [0.6, 0.4])
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.splitPaths, ["root"])
        XCTAssertEqual(plan.leafPaths, ["root.0": "list", "root.1": "main"])
        XCTAssertEqual(plan.tabsNodes, [])
    }

    // MARK: 3. Tabs node

    func testATabsNodeProducesATabsNodeEntryAndDotTabIndexedLeafPaths() {
        let tree = tabs([leaf("a"), leaf("b")], ["A", "B"], active: 1)
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.tabsNodes, [
            PaneRenderPlan.TabsNode(path: "root", paneIds: ["a", "b"], labels: ["A", "B"], activePaneId: "b"),
        ])
        XCTAssertEqual(plan.leafPaths, ["root.tab0": "a", "root.tab1": "b"])
        XCTAssertEqual(plan.splitPaths, [])
        XCTAssertEqual(plan.paneIds, ["a", "b"])
    }

    // MARK: 4. A nested split and tabs tree

    func testATreeWithANestedSplitAndATabsNodeIsPlannedExactly() {
        // A vertical outer split, a horizontal split in its first slot, and a
        // tabs region (Conversation / Diff) nested inside that inner split's
        // second slot.
        let tree = split(.vertical, [
            split(.horizontal, [
                leaf("list"),
                tabs([leaf("detail.0"), leaf("detail.1")], ["Conversation", "Diff"], active: 1),
            ], [0.5, 0.5]),
            leaf("main"),
        ], [0.6, 0.4])

        let plan = PaneRenderPlan.build(from: tree)

        XCTAssertEqual(plan.tabsNodes, [
            PaneRenderPlan.TabsNode(
                path: "root.0.1",
                paneIds: ["detail.0", "detail.1"],
                labels: ["Conversation", "Diff"],
                activePaneId: "detail.1"
            ),
        ])
        XCTAssertEqual(plan.splitPaths, ["root", "root.0"], "split paths must be depth-first: outer split before the nested one")
        XCTAssertEqual(plan.leafPaths, [
            "root.0.0": "list",
            "root.0.1.tab0": "detail.0",
            "root.0.1.tab1": "detail.1",
            "root.1": "main",
        ])
    }

    // MARK: 5. Out-of-bounds active index falls back to the first tab

    func testATabsNodeWithAnOutOfBoundsActiveIndexResolvesToTheFirstChild() {
        // Every renderer of a tabs node must make this same fallback
        // decision: an out-of-bounds `active` resolves to the first child.
        let tree = tabs([leaf("a"), leaf("b")], ["A", "B"], active: 5)
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.tabsNodes.first?.activePaneId, "a")
    }

    func testATabsNodeWithANegativeActiveIndexAlsoResolvesToTheFirstChild() {
        let tree = tabs([leaf("a"), leaf("b")], ["A", "B"], active: -1)
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.tabsNodes.first?.activePaneId, "a")
    }

    // MARK: 6. Duplicate pane ids must not collapse in leafPaths

    func testTwoLeavesSharingThePaneIdAreBothPresentInLeafPathsKeyedByPath() {
        let tree = split(.horizontal, [leaf("dup"), leaf("dup")], [0.5, 0.5])
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.leafPaths.count, 2, """
            leafPaths is keyed by path, not by pane id — a [paneId: path] dict would have silently collapsed \
            these two occurrences of "dup" into one entry, hiding one of the two rendered leaves from any \
            reconciliation step built on top of this plan.
            """)
        XCTAssertEqual(plan.leafPaths, ["root.0": "dup", "root.1": "dup"])
        XCTAssertEqual(plan.paneIds, ["dup"], "the Set collapses duplicates by design — only leafPaths must not")
    }

    // MARK: - Edge cases

    func testASplitWithNoChildrenStillContributesItsOwnSplitPathButNoLeaves() {
        let tree = split(.horizontal, [], [])
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.splitPaths, ["root"])
        XCTAssertEqual(plan.leafPaths, [:])
        XCTAssertEqual(plan.tabsNodes, [])
    }

    func testATabsNodeWithNoChildrenProducesAnEmptyTabsNodeEntry() {
        let tree = tabs([], [], active: 0)
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.tabsNodes, [
            PaneRenderPlan.TabsNode(path: "root", paneIds: [], labels: [], activePaneId: ""),
        ])
        XCTAssertEqual(plan.leafPaths, [:])
    }

    func testTwoSiblingTabsNodesAreReportedInLeftToRightOrder() {
        let tree = split(.horizontal, [
            tabs([leaf("a")], ["A"], active: 0),
            tabs([leaf("b")], ["B"], active: 0),
        ], [0.5, 0.5])
        let plan = PaneRenderPlan.build(from: tree)
        XCTAssertEqual(plan.tabsNodes.map(\.path), ["root.0", "root.1"], """
            tabsNodes must be reported in the same left-to-right, depth-first order as splitPaths — a \
            reconciliation step iterating both needs a stable, predictable order.
            """)
    }
}

// MARK: - Agreement with the shared contract

private let fixturesDir = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()  // HudsonTests
    .deletingLastPathComponent()  // Tests
    .deletingLastPathComponent()  // swift
    .deletingLastPathComponent()  // repository root
    .appendingPathComponent("fixtures")

final class RenderPlanRegionPathTests: XCTestCase {
    /// The render plan and the layout's region paths are two views of one
    /// tree and must name the same places. A region is a path that hosts
    /// panes: a leaf that is not a direct tabs child, or a tabs node itself;
    /// the root is always one.
    func testTheRenderPlansPathsEqualTheRegionPathsForEveryTreeFixture() throws {
        let data = try Data(contentsOf: fixturesDir.appendingPathComponent("trees.json"))
        let entries = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [[String: Any]])
        XCTAssertFalse(entries.isEmpty)
        for entry in entries {
            let name = entry["name"] as? String ?? "?"
            let json = try XCTUnwrap(entry["tree"], name)
            let tree = try JSONDecoder().decode(Tree.self, from: JSONSerialization.data(withJSONObject: json))
            let plan = PaneRenderPlan.build(from: tree)

            // `leafPaths` names every leaf; `LayoutRegions` names regions, and a
            // leaf that is a direct child of a tabs node is not a region of its
            // own: the tabs node hosts it. So the leaves whose last segment is
            // `tab<n>` are held out of the comparison here, and checked
            // separately below against the tabs nodes that host them.
            func isTabChild(_ path: String) -> Bool {
                path.split(separator: ".").last?.hasPrefix("tab") ?? false
            }
            var planned = Set(plan.leafPaths.keys.filter { !isTabChild($0) })
            planned.formUnion(plan.tabsNodes.map(\.path))
            planned.insert(RegionPath.root)

            XCTAssertEqual(planned, LayoutRegions.allPaths(in: tree), name)

            // The held-out leaves: each is a tab child of a tabs node that is a
            // region, and sits at its own index in that node's `paneIds`. (A tab
            // child that is itself a split or a tabs node has no `tab<n>` leaf
            // and is not covered here.)
            let regions = LayoutRegions.allPaths(in: tree)
            let tabChildLeaves = plan.leafPaths.filter { isTabChild($0.key) }
            for (path, paneId) in tabChildLeaves {
                let host = String(path[..<path.lastIndex(of: ".")!])
                XCTAssertTrue(regions.contains(host), "\(name): \(path) has no hosting region")
                let node = try XCTUnwrap(plan.tabsNodes.first { $0.path == host }, name)
                let index = try XCTUnwrap(Int(path[path.index(after: path.lastIndex(of: ".")!)...].dropFirst(3)), path)
                XCTAssertTrue(node.paneIds.indices.contains(index), "\(name): \(path) is past the node's tabs")
                if node.paneIds.indices.contains(index) {
                    XCTAssertEqual(node.paneIds[index], paneId, "\(name): \(path)")
                }
            }

            // `splitPaths` is not compared with `LayoutRegions`: a split hosts
            // no panes and holds no state, so it is never a region. The two
            // describe different sets, and agree only in that no split other
            // than the root is a region.
            for split in plan.splitPaths where split != RegionPath.root {
                XCTAssertFalse(regions.contains(split), "\(name): split \(split) is a region")
            }
            XCTAssertEqual(plan.paneIds, Set(tree.paneIds), name)
        }
    }
}

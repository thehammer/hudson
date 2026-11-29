// Behavioural tests for `TabPlan`: flattening a `Tree` into the ordered strip
// entries a renderer shows as a single tab strip, and the caption rule (a
// tree-supplied label, then the caller's caption lookup, then the neutral
// "View") that replaces deriving a label from a raw pane id.
import XCTest
@testable import Hudson

final class TabPlanTests: XCTestCase {

    /// The pane every surface has, in these tests.
    private let anchor = "main"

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

    // MARK: - Ordering: anchor first, tabs runs contiguous, nothing dropped/duplicated

    func testSingleAnchorLeafProducesOneEntry() {
        let entries = TabPlan.build(tree: leaf("main"), anchor: anchor)
        XCTAssertEqual(entries.map(\.paneId), ["main"])
    }

    func testAnchorLeafIsAlwaysFirstRegardlessOfItsPositionInTheTree() {
        // the anchor is the *second* child here — the strip must still put it first.
        let tree = split(.horizontal, [
            tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0),
            leaf("main")
        ], [0.5, 0.5])
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(entries.first?.paneId, "main")
    }

    func testTwoTabsNodesProduceContiguousRunsInTreeOrderNotInterleaved() {
        let tree = split(.horizontal, [
            leaf("main"),
            split(.vertical, [
                tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0),
                tabs([leaf("c"), leaf("d")], ["C", "D"], active: 0)
            ], [0.5, 0.5])
        ], [0.3, 0.7])
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(entries.map(\.paneId), ["main", "a", "b", "c", "d"])
    }

    func testNoLeafDroppedOrDuplicatedForANestedTabsSplitTabsShape() {
        let tree = split(.horizontal, [
            tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0),
            split(.vertical, [
                leaf("main"),
                tabs([leaf("c"), leaf("d")], ["C", "D"], active: 0)
            ], [0.5, 0.5])
        ], [0.4, 0.6])
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(Set(entries.map(\.paneId)), Set(tree.paneIds), "every leaf must appear, none invented")
        XCTAssertEqual(entries.count, tree.paneIds.count, "no leaf may appear more than once")
    }

    // MARK: - Labels: positional from `labels`, with fallback

    func testLabelsAreUsedPositionallyWhenPresent() {
        let tree = tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 0)
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(entries.first(where: { $0.paneId == "ticket" })?.label, "Ticket")
        XCTAssertEqual(entries.first(where: { $0.paneId == "activity" })?.label, "Activity")
    }

    func testLabelsShorterThanChildrenFallsBackForMissingEntriesWithoutCrashing() {
        // Only one label for two children — the second must fall back to its
        // caption rather than crash on an out-of-range index.
        let tree = tabs([leaf("ticket"), leaf("thediff")], ["Ticket"], active: 0)
        let caption: (String) -> String? = { $0 == "thediff" ? "Diff" : nil }
        let entries = TabPlan.build(tree: tree, anchor: anchor, caption: caption)
        XCTAssertEqual(entries.first(where: { $0.paneId == "ticket" })?.label, "Ticket")
        XCTAssertEqual(entries.first(where: { $0.paneId == "thediff" })?.label, "Diff")
    }

    func testLabelsLongerThanChildrenIgnoresExtrasWithoutCrashing() {
        let tree = tabs([leaf("ticket")], ["Ticket", "Extra1", "Extra2"], active: 0)
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        let matching = entries.filter { $0.paneId == "ticket" }
        XCTAssertEqual(matching.count, 1)
        XCTAssertEqual(matching.first?.label, "Ticket")
        XCTAssertEqual(entries.count, 1, "exactly children.count entries for this tabs node — extras never read")
    }

    func testASplitChildLeafNeverInsideTabsAlwaysGetsACaptionFallbackLabel() {
        // A leaf that's a split child has nothing that could supply a data
        // label — Split carries no labels array — so it must always fall back.
        let tree = split(.horizontal, [leaf("main"), leaf("thecode")], [0.5, 0.5])
        let caption: (String) -> String? = { $0 == "thecode" ? "File" : nil }
        let entries = TabPlan.build(tree: tree, anchor: anchor, caption: caption)
        XCTAssertEqual(entries.first(where: { $0.paneId == "thecode" })?.label, "File")
    }

    // MARK: - Captions: supplied by the caller, never derived from the pane id

    func testTheAnchorsCaptionComesFromTheCaptionLookupLikeAnyOtherPane() {
        let tree = split(.horizontal, [leaf("main"), leaf("x")], [0.5, 0.5])
        let caption: (String) -> String? = { $0 == "main" ? "Home" : nil }
        let entries = TabPlan.build(tree: tree, anchor: anchor, caption: caption)
        XCTAssertEqual(entries.first(where: { $0.paneId == "main" })?.label, "Home")
        XCTAssertEqual(entries.first(where: { $0.paneId == "x" })?.label, "View")
    }

    func testTheAnchorWithNoCaptionGetsTheNeutralFallbackLikeAnyOtherPane() {
        let entries = TabPlan.build(tree: leaf("main"), anchor: anchor)
        XCTAssertEqual(entries.first?.label, "View")
    }

    func testACaptionIsDrivenByTheLookupNotThePaneId() {
        let tree = split(.horizontal, [leaf("main"), leaf("a"), leaf("b")], [0.3, 0.3, 0.4])
        let captions = ["a": "Queue", "b": "Diff"]
        let entries = TabPlan.build(tree: tree, anchor: anchor, caption: { captions[$0] })
        XCTAssertEqual(entries.first(where: { $0.paneId == "a" })?.label, "Queue")
        XCTAssertEqual(entries.first(where: { $0.paneId == "b" })?.label, "Diff")
    }

    func testAPaneTheCaptionLookupDoesNotKnowGetsView() {
        let tree = split(.horizontal, [leaf("main"), leaf("x")], [0.5, 0.5])
        let entries = TabPlan.build(tree: tree, anchor: anchor, caption: { _ in nil })
        XCTAssertEqual(entries.map(\.label), ["View", "View"])
    }

    func testATreeSuppliedLabelBeatsTheCaptionLookup() {
        let tree = tabs([leaf("a"), leaf("b")], ["Given"], active: 0)
        let entries = TabPlan.build(tree: tree, anchor: anchor, caption: { _ in "Looked up" })
        XCTAssertEqual(entries.first(where: { $0.paneId == "a" })?.label, "Given")
        XCTAssertEqual(entries.first(where: { $0.paneId == "b" })?.label, "Looked up")
    }

    func testTheCaptionLookupIsAskedOnlyForPanesTheTreeSuppliesNoLabelFor() {
        let tree = split(.horizontal, [
            leaf("main"),
            tabs([leaf("a"), leaf("b"), leaf("c")], ["A", "B"], active: 0)
        ], [0.5, 0.5])
        var asked: [String] = []
        _ = TabPlan.build(tree: tree, anchor: anchor, caption: { asked.append($0); return nil })
        XCTAssertEqual(asked.sorted(), ["c", "main"], "a and b have tree labels, so they are never asked about")
    }

    func testASurfaceWithNoAnchorLeafStillPlansInTreeOrder() {
        let tree = split(.horizontal, [leaf("a"), tabs([leaf("b"), leaf("c")], ["B", "C"], active: 0)], [0.5, 0.5])
        let entries = TabPlan.build(tree: tree, anchor: "absent")
        XCTAssertEqual(entries.map(\.paneId), ["a", "b", "c"])
        XCTAssertEqual(entries.map(\.tabIndex), [0, 1, 2])
    }

    // MARK: - A pane the caption lookup knows nothing about still gets a valid label

    func testAPaneWithNoCaptionYetStillGetsAValidFallbackLabel() {
        let tree = tabs([leaf("ticket"), leaf("notyetloaded")], ["Ticket"], active: 0)
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(entries.first(where: { $0.paneId == "notyetloaded" })?.label, "View")
    }

    // MARK: - Region paths: literal strings must match the `RegionPath`
    // convention ("root", "root.0", "root.tab0", ...), which renderers share.

    func testRegionPathForALeafDirectlyUnderRootIsRoot() {
        let entries = TabPlan.build(tree: leaf("main"), anchor: anchor)
        XCTAssertEqual(entries.first?.regionPath, "root")
    }

    func testRegionPathForTheFirstChildOfARootSplitIsRootDotZero() {
        let tree = split(.horizontal, [leaf("main"), leaf("thecode")], [0.5, 0.5])
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(entries.first(where: { $0.paneId == "main" })?.regionPath, "root.0")
        XCTAssertEqual(entries.first(where: { $0.paneId == "thecode" })?.regionPath, "root.1")
    }

    func testRegionPathForTheFirstChildOfARootTabsNodeIsRootDotTabZero() {
        let tree = tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 0)
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        XCTAssertEqual(entries.first(where: { $0.paneId == "ticket" })?.regionPath, "root.tab0")
        XCTAssertEqual(entries.first(where: { $0.paneId == "activity" })?.regionPath, "root.tab1")
    }

    // MARK: - tabIndex matches final array position

    func testTabIndexMatchesEachEntrysFinalPositionInTheReturnedArray() {
        let tree = split(.horizontal, [
            tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0),
            leaf("main")
        ], [0.5, 0.5])
        let entries = TabPlan.build(tree: tree, anchor: anchor)
        for (i, entry) in entries.enumerated() {
            XCTAssertEqual(entry.tabIndex, i, "tabIndex must equal the entry's own position in the array")
        }
    }

    // MARK: - No entry's label is ever the pane id or its capitalized form
    // The fallback is the neutral "View" and a caption is the caller's, so a
    // label is never derived from an id. Proven over realistic ids with
    // varied and missing captions, so the fallback path is what's exercised.

    func testNoLabelEverEqualsItsPaneIdOrCapitalizedPaneId() {
        struct Case { let id: String; let caption: String? }
        let cases: [Case] = [
            Case(id: "detail-1", caption: "Diff"),
            Case(id: "worklist", caption: "Queue"),
            Case(id: "pane_3", caption: nil),
        ]
        for c in cases {
            // A single-child tabs node with no label supplied forces the
            // caption/fallback path for every case.
            let tree = tabs([leaf(c.id)], [], active: 0)
            let entries = TabPlan.build(tree: tree, anchor: anchor, caption: { $0 == c.id ? c.caption : nil })
            let label = entries.first?.label
            XCTAssertNotEqual(label, c.id, "label for \(c.id) must never equal the raw pane id")
            XCTAssertNotEqual(label, c.id.capitalized, "label for \(c.id) must never equal paneId.capitalized")
        }
    }

    // MARK: - Empty pane id

    func testCompactNeverAsksForACaptionForAnEmptyPaneId() {
        var asked: [String] = []
        let tree = Tree.tabs(children: [.leaf(paneId: "a"), .leaf(paneId: "")], labels: [], active: 0, region: nil)
        let entries = TabPlan.build(tree: tree, anchor: "a", caption: { asked.append($0); return "Cap" })
        XCTAssertEqual(asked, ["a"])
        XCTAssertEqual(entries.map(\.label), ["Cap", "View"])
    }

    func testRegularNeverAsksForACaptionForAnEmptyPaneId() {
        var asked: [String] = []
        let tree = Tree.tabs(children: [.leaf(paneId: "a"), .leaf(paneId: "")], labels: [], active: 0, region: nil)
        let plan = layoutPlan(tree: tree, width: .regular, anchor: "a", caption: { asked.append($0); return "Cap" })
        guard case .regions(.tabbed(_, let tabs)) = plan else { return XCTFail("expected a top-level .tabbed region") }
        XCTAssertEqual(asked, ["a"])
        XCTAssertEqual(tabs.map(\.entry.label), ["Cap", "View"])
    }
}

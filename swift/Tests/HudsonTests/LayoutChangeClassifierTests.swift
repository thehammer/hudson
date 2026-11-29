// Behavioural tests for `LayoutChangeClassifier`.
//
// The classifier is what a renderer keys its "don't fight the user" transition
// table on: `.contentOnly`/`.identical` must never move the frontmost pane,
// while `.activeTabOnly`/`.tabMembership`/`.splitTopology` may. Every case
// below that must NOT produce `.splitTopology` also protects that distinction
// one level up.
import XCTest
@testable import Hudson

final class LayoutChangeClassifierTests: XCTestCase {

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

    // MARK: - .identical

    func testByteIdenticalTreesClassifyAsIdentical() {
        let tree = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: tree, new: tree), .identical)
    }

    func testEqualButSeparatelyConstructedTreesClassifyAsIdentical() {
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .identical)
    }

    // MARK: - .contentOnly / .identical (nothing structural, the common case)

    func testSameShapeAndIdsClassifiesAsIdentical() {
        // Two separately-built trees with identical shape/ids/ratios are `==`,
        // so this is `.identical`, not `.contentOnly` — see `LayoutChange`'s
        // doc comment on `.contentOnly` for why the latter is a defensive
        // bucket rather than one this comparison can actually produce today.
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .identical)
    }

    // MARK: - .splitTopology

    func testDirectionOnlyChangeIsClassifiedAsSplitTopologyNotSwallowed() {
        // Same pane ids, same order, same ratios — only direction differs.
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.vertical, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    func testRatiosOnlyChangeIsClassifiedAsSplitTopologyNotSwallowed() {
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), leaf("jobs")], [0.3, 0.7])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    func testChildCountChangeIsSplitTopology() {
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), leaf("jobs"), leaf("log")], [0.34, 0.33, 0.33])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    func testLeafSwappedForADifferentPaneAtTheSamePositionIsSplitTopology() {
        // Same split shape, same ratios — but a different pane occupies the
        // second slot. Not a tabs concern, so it must still force a rebuild.
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), leaf("notes")], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    func testALeafBecomingASplitAtAFixedPositionIsSplitTopology() {
        let old = split(.horizontal, [leaf("main"), leaf("jobs")], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), split(.vertical, [leaf("jobs"), leaf("log")], [0.5, 0.5])], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    // MARK: - .activeTabOnly (no teardown)

    func testActiveTabChangeAloneIsClassifiedAsActiveTabOnly() {
        let old = split(.horizontal, [leaf("main"), tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 0)], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 1)], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .activeTabOnly(paths: ["root.1"]))
    }

    func testActiveTabChangeIsNeverClassifiedAsSplitTopology() {
        // Sanity: an active-only change must never be reported as
        // .splitTopology — that's the one case that would clear any
        // user-dragged split state a platform keeps, and switching tabs
        // must never trigger it.
        let old = tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0)
        let new = tabs([leaf("a"), leaf("b")], ["A", "B"], active: 1)
        XCTAssertNotEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    // MARK: - .tabMembership (opening/closing/reordering/relabeling a tab)

    func testOpeningANewTabIsClassifiedAsTabMembershipNotSplitTopology() {
        let old = split(.horizontal, [leaf("main"), tabs([leaf("ticket")], ["Ticket"], active: 0)], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 0)], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .tabMembership(paths: ["root.1"]))
    }

    func testClosingATabIsClassifiedAsTabMembership() {
        let old = split(.horizontal, [leaf("main"), tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 0)], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), tabs([leaf("ticket")], ["Ticket"], active: 0)], [0.5, 0.5])
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .tabMembership(paths: ["root.1"]))
    }

    func testRelabelingATabWithNoMembershipChangeIsClassifiedAsTabMembership() {
        let old = tabs([leaf("ticket")], ["Ticket"], active: 0)
        let new = tabs([leaf("ticket")], ["Ticket (updated)"], active: 0)
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .tabMembership(paths: ["root"]))
    }

    func testReorderingTabsIsClassifiedAsTabMembership() {
        let old = tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0)
        let new = tabs([leaf("b"), leaf("a")], ["B", "A"], active: 0)
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .tabMembership(paths: ["root"]))
    }

    func testTabMembershipChangeIsNeverClassifiedAsSplitTopology() {
        let old = split(.horizontal, [leaf("main"), tabs([leaf("ticket")], ["Ticket"], active: 0)], [0.5, 0.5])
        let new = split(.horizontal, [leaf("main"), tabs([leaf("ticket"), leaf("activity")], ["Ticket", "Activity"], active: 0)], [0.5, 0.5])
        XCTAssertNotEqual(
            LayoutChangeClassifier.classify(old: old, new: new), .splitTopology,
            "opening a tab must never be classified in the structural-rebuild bucket"
        )
    }

    // MARK: - A host's own per-surface state is out of scope for this classifier

    // Which pane has the person's attention is a host's state, not part of a
    // `Tree`. This classifier only ever sees trees, so there is nothing to test
    // here; a host that keeps such state tests its own handling of a change.

    // MARK: - Split topology recursion

    func testSplitTopologyChangeNestedInsideATabsRegionIsDetected() {
        // A tab child that is itself a changed split must still be caught —
        // the split signature walk recurses into tab children.
        let old = tabs(
            [split(.horizontal, [leaf("a"), leaf("b")], [0.5, 0.5])],
            ["Nested"],
            active: 0
        )
        let new = tabs(
            [split(.vertical, [leaf("a"), leaf("b")], [0.5, 0.5])],
            ["Nested"],
            active: 0
        )
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .splitTopology)
    }

    func testDeeplyNestedActiveTabChangeReportsItsOwnPath() {
        let old = split(
            .horizontal,
            [leaf("main"),
             split(.vertical, [tabs([leaf("a"), leaf("b")], ["A", "B"], active: 0), leaf("footer")], [0.7, 0.3])],
            [0.5, 0.5]
        )
        let new = split(
            .horizontal,
            [leaf("main"),
             split(.vertical, [tabs([leaf("a"), leaf("b")], ["A", "B"], active: 1), leaf("footer")], [0.7, 0.3])],
            [0.5, 0.5]
        )
        XCTAssertEqual(LayoutChangeClassifier.classify(old: old, new: new), .activeTabOnly(paths: ["root.1.0"]))
    }

    // MARK: - region rename

    func testRegionOnlyChangeOnATabsNodeIsContentOnlyNotIdentical() {
        func named(_ region: String?) -> Tree {
            .tabs(children: [leaf("a"), leaf("b")], labels: [], active: 0, region: region)
        }
        let change = LayoutChangeClassifier.classify(old: named("one"), new: named("two"))
        XCTAssertNotEqual(change, .identical, "the trees are not equal, so this is not identical")
        XCTAssertEqual(change, .contentOnly, "region paths are positional: a rename is content-only")
    }
}

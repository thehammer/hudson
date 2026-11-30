import SwiftUI
import XCTest
import Hudson
@testable import HudsonSwiftUI

/// What each pane's content reads from `isFrontmostPane`. Keyboard focus
/// itself cannot be tested headlessly; see the PR for the manual check.
@MainActor
final class FrontmostPaneTests: XCTestCase {

    private final class Box {
        var seen: [String: Bool] = [:]
        var created: [String: Int] = [:]
    }

    /// Records the value it reads, and counts how many times its state object
    /// was created (a rebuilt view would create it again).
    private struct Probe: View {
        let id: String
        let box: Box
        @Environment(\.isFrontmostPane) private var frontmost
        @StateObject private var token: Token

        init(id: String, box: Box) {
            self.id = id
            self.box = box
            // The autoclosure runs once per view identity, not per struct init.
            _token = StateObject(wrappedValue: Token { box.created[id, default: 0] += 1 })
        }

        var body: some View {
            box.seen[id] = frontmost
            return Text(id)
        }
    }

    private final class Token: ObservableObject {
        init(_ onCreate: () -> Void) { onCreate() }
    }

    private final class Front: ObservableObject {
        @Published var id: [String: String]
        init(_ id: [String: String]) { self.id = id }
    }

    private struct Host: View {
        @ObservedObject var front: Front
        let node: RegionNode
        let box: Box
        var body: some View {
            RegionContainer(
                node: node,
                selection: RegionSelection(
                    frontmost: { path, available in
                        let want = front.id[path]
                        return available.contains(want ?? "") ? want! : available.first ?? ""
                    },
                    isUnread: { _, _ in false },
                    caption: { _ in nil },
                    select: { _, _ in }
                )
            ) { Probe(id: $0, box: box) }
            .frame(width: 400, height: 300)
        }
    }

    private func tabbed(_ path: String, _ contents: [(String, RegionNode)]) -> RegionNode {
        .tabbed(path: path, tabs: contents.enumerated().map { index, item in
            RegionTab(
                entry: TabPlanEntry(paneId: item.0, label: item.0, regionPath: path, tabIndex: index),
                content: item.1
            )
        })
    }

    private func bare(_ id: String) -> RegionNode { .bare(path: id, paneId: id) }

    private func render(_ node: RegionNode, front: Front = Front([:]), box: Box = Box()) -> (Box, Front, ImageRenderer<Host>) {
        let renderer = ImageRenderer(content: Host(front: front, node: node, box: box))
        _ = renderer.cgImage
        return (box, front, renderer)
    }

    func testABarePaneIsFrontmost() {
        let (box, _, _) = render(bare("a"))
        XCTAssertEqual(box.seen, ["a": true])
    }

    func testOnlyTheFrontmostTabIsFrontmost() {
        let (box, _, _) = render(tabbed("r", [("a", bare("a")), ("b", bare("b"))]))
        XCTAssertEqual(box.seen, ["a": true, "b": false])
    }

    func testEverythingInsideAHiddenTabIsHidden() {
        let hidden = RegionNode.split(
            direction: .horizontal,
            children: [
                bare("s0"),
                tabbed("inner", [("t0", bare("t0")), ("t1", bare("t1"))]),
            ],
            shares: [0.5, 0.5]
        )
        let (box, _, _) = render(tabbed("r", [("a", bare("a")), ("b", hidden)]))
        XCTAssertEqual(box.seen, ["a": true, "s0": false, "t0": false, "t1": false])
    }

    func testANestedTabbedRegionInTheFrontmostTabKeepsItsOwnFrontmost() {
        let inner = tabbed("inner", [("t0", bare("t0")), ("t1", bare("t1"))])
        let (box, _, _) = render(tabbed("r", [("a", inner), ("b", bare("b"))]))
        XCTAssertEqual(box.seen, ["t0": true, "t1": false, "b": false])
    }

    func testSwitchingTheFrontmostTabFlipsTheValues() {
        let front = Front([:])
        let node = tabbed("r", [("a", bare("a")), ("b", bare("b"))])
        let (box, _, renderer) = render(node, front: front)
        XCTAssertEqual(box.seen, ["a": true, "b": false])
        front.id["r"] = "b"
        renderer.content = Host(front: front, node: node, box: box)
        _ = renderer.cgImage
        XCTAssertEqual(box.seen, ["a": false, "b": true])
    }

    func testSwitchingDoesNotRebuildHiddenContent() {
        let front = Front([:])
        let node = tabbed("r", [("a", bare("a")), ("b", bare("b"))])
        let (box, _, renderer) = render(node, front: front)
        XCTAssertEqual(box.created, ["a": 1, "b": 1])
        front.id["r"] = "b"
        renderer.content = Host(front: front, node: node, box: box)
        _ = renderer.cgImage
        XCTAssertEqual(box.seen["b"], true, "the switch was not rendered")
        XCTAssertEqual(box.created, ["a": 1, "b": 1], "a tab's state was recreated by the switch")
    }
}

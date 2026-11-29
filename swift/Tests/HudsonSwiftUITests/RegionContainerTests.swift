import SwiftUI
import XCTest
import Hudson
@testable import HudsonSwiftUI

@MainActor
final class RegionContainerTests: XCTestCase {

    private func entry(_ id: String, _ index: Int, path: String) -> TabPlanEntry {
        TabPlanEntry(paneId: id, label: id, regionPath: path, tabIndex: index)
    }

    private var selection: RegionSelection {
        RegionSelection(
            frontmost: { _, available in available.first ?? "" },
            isUnread: { _, paneId in paneId == "detail" },
            caption: { $0 == "list" ? "a caption" : nil },
            select: { _, _ in }
        )
    }

    private func tabbed(_ path: String, _ ids: [String]) -> RegionNode {
        .tabbed(path: path, tabs: ids.enumerated().map { index, id in
            RegionTab(
                entry: entry(id, index, path: "\(path)/tab\(index)"),
                content: .bare(path: "\(path)/tab\(index)", paneId: id)
            )
        })
    }

    private func assertRenders(_ node: RegionNode, file: StaticString = #filePath, line: UInt = #line) {
        let view = RegionContainer(node: node, selection: selection) { id in
            Text(id)
        }
        .frame(width: 400, height: 300)
        let renderer = ImageRenderer(content: view)
        XCTAssertNotNil(renderer.cgImage, file: file, line: line)
    }

    func testABareLeafRenders() {
        assertRenders(.bare(path: "", paneId: "main"))
    }

    func testASplitRendersInBothDirections() {
        for direction in [Direction.horizontal, .vertical] {
            assertRenders(.split(
                direction: direction,
                children: [.bare(path: "s0", paneId: "list"), .bare(path: "s1", paneId: "detail")],
                shares: [0.4, 0.6]
            ))
        }
    }

    func testANestedSplitRenders() {
        assertRenders(.split(
            direction: .horizontal,
            children: [
                .bare(path: "s0", paneId: "list"),
                .split(
                    direction: .vertical,
                    children: [.bare(path: "s1/s0", paneId: "detail"), .bare(path: "s1/s1", paneId: "main")],
                    shares: [0.5, 0.5]
                ),
            ],
            shares: [0.3, 0.7]
        ))
    }

    func testATabbedRegionRenders() {
        assertRenders(tabbed("", ["list", "detail"]))
    }

    func testTabsInsideASplitRender() {
        assertRenders(.split(
            direction: .horizontal,
            children: [.bare(path: "s0", paneId: "main"), tabbed("s1", ["list", "detail"])],
            shares: [0.5, 0.5]
        ))
    }

    func testAShortSharesArrayStillRenders() {
        assertRenders(.split(
            direction: .horizontal,
            children: [.bare(path: "s0", paneId: "list"), .bare(path: "s1", paneId: "detail")],
            shares: [0.5]
        ))
    }
}

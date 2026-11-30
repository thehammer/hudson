import SwiftUI
import XCTest
import Hudson
@testable import HudsonSwiftUI

/// Two promises about the containers that a host relied on and can no longer
/// check from its own sources. Each is pinned twice: by what is drawn, and by
/// what the source says, so a break shows up even where rendering cannot.
@MainActor
final class ContainerInvariantTests: XCTestCase {

    // MARK: - The unread indicator never changes the strip's layout

    private func strip(unread: Set<String>) -> some View {
        TabStrip(
            entries: [
                TabPlanEntry(paneId: "a", label: "alpha", regionPath: "r", tabIndex: 0),
                TabPlanEntry(paneId: "b", label: "beta", regionPath: "r", tabIndex: 1),
            ],
            frontmostPaneId: "a",
            isUnread: { unread.contains($0) },
            onSelect: { _ in }
        )
        .fixedSize()
    }

    func testAnUnreadTabDoesNotChangeTheStripsSize() throws {
        let read = ImageRenderer(content: strip(unread: []))
        let unread = ImageRenderer(content: strip(unread: ["b"]))
        let readSize = try XCTUnwrap(read.cgImage).size
        let unreadSize = try XCTUnwrap(unread.cgImage).size
        XCTAssertGreaterThan(readSize.width, 0)
        XCTAssertEqual(readSize, unreadSize)
    }

    func testTheIndicatorSourceIsAlwaysPresentAndToggledByOpacity() throws {
        let source = try Self.source("TabStrip.swift")
        let range = try XCTUnwrap(source.range(of: "Circle()"), "the indicator view is gone")
        let after = source[range.upperBound...].prefix(200)
        XCTAssertTrue(after.contains(".opacity("), "the indicator is not toggled by opacity")

        // Nothing before the indicator, in its enclosing label, opens a
        // conditional keyed on unread.
        let before = source[..<range.lowerBound]
        let label = before.suffix(from: before.range(of: "HStack(spacing: 4)", options: .backwards)?.lowerBound ?? before.startIndex)
        XCTAssertFalse(label.contains("if unread"), "the indicator is conditionally inserted")
        XCTAssertFalse(label.contains("if isUnread"), "the indicator is conditionally inserted")
    }

    // MARK: - One strip for both widths

    func testTheTabbedRegionDrawsTheSharedPublicStrip() throws {
        let source = try Self.source("RegionContainer.swift")
        XCTAssertTrue(source.contains("TabStrip("), "the tabbed region does not use TabStrip")
        XCTAssertFalse(source.contains("ScrollView"), "RegionContainer draws a strip of its own")
    }

    // MARK: - The selected tab's highlight stays inside the tab

    // `ImageRenderer` has no safe area, so this is pinned by the source: a
    // `.background(_: ShapeStyle)` ignores safe-area edges by default and would
    // paint the selected tab under a title bar.
    func testTheSelectedTabBackgroundDoesNotIgnoreTheSafeArea() throws {
        let source = try Self.source("TabStrip.swift")
        let range = try XCTUnwrap(source.range(of: "style.selectedTabBackground"))
        let before = source[..<range.lowerBound]
        let start = try XCTUnwrap(before.range(of: ".background(", options: .backwards))
        let call = source[start.lowerBound...].prefix(160)
        XCTAssertTrue(
            call.filter { !$0.isWhitespace }.contains("ignoresSafeAreaEdges:[]"),
            "the selected tab's background ignores the safe area"
        )
    }

    // MARK: - A tab takes a click anywhere inside it

    // Hit testing cannot be exercised headlessly, so this is pinned by the
    // source: a plain button is hit only where its label draws, and an
    // unselected tab's background is clear.
    func testTheWholeTabIsTheHitArea() throws {
        let source = try Self.source("TabStrip.swift")
        let range = try XCTUnwrap(source.range(of: "style.selectedTabBackground"))
        // The label closure ends at the first closing brace after its
        // background, so a content shape on the button itself does not count.
        let end = try XCTUnwrap(source[range.upperBound...].range(of: "}"))
        let label = source[range.upperBound..<end.lowerBound]
        XCTAssertTrue(
            label.filter { !$0.isWhitespace }.contains(".contentShape(Rectangle())"),
            "the tab's label has no content shape, so only its glyphs take a click"
        )
    }

    // MARK: -

    private static func source(_ name: String, file: StaticString = #filePath) throws -> String {
        let root = URL(fileURLWithPath: "\(file)")
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        let text = try String(contentsOf: root.appendingPathComponent("Sources/HudsonSwiftUI/\(name)"), encoding: .utf8)
        return text.split(separator: "\n", omittingEmptySubsequences: false)
            .map { line -> String in
                if let r = line.range(of: "//") { return String(line[..<r.lowerBound]) }
                return String(line)
            }
            .joined(separator: "\n")
    }
}

private extension CGImage {
    var size: CGSize { CGSize(width: width, height: height) }
}

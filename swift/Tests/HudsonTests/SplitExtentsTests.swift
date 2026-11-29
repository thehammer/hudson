import XCTest
@testable import Hudson

final class SplitExtentsTests: XCTestCase {

    private func assertEqual(_ a: [Double], _ b: [Double], file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertEqual(a.count, b.count, file: file, line: line)
        for (x, y) in zip(a, b) { XCTAssertEqual(x, y, accuracy: 1e-9, file: file, line: line) }
    }

    func testTwoSharesSummingToOneDivideTheSpan() {
        let out = SplitExtents.extents(span: 100, shares: [0.25, 0.75], dividerThickness: 0)
        assertEqual(out, [25, 75])
    }

    func testThreeSharesSummingToOneDivideTheSpan() {
        let out = SplitExtents.extents(span: 120, shares: [0.5, 0.25, 0.25], dividerThickness: 0)
        assertEqual(out, [60, 30, 30])
    }

    func testDividersAreSubtractedBeforeSharing() {
        // Two dividers of 1 take 2 from 102, leaving 100 to share.
        let out = SplitExtents.extents(span: 102, shares: [0.5, 0.3, 0.2], dividerThickness: 1)
        assertEqual(out, [50, 30, 20])
        XCTAssertEqual(out.reduce(0, +) + 2, 102, accuracy: 1e-9)
    }

    func testASingleRegionHasNoDivider() {
        assertEqual(SplitExtents.extents(span: 80, shares: [1], dividerThickness: 1), [80])
    }

    func testAMissingShareFallsBackToAnEqualDivision() {
        let out = SplitExtents.extents(span: 100, shares: [0.5], dividerThickness: 0, count: 2)
        assertEqual(out, [50, 50])
        let none = SplitExtents.extents(span: 90, shares: [], dividerThickness: 0, count: 3)
        assertEqual(none, [30, 30, 30])
    }

    func testZeroSpanGivesZeroExtents() {
        assertEqual(SplitExtents.extents(span: 0, shares: [0.5, 0.5], dividerThickness: 1), [0, 0])
    }

    func testASpanSmallerThanTheDividersGivesZeroNotNegative() {
        assertEqual(SplitExtents.extents(span: 1, shares: [0.5, 0.5, 0.0001], dividerThickness: 1), [0, 0, 0])
    }

    func testNoRegionsGivesNoExtents() {
        XCTAssertEqual(SplitExtents.extents(span: 100, shares: [], dividerThickness: 1), [])
    }
}

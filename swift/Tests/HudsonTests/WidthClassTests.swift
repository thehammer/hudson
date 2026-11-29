// Behavioural tests for `WidthClass.from(isRegular:)`: the one place the
// "nil-or-false-means-compact" rule is pinned down as a tested function
// rather than an inline `?? .compact` at a toolkit call site. Small on
// purpose: a narrow window on a large device is exactly the `nil`/`false`
// case, and it must not silently rot into an untested one-liner.
import XCTest
@testable import Hudson

final class WidthClassTests: XCTestCase {

    // MARK: - The nil/false-means-compact rule

    func testNoHorizontalSizeClassReportedAtAllMapsToCompact() {
        XCTAssertEqual(
            WidthClass.from(isRegular: nil), .compact,
            "a toolkit reporting no size class (nil) must present the compact layout, the same as a small device"
        )
    }

    func testACompactHorizontalSizeClassMapsToCompact() {
        XCTAssertEqual(WidthClass.from(isRegular: false), .compact)
    }

    // MARK: - The one case that yields the regular presentation

    func testARegularHorizontalSizeClassMapsToRegular() {
        XCTAssertEqual(WidthClass.from(isRegular: true), .regular)
    }
}

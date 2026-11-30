import SwiftUI
import XCTest
@testable import HudsonSwiftUI

final class ContainerStyleTests: XCTestCase {

    private let style = ContainerStyle.default

    func testDividerIsAOnePointSecondaryHairline() {
        XCTAssertEqual(style.dividerThickness, 1)
        XCTAssertEqual(style.dividerColor, Color.secondary.opacity(0.25))
    }

    func testLabelsAreThirteenPointsAndSemiboldWhenSelected() {
        XCTAssertEqual(style.labelFont, Font.system(size: 13, weight: .regular))
        XCTAssertEqual(style.selectedLabelFont, Font.system(size: 13, weight: .semibold))
    }

    func testCaptionIsElevenPoints() {
        XCTAssertEqual(style.captionFont, Font.system(size: 11))
    }

    func testIndicatorAndSelectedTabUseTheAccentColor() {
        XCTAssertEqual(style.indicatorColor, Color.accentColor)
        XCTAssertEqual(style.selectedTabBackground, Color.accentColor.opacity(0.15))
    }

    func testLabelAndCaptionColorsAreTheHierarchicalSystemStyles() {
        // `AnyShapeStyle` is not `Equatable` and cannot be resolved outside a
        // view, so find the hierarchical level it wraps by reflection.
        func level(_ style: AnyShapeStyle) -> String? {
            func find(_ value: Any) -> String? {
                if value is HierarchicalShapeStyle { return String(describing: value) }
                for child in Mirror(reflecting: value).children {
                    if let found = find(child.value) { return found }
                }
                return nil
            }
            return find(style)
        }
        XCTAssertEqual(level(style.labelColor), level(AnyShapeStyle(.secondary)))
        XCTAssertEqual(level(style.selectedLabelColor), level(AnyShapeStyle(.primary)))
        XCTAssertEqual(level(style.captionColor), level(AnyShapeStyle(.tertiary)))
        XCTAssertNotNil(level(style.labelColor))
        XCTAssertNotEqual(level(style.labelColor), level(style.selectedLabelColor))
        XCTAssertNotEqual(level(style.labelColor), level(style.captionColor))
    }

    func testTheEnvironmentDefaultsToTheDefaultStyleAndCanBeSet() {
        var values = EnvironmentValues()
        XCTAssertEqual(values.containerStyle.dividerThickness, 1)
        var custom = ContainerStyle.default
        custom.dividerThickness = 3
        values.containerStyle = custom
        XCTAssertEqual(values.containerStyle.dividerThickness, 3)
    }
}

final class ContainerStyleBackgroundTests: XCTestCase {

    func testNeitherBackgroundIsOnByDefault() {
        XCTAssertNil(ContainerStyle.default.chromeBackground)
        XCTAssertNil(ContainerStyle.default.contentBackground)
    }

    func testAnOpaqueContentBackgroundPassesTheAssertion() {
        var style = ContainerStyle.default
        style.contentBackground = Color(red: 0.1, green: 0.1, blue: 0.1)
        style.assertContentBackgroundIsOpaque(in: EnvironmentValues())
    }
}

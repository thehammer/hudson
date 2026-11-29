import SwiftUI

/// How the containers look. A host supplies one with `.containerStyle(_:)`;
/// without one, `.default` draws the platform's own system values, so the
/// containers have no look of their own.
public struct ContainerStyle {

    /// The hairline between two regions of a split.
    public var dividerColor: Color
    public var dividerThickness: Double

    /// A tab's label, and the selected tab's.
    public var labelFont: Font
    public var selectedLabelFont: Font
    public var labelColor: AnyShapeStyle
    public var selectedLabelColor: AnyShapeStyle

    /// The one-line caption beneath a strip.
    public var captionFont: Font
    public var captionColor: AnyShapeStyle

    /// Behind the selected tab.
    public var selectedTabBackground: Color

    /// The unread dot beside a tab's label.
    public var indicatorColor: Color

    public init(
        dividerColor: Color = Color.secondary.opacity(0.25),
        dividerThickness: Double = 1,
        labelFont: Font = .system(size: 13),
        selectedLabelFont: Font = .system(size: 13, weight: .semibold),
        labelColor: AnyShapeStyle = AnyShapeStyle(.secondary),
        selectedLabelColor: AnyShapeStyle = AnyShapeStyle(.primary),
        captionFont: Font = .system(size: 11),
        captionColor: AnyShapeStyle = AnyShapeStyle(.tertiary),
        selectedTabBackground: Color = Color.accentColor.opacity(0.15),
        indicatorColor: Color = Color.accentColor
    ) {
        self.dividerColor = dividerColor
        self.dividerThickness = dividerThickness
        self.labelFont = labelFont
        self.selectedLabelFont = selectedLabelFont
        self.labelColor = labelColor
        self.selectedLabelColor = selectedLabelColor
        self.captionFont = captionFont
        self.captionColor = captionColor
        self.selectedTabBackground = selectedTabBackground
        self.indicatorColor = indicatorColor
    }

    /// The platform's system values.
    public static let `default` = ContainerStyle()
}

private struct ContainerStyleKey: EnvironmentKey {
    static let defaultValue = ContainerStyle.default
}

extension EnvironmentValues {
    /// The style the containers beneath this view draw with.
    public var containerStyle: ContainerStyle {
        get { self[ContainerStyleKey.self] }
        set { self[ContainerStyleKey.self] = newValue }
    }
}

extension View {
    /// Sets the style the containers beneath this view draw with.
    public func containerStyle(_ style: ContainerStyle) -> some View {
        environment(\.containerStyle, style)
    }
}

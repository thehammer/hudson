import SwiftUI

/// How the containers look. A host supplies one with `.containerStyle(_:)`;
/// without one, `.default` draws the platform's own system values, so the
/// containers have no look of their own.
public struct ContainerStyle: Sendable {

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

    /// Behind a tab strip. Chrome may be translucent, so any style is
    /// accepted: a material, a translucent colour, a gradient. `nil` is the
    /// platform's bar material, which is what the strip draws today.
    public var chromeBackground: AnyShapeStyle?

    /// Behind each pane. Content stays opaque, because text and diffs need a
    /// background whose contrast can be measured: a colour that is not fully
    /// opaque trips an assertion in DEBUG builds and is drawn as given in
    /// release builds. `nil` draws nothing behind a pane.
    public var contentBackground: Color?

    public init(
        dividerColor: Color = Color.secondary.opacity(0.25),
        dividerThickness: Double = 1,
        labelFont: Font = .system(size: 13, weight: .regular),
        selectedLabelFont: Font = .system(size: 13, weight: .semibold),
        labelColor: AnyShapeStyle = AnyShapeStyle(.secondary),
        selectedLabelColor: AnyShapeStyle = AnyShapeStyle(.primary),
        captionFont: Font = .system(size: 11),
        captionColor: AnyShapeStyle = AnyShapeStyle(.tertiary),
        selectedTabBackground: Color = Color.accentColor.opacity(0.15),
        indicatorColor: Color = Color.accentColor,
        chromeBackground: AnyShapeStyle? = nil,
        contentBackground: Color? = nil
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
        self.chromeBackground = chromeBackground
        self.contentBackground = contentBackground
    }

    /// The platform's system values.
    public static let `default` = ContainerStyle()
}

extension ContainerStyle {

    /// The opacity rule: content is opaque. Traps in DEBUG when
    /// `contentBackground` is set to something translucent.
    func assertContentBackgroundIsOpaque(in environment: EnvironmentValues) {
        #if DEBUG
        guard let contentBackground else { return }
        let opacity = contentBackground.resolve(in: environment).opacity
        assert(opacity >= 1, "ContainerStyle.contentBackground must be opaque; got opacity \(opacity)")
        #endif
    }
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

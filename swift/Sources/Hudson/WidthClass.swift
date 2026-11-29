/// The one branch in a renderer's presentation: compact renders one surface
/// at a time in a single flattened strip; regular renders the real,
/// simultaneously visible regions. There is no third value and no second
/// branch: compact and regular differ in how regions are arranged, and in
/// nothing else.
///
/// Nothing may branch on the device (a model, an idiom, a screen, an
/// orientation, a size threshold in points). The presentation is selected by
/// the current horizontal width class and nothing else, so a narrow window on
/// a large device presents the compact layout and a small device never
/// presents the regular one.
///
/// A plain value type, deliberately not modelled on any UI toolkit's size
/// class: those types do not exist on every platform this package builds for.
public enum WidthClass: Equatable, Sendable {
    /// One surface at a time, one strip.
    case compact
    /// Real regions, simultaneously visible.
    case regular

    /// Map a toolkit's horizontal size class, read at exactly one place in
    /// the view tree and passed down as a value thereafter:
    ///
    ///     WidthClass.from(isRegular: horizontalSizeClass.map { $0 == .regular })
    ///
    /// `nil`, the toolkit reporting no size class at all, means `.compact`,
    /// the same as an explicit compact class. Showing the wide layout on a
    /// surface that never claimed to be wide is the worse of the two
    /// failures: the compact presentation is correct everywhere, just smaller
    /// than it needs to be.
    ///
    /// A function rather than an inline `?? .compact` at the call site so
    /// that the rule is tested instead of being an untested one-liner inside
    /// a view.
    public static func from(isRegular: Bool?) -> WidthClass {
        isRegular == true ? .regular : .compact
    }
}

import SwiftUI

private struct IsFrontmostPaneKey: EnvironmentKey {
    static let defaultValue = true
}

extension EnvironmentValues {
    /// Whether the pane reading this is frontmost: `true` for a bare pane and
    /// for the frontmost tab of a tabbed region, `false` inside every hidden
    /// tab, however deep. It is the AND down the tree: a split or tabbed
    /// region nested in a hidden tab reads `false`, even for its own frontmost
    /// tab. Defaults to `true` outside a `RegionContainer`.
    ///
    /// Hidden tabs stay resident, so a pane backed by a platform view keeps
    /// first responder unless it resigns it: do that when this becomes
    /// `false`. After a user selection, claim the keyboard when it becomes
    /// `true`, if the host wants that. Hudson does neither.
    public var isFrontmostPane: Bool {
        get { self[IsFrontmostPaneKey.self] }
        set { self[IsFrontmostPaneKey.self] = newValue }
    }
}

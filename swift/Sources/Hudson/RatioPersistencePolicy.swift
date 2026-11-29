import Foundation

/// Decides whether a set of split ratios reflects a deliberate user choice
/// worth persisting, as opposed to a value produced by a renderer's own
/// programmatic layout or a transient, degenerate resize.
///
/// Persisting every resize notification unconditionally writes values that
/// were never a choice: the transient layout pass while a newly created
/// region is still being inserted (its new child has no real width yet), a
/// renderer's own code setting divider positions, and plain window resize or
/// display-reconfiguration churn. Once written, a corrupt value such as
/// `[0.977, 0.022]` is authoritative forever. This type makes the write guard
/// a single pure, testable decision.
public enum RatioPersistencePolicy {

    /// The default smallest share a pane may hold and still be considered a
    /// deliberate choice. Below this a pane has no grabbable divider edge and
    /// effectively no visible content, so it cannot be undone by dragging.
    /// A "reset layout" action typically clears the *whole* saved set rather
    /// than repairing one bad value, so persisting a share this small would
    /// strand the user in a layout they can't escape: refuse to write it.
    public static let minimumShare = 0.05

    /// Whether `ratios` has a shape that could ever represent a deliberate,
    /// usable split: more than one share (a single child has no divider to
    /// drag, so there is no "choice" at all), and every share at least
    /// `minimumShare`.
    ///
    /// This is the one check shared by two questions asked at different
    /// times: `shouldPersist` asks it of a *fresh* resize, to decide whether
    /// to write it; a renderer asks it of a value already *read back* from
    /// storage, to decide whether to trust it before the split has a real
    /// size to check a `total` against. Neither caller's other concerns
    /// (`isProgrammatic`, `total`) bear on shape, so this takes neither.
    public static func isWellFormed(ratios: [Double], minimumShare: Double = minimumShare) -> Bool {
        ratios.count > 1 && ratios.allSatisfy { $0 >= minimumShare }
    }

    /// Whether `ratios` should be written to storage as the user's chosen
    /// split.
    ///
    /// Refuses when:
    /// - `isUserDrag` is false: this resize did not happen while the user's
    ///   pointer was down on a divider. A window resize, fullscreen
    ///   transition or display reconfiguration fires the same resize
    ///   notification a divider drag does, and none of them is a user
    ///   choice; `isUserDrag` is the one signal that tells them apart.
    /// - `isProgrammatic` is true: this resize was caused by the renderer's
    ///   own code applying ratios. Kept as an explicit, independent guard
    ///   even though a programmatic apply and a user drag should never
    ///   overlap in practice.
    /// - `total` is not a plausible container size (`<= 0`): no real
    ///   geometry to have chosen a ratio from.
    /// - `ratios` isn't `isWellFormed`.
    public static func shouldPersist(
        ratios: [Double],
        total: Double,
        isProgrammatic: Bool,
        isUserDrag: Bool,
        minimumShare: Double = minimumShare
    ) -> Bool {
        guard isUserDrag else { return false }
        guard !isProgrammatic else { return false }
        guard total > 0 else { return false }
        return isWellFormed(ratios: ratios, minimumShare: minimumShare)
    }
}

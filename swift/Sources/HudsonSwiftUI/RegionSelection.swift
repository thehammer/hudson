/// A host's per-region state, handed to the containers as closures. The
/// containers hold none of it: it survives a rebuild of the view hierarchy
/// because the host keeps it, not the views.
///
/// `frontmost`, `isUnread` and `caption` run while a container's `body` is
/// evaluated, on the main actor. A container re-renders when the state they
/// read changes only if SwiftUI can see that read: keep the state in an
/// observable model (the Observation framework tracks reads made inside these
/// closures), or rebuild the `RegionContainer` from a parent view that itself
/// depends on the state. State read from somewhere SwiftUI does not observe
/// will not refresh the containers.
///
/// Who gives the keyboard to a pane. Hudson tells each pane whether it is
/// frontmost (`EnvironmentValues.isFrontmostPane`) and disables a hidden tab's
/// SwiftUI content, so a hidden SwiftUI control cannot keep focus. Hudson never
/// moves focus itself, and it cannot reach a platform view (AppKit or UIKit)
/// a pane is built on. The host hears `select(regionPath, paneId)`; when the
/// pane it then shows sees `isFrontmostPane` become `true` following a
/// selection, the host's pane takes the keyboard if the host wants that. A
/// pane backed by a platform view resigns first responder when the value
/// becomes `false`.
public struct RegionSelection {

    /// The frontmost pane of the region at `regionPath`, given the pane ids
    /// its strip offers.
    public var frontmost: (_ regionPath: String, _ availablePaneIds: [String]) -> String

    /// Whether `paneId` has changed since it was last frontmost in the region.
    public var isUnread: (_ regionPath: String, _ paneId: String) -> Bool

    /// The one-line caption under a region's strip, by frontmost pane id.
    public var caption: (_ paneId: String) -> String?

    /// The reader chose `paneId` in the region at `regionPath`.
    public var select: (_ regionPath: String, _ paneId: String) -> Void

    public init(
        frontmost: @escaping (_ regionPath: String, _ availablePaneIds: [String]) -> String,
        isUnread: @escaping (_ regionPath: String, _ paneId: String) -> Bool,
        caption: @escaping (_ paneId: String) -> String?,
        select: @escaping (_ regionPath: String, _ paneId: String) -> Void
    ) {
        self.frontmost = frontmost
        self.isUnread = isUnread
        self.caption = caption
        self.select = select
    }
}

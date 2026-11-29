/// A host's per-region state, handed to the containers as closures. The
/// containers hold none of it: it survives a rebuild of the view hierarchy
/// because the host keeps it, not the views.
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

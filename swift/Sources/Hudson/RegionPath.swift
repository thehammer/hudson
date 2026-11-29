/// The root-relative dotted path convention for addressing a node inside a
/// `Tree`: `"root"`, `"root.0"`, `"root.tab0"`, and so on. Every renderer
/// describes the same tree the same way, so a bug report naming a path (for
/// example `"root.tab1"`) means one thing on every platform.
///
/// A split child is addressed by its index (`"root.0"`); a tabs child is
/// addressed by its index prefixed `tab` (`"root.tab0"`). The two node kinds
/// share no numbering space, so a tabs node and a split node at the same tree
/// position never collide on path text.
public enum RegionPath {
    /// The tree's own root.
    public static let root = "root"

    /// The path of `parent`'s `index`-th child, when `parent` is a `split` node.
    public static func splitChild(_ parent: String, _ index: Int) -> String {
        "\(parent).\(index)"
    }

    /// The path of `parent`'s `index`-th child, when `parent` is a `tabs` node.
    public static func tabChild(_ parent: String, _ index: Int) -> String {
        "\(parent).tab\(index)"
    }
}

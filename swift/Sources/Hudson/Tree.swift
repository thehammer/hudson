import Foundation

/// The axis of a split. `horizontal` puts children side by side, `vertical`
/// stacks them.
public enum Direction: String, Decodable, Equatable, Sendable {
    case horizontal
    case vertical
}

/// A surface's pane tree, as the host stores it.
///
/// A renderer only reads trees, so decoding is lenient about a node kind it
/// does not know (see `init(from:)`) and strict about a malformed known node.
public indirect enum Tree: Equatable, Sendable {
    case leaf(paneId: String)

    /// `ratios` are held as `Double` for a renderer's arithmetic, but the
    /// fixtures hold 32-bit values. Decoding `0.6` gives the `Double` nearest
    /// 0.6, not the `Float` 0.6 widened, so compare with fixtures only after
    /// narrowing both sides to `Float`; never as `Double`s and never as text.
    ///
    /// The decoder does not check that `ratios` has one entry per child.
    case split(direction: Direction, children: [Tree], ratios: [Double])

    /// The decoder does not check that `labels` has one entry per child or
    /// that `active` is in range: a caller indexing by `active` must check.
    case tabs(children: [Tree], labels: [String], active: Int, region: String?)

    /// Leaf pane ids, left to right and depth first.
    public var paneIds: [String] {
        switch self {
        case .leaf(let paneId):
            return [paneId]
        case .split(_, let children, _), .tabs(let children, _, _, _):
            return children.flatMap { $0.paneIds }
        }
    }
}

extension Tree: Decodable {
    private enum Key: String, CodingKey {
        case kind
        case paneId = "pane_id"
        case direction
        case children
        case ratios
        case labels
        case active
        case region
    }

    /// The pane id of the leaf an unknown node becomes when it has no usable
    /// first child. It is not an anchor of any host, but it is not unique: two
    /// such nodes in one tree, or a real pane with this id, give duplicate ids.
    private static let placeholderPaneId = "unknown"

    /// The first child of a node, decoded the same lenient way, or `nil` if
    /// there is none. Only the first element is decoded, so a malformed sibling
    /// cannot lose it. A first child that is itself a malformed known node, or
    /// `children` that is not an array, also gives `nil`: an unknown node never
    /// throws, and one bad node inside it must not make the surface undecodable.
    private static func firstChild(of container: KeyedDecodingContainer<Key>) -> Tree? {
        guard var children = try? container.nestedUnkeyedContainer(forKey: .children),
              !children.isAtEnd
        else { return nil }
        return try? children.decode(Tree.self)
    }

    /// Decodes a stored tree. A node of a kind this version does not know
    /// never throws and never adds an anchor: it becomes its first child
    /// (decoded the same way) if it has one that decodes, else a placeholder
    /// leaf with pane id `"unknown"`. A node with no `kind` throws, as does a
    /// malformed node of a known kind.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: Key.self)
        switch try c.decode(String.self, forKey: .kind) {
        case "leaf":
            self = .leaf(paneId: try c.decode(String.self, forKey: .paneId))
        case "split":
            self = .split(
                direction: try c.decode(Direction.self, forKey: .direction),
                children: try c.decode([Tree].self, forKey: .children),
                ratios: try c.decode([Double].self, forKey: .ratios)
            )
        case "tabs":
            self = .tabs(
                children: try c.decode([Tree].self, forKey: .children),
                labels: try c.decode([String].self, forKey: .labels),
                active: try c.decode(Int.self, forKey: .active),
                region: try c.decodeIfPresent(String.self, forKey: .region)
            )
        default:
            self = Tree.firstChild(of: c) ?? .leaf(paneId: Tree.placeholderPaneId)
        }
    }
}

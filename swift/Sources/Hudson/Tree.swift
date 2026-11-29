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
    case split(direction: Direction, children: [Tree], ratios: [Double])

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

    /// Decodes a stored tree. A node of a kind this version does not know
    /// never throws and never adds an anchor: it becomes its first child
    /// (decoded the same way) if it has children, else a placeholder leaf
    /// with pane id `"unknown"`.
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
            if let first = (try? c.decode([Tree].self, forKey: .children))?.first {
                self = first
            } else {
                self = .leaf(paneId: "unknown")
            }
        }
    }
}

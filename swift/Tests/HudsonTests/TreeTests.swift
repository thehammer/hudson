import Foundation
import XCTest
@testable import Hudson

private let fixturesDir = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()  // HudsonTests
    .deletingLastPathComponent()  // Tests
    .deletingLastPathComponent()  // swift
    .deletingLastPathComponent()  // repository root
    .appendingPathComponent("fixtures")

private func fixture(_ name: String) throws -> Any {
    let data = try Data(contentsOf: fixturesDir.appendingPathComponent(name))
    return try JSONSerialization.jsonObject(with: data)
}

private func decode(_ json: Any) throws -> Tree {
    try JSONDecoder().decode(Tree.self, from: JSONSerialization.data(withJSONObject: json))
}

private func decode(_ text: String) throws -> Tree {
    try JSONDecoder().decode(Tree.self, from: Data(text.utf8))
}

/// A stored tree as a plain JSON-compatible value, ratios narrowed to `Float`.
private func plain(_ tree: Tree) -> [String: Any] {
    switch tree {
    case .leaf(let id):
        return ["kind": "leaf", "pane_id": id]
    case .split(let direction, let children, let ratios):
        return [
            "kind": "split", "direction": direction.rawValue,
            "children": children.map(plain), "ratios": ratios.map { Float($0) },
        ]
    case .tabs(let children, let labels, let active, let region):
        var node: [String: Any] = [
            "kind": "tabs", "children": children.map(plain), "labels": labels, "active": active,
        ]
        if let region { node["region"] = region }
        return node
    }
}

/// The fixture's tree with ratios narrowed to `Float`, and a `null` region dropped.
private func narrowed(_ json: Any) -> Any {
    guard var node = json as? [String: Any] else { return json }
    if let ratios = node["ratios"] as? [Double] { node["ratios"] = ratios.map { Float($0) } }
    if let children = node["children"] as? [Any] { node["children"] = children.map(narrowed) }
    if node["region"] is NSNull { node["region"] = nil }
    return node
}

private func isStoredTree(_ json: Any) -> Bool {
    guard let node = json as? [String: Any], let kind = node["kind"] as? String else { return false }
    return ["leaf", "split", "tabs"].contains(kind)
}

final class TreeTests: XCTestCase {
    func testEveryTreeFixtureDecodesToItsStructureAndPaneIds() throws {
        let entries = try XCTUnwrap(fixture("trees.json") as? [[String: Any]])
        XCTAssertFalse(entries.isEmpty)
        for entry in entries {
            let name = entry["name"] as? String ?? "?"
            let json = try XCTUnwrap(entry["tree"], name)
            let tree = try decode(json)
            XCTAssertEqual(tree.paneIds, entry["pane_ids"] as? [String], name)
            XCTAssertTrue(NSDictionary(dictionary: plain(tree)).isEqual(to: narrowed(json) as! [String: Any]), name)
        }
    }

    func testEveryStoredTreeInTheOtherFixturesDecodes() throws {
        var layouts: [Any] = []
        for entry in try XCTUnwrap(fixture("layouts.json") as? [[String: Any]]) {
            layouts.append(entry["tree"] as Any)
        }
        var changes: [Any] = []
        for entry in try XCTUnwrap(fixture("changes.json") as? [[String: Any]]) {
            changes.append(entry["start"] as Any)
            for step in entry["steps"] as? [[String: Any]] ?? [] {
                changes.append((step["expect"] as? [String: Any])?["tree"] as Any)
            }
        }
        var placements: [Any] = []
        let placementFile = try XCTUnwrap(fixture("placements.json") as? [String: Any])
        for entry in placementFile["cases"] as? [[String: Any]] ?? [] {
            placements.append(entry["apply_to"] as Any)
            placements.append((entry["expect"] as? [String: Any])?["tree"] as Any)
        }
        // A renamed key would make the lookups above find nothing and this test
        // pass vacuously, so each file must contribute at least this many (the
        // fixtures held 5, 20 and 16 when these floors were set).
        for (name, trees, floor) in [("layouts.json", layouts, 5), ("changes.json", changes, 15), ("placements.json", placements, 10)] {
            let stored = trees.filter(isStoredTree)
            XCTAssertGreaterThanOrEqual(stored.count, floor, "\(name) contributed too few stored trees")
            for json in stored {
                let tree = try decode(json)
                XCTAssertTrue(NSDictionary(dictionary: plain(tree)).isEqual(to: narrowed(json) as! [String: Any]), name)
            }
        }
    }

    func testTabsNodeKeepsItsRegion() throws {
        let tree = try decode(#"{"kind":"tabs","children":[{"kind":"leaf","pane_id":"a"}],"labels":["A"],"active":0,"region":"detail"}"#)
        guard case .tabs(_, _, _, let region) = tree else { return XCTFail("not tabs") }
        XCTAssertEqual(region, "detail")
    }

    func testTabsNodeWithoutRegionOrWithNullRegionHasNone() throws {
        let missing = try decode(#"{"kind":"tabs","children":[{"kind":"leaf","pane_id":"a"}],"labels":["A"],"active":0}"#)
        let null = try decode(#"{"kind":"tabs","children":[{"kind":"leaf","pane_id":"a"}],"labels":["A"],"active":0,"region":null}"#)
        for tree in [missing, null] {
            guard case .tabs(_, _, _, let region) = tree else { return XCTFail("not tabs") }
            XCTAssertNil(region)
        }
    }

    func testUnknownKindWithChildrenBecomesItsFirstChild() throws {
        let tree = try decode(#"{"kind":"grid","children":[{"kind":"leaf","pane_id":"a"},{"kind":"leaf","pane_id":"b"}]}"#)
        XCTAssertEqual(tree, .leaf(paneId: "a"))
    }

    func testUnknownKindDecodesItsFirstChildLeniently() throws {
        let tree = try decode(#"{"kind":"grid","children":[{"kind":"carousel","children":[{"kind":"leaf","pane_id":"deep"}]}]}"#)
        XCTAssertEqual(tree, .leaf(paneId: "deep"))
    }

    func testAMalformedSiblingDoesNotLoseAnUnknownNodesFirstChild() throws {
        let tree = try decode(#"{"kind":"grid","children":[{"kind":"leaf","pane_id":"a"},{"kind":"leaf"}]}"#)
        XCTAssertEqual(tree, .leaf(paneId: "a"))
    }

    func testAnUnknownNodeWhoseFirstChildIsMalformedBecomesAPlaceholderLeaf() throws {
        // It never throws: one bad node inside an unknown wrapper must not make the surface undecodable.
        XCTAssertEqual(try decode(#"{"kind":"grid","children":[{"kind":"leaf"},{"kind":"leaf","pane_id":"b"}]}"#), .leaf(paneId: "unknown"))
    }

    func testAnUnknownNodeWhoseChildrenAreNotAnArrayBecomesAPlaceholderLeaf() throws {
        XCTAssertEqual(try decode(#"{"kind":"grid","children":"nope"}"#), .leaf(paneId: "unknown"))
        XCTAssertEqual(try decode(#"{"kind":"grid","children":null}"#), .leaf(paneId: "unknown"))
    }

    func testUnknownKindWithoutChildrenBecomesAPlaceholderLeaf() throws {
        XCTAssertEqual(try decode(#"{"kind":"widget"}"#), .leaf(paneId: "unknown"))
        XCTAssertEqual(try decode(#"{"kind":"widget","children":[]}"#), .leaf(paneId: "unknown"))
    }

    func testUnknownNodeInsideASplitAddsNoSecondAnchor() throws {
        let tree = try decode(#"""
        {"kind":"split","direction":"horizontal","ratios":[0.5,0.5],"children":[
          {"kind":"leaf","pane_id":"main"},
          {"kind":"grid","children":[{"kind":"leaf","pane_id":"side"},{"kind":"leaf","pane_id":"extra"}]}]}
        """#)
        XCTAssertEqual(tree.paneIds, ["main", "side"])
    }

    func testMalformedKnownNodesThrow() {
        XCTAssertThrowsError(try decode(#"{"kind":"split","direction":"horizontal","children":[]}"#))
        XCTAssertThrowsError(try decode(#"{"kind":"leaf"}"#))
        XCTAssertThrowsError(try decode(#"{"kind":"tabs","children":[],"active":0}"#))
        XCTAssertThrowsError(try decode(#"{"kind":"split","direction":"diagonal","children":[],"ratios":[]}"#))
    }

    func testANodeWithNoUsableKindThrows() {
        XCTAssertThrowsError(try decode(#"{}"#))
        XCTAssertThrowsError(try decode(#"{"pane_id":"a"}"#))
        XCTAssertThrowsError(try decode(#"{"kind":3}"#))
    }

    func testRatiosThatAreNotExactInBinaryRoundTripThroughFloat() throws {
        let entries = try XCTUnwrap(fixture("trees.json") as? [[String: Any]])
        let entry = try XCTUnwrap(entries.first { ($0["name"] as? String) == "ratios that are not exact in binary" })
        let tree = try decode(try XCTUnwrap(entry["tree"]))
        guard case .split(_, _, let ratios) = tree else { return XCTFail("not a split") }
        XCTAssertEqual(ratios.map { Float($0) }, [0.6666667, 0.33333334])

        let sixTenths = try decode(#"{"kind":"split","direction":"horizontal","ratios":[0.6,0.4],"children":[{"kind":"leaf","pane_id":"a"},{"kind":"leaf","pane_id":"b"}]}"#)
        guard case .split(_, _, let widened) = sixTenths else { return XCTFail("not a split") }
        XCTAssertEqual(widened.map { Float($0) }, [0.6, 0.4])
    }
}

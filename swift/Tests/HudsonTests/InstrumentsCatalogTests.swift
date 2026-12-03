// Structural checks of `catalogs/instruments/v1/catalog.json`.
//
// The catalog is data that every renderer implements, so its contract is pinned
// here: the identity, the one component and its properties, and no functions.
import Foundation
import XCTest

final class InstrumentsCatalogTests: XCTestCase {

    private let identity = "https://github.com/thehammer/hudson/catalogs/instruments/v1/catalog.json"

    private func catalog() throws -> [String: Any] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("catalogs/instruments/v1/catalog.json")
        let data = try Data(contentsOf: url)
        let json = try JSONSerialization.jsonObject(with: data)
        return try XCTUnwrap(json as? [String: Any])
    }

    private func keyValueRow() throws -> [String: Any] {
        let components = try XCTUnwrap(try catalog()["components"] as? [String: Any])
        return try XCTUnwrap(components["KeyValueRow"] as? [String: Any])
    }

    func testTheCatalogFileParsesAsJSON() throws {
        _ = try catalog()
    }

    func testTheCatalogIdAndSchemaIdAreTheInstrumentsIdentity() throws {
        let c = try catalog()
        XCTAssertEqual(c["catalogId"] as? String, identity)
        XCTAssertEqual(c["$id"] as? String, identity)
    }

    func testTheProtocolVersionIsOnePointZero() throws {
        XCTAssertEqual(try catalog()["protocolVersion"] as? String, "1.0")
    }

    func testTheCatalogHasExactlyOneComponentKeyValueRow() throws {
        let components = try XCTUnwrap(try catalog()["components"] as? [String: Any])
        XCTAssertEqual(Set(components.keys), ["KeyValueRow"])
    }

    func testKeyValueRowRequiresComponentKeyAndValue() throws {
        let required = try XCTUnwrap(try keyValueRow()["required"] as? [String])
        XCTAssertEqual(Set(required), ["component", "key", "value"])
        XCTAssertEqual(required.count, 3)
    }

    func testKeyValueRowHasExactlyComponentKeyAndValueProperties() throws {
        let properties = try XCTUnwrap(try keyValueRow()["properties"] as? [String: Any])
        XCTAssertEqual(Set(properties.keys), ["component", "key", "value"])
    }

    func testKeyValueRowKeyAndValueAreDynamicStrings() throws {
        let properties = try XCTUnwrap(try keyValueRow()["properties"] as? [String: Any])
        for name in ["key", "value"] {
            let property = try XCTUnwrap(properties[name] as? [String: Any])
            let ref = try XCTUnwrap(property["$ref"] as? String)
            XCTAssertEqual(ref, "https://a2ui.org/specification/v1_0/common_types.json#/$defs/DynamicString", name)
        }
    }

    func testTheCatalogDefinesNoFunctions() throws {
        let functions = try XCTUnwrap(try catalog()["functions"] as? [String: Any])
        XCTAssertTrue(functions.isEmpty)
    }
}

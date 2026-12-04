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

    func testEveryAnyComponentRefNamesAComponentAndEveryComponentIsReferenced() throws {
        let c = try catalog()
        let components = try XCTUnwrap(c["components"] as? [String: Any])
        let defs = try XCTUnwrap(c["$defs"] as? [String: Any])
        let anyComponent = try XCTUnwrap(defs["anyComponent"] as? [String: Any])
        let oneOf = try XCTUnwrap(anyComponent["oneOf"] as? [[String: Any]])
        let prefix = "#/components/"
        var referenced = Set<String>()
        for entry in oneOf {
            let ref = try XCTUnwrap(entry["$ref"] as? String)
            XCTAssertTrue(ref.hasPrefix(prefix), ref)
            let name = String(ref.dropFirst(prefix.count))
            XCTAssertNotNil(components[name], "\(ref) names no component")
            referenced.insert(name)
        }
        XCTAssertEqual(referenced, Set(components.keys))
        XCTAssertEqual(oneOf.count, components.count)
    }

    func testKeyValueRowSaysItsValuesArePlainTextWithNoMarkdownLinksOrImages() throws {
        let description = try XCTUnwrap(try keyValueRow()["description"] as? String)
        XCTAssertTrue(description.contains("plain text"))
        XCTAssertTrue(description.contains("no markdown, no links, no images"))
    }

    func testTheCatalogDefinesNoFunctions() throws {
        let functions = try XCTUnwrap(try catalog()["functions"] as? [String: Any])
        XCTAssertTrue(functions.isEmpty)
    }
}

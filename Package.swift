// swift-tools-version: 5.9
import PackageDescription

var products: [Product] = [
    .library(name: "Hudson", targets: ["Hudson"]),
]

var targets: [Target] = [
    .target(name: "Hudson", path: "swift/Sources/Hudson"),
    .testTarget(
        name: "HudsonTests",
        dependencies: ["Hudson"],
        path: "swift/Tests/HudsonTests"
    ),
]

// The SwiftUI renderer exists only where SwiftUI does. A Linux build never
// sees it: the manifest is evaluated on the build host, so the target and
// its tests are simply absent there.
#if os(macOS)
products.append(.library(name: "HudsonSwiftUI", targets: ["HudsonSwiftUI"]))
targets.append(
    .target(
        name: "HudsonSwiftUI",
        dependencies: ["Hudson"],
        path: "swift/Sources/HudsonSwiftUI"
    )
)
targets.append(
    .testTarget(
        name: "HudsonSwiftUITests",
        dependencies: ["HudsonSwiftUI", "Hudson"],
        path: "swift/Tests/HudsonSwiftUITests"
    )
)
#endif

let package = Package(
    name: "Hudson",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: products,
    targets: targets
)

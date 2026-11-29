// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Hudson",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [
        .library(name: "Hudson", targets: ["Hudson"]),
    ],
    targets: [
        .target(name: "Hudson", path: "swift/Sources/Hudson"),
        .testTarget(
            name: "HudsonTests",
            dependencies: ["Hudson"],
            path: "swift/Tests/HudsonTests"
        ),
    ]
)

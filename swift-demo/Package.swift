// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "SwiftDemo",
    platforms: [.macOS(.v26)],
    targets: [
        .executableTarget(name: "SwiftDemo", swiftSettings: [.defaultIsolation(MainActor.self)]),
        .testTarget(
            name: "SwiftDemoTests", dependencies: ["SwiftDemo"],
            swiftSettings: [.defaultIsolation(MainActor.self)]),
    ]
)

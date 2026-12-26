import AppKit
import Metal

/// Facts for a bug report. It leaves out names, serial numbers, paths and language settings.
enum DebugInfo {
    static var text: String {
        let info = Bundle.main.infoDictionary ?? [:]
        let system = ProcessInfo.processInfo.operatingSystemVersion
        let environment = ProcessInfo.processInfo.environment
        let workspace = NSWorkspace.shared
        let isDark = NSApplication.shared.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        return format(
            title: "Swift Demo \(AboutInfo.appVersion) (\(info["CFBundleVersion"] as? String ?? "no build number"))",
            blocks: [
                ("Built for", [("Minimum macOS", info["LSMinimumSystemVersion"] as? String ?? "unknown"), ("Configuration", configuration)]),
                ("Running on", [
                    ("macOS", "\(system.majorVersion).\(system.minorVersion).\(system.patchVersion)"),
                    ("AppKit", "\(NSAppKitVersion.current.rawValue)"),
                ]),
                ("Hardware", [
                    ("Architecture", architecture),
                    ("Graphics", MTLCreateSystemDefaultDevice()?.name ?? "none"),
                    ("Display scale", "\(NSScreen.main?.backingScaleFactor ?? 1)"),
                ]),
                ("Appearance", [
                    ("Look", isDark ? "dark" : "light"),
                    ("Increase contrast", yesNo(workspace.accessibilityDisplayShouldIncreaseContrast)),
                    ("Reduce transparency", yesNo(workspace.accessibilityDisplayShouldReduceTransparency)),
                    ("Reduce motion", yesNo(workspace.accessibilityDisplayShouldReduceMotion)),
                ]),
                ("Environment", [
                    ("Sandbox", yesNo(environment["APP_SANDBOX_CONTAINER_ID"] != nil)),
                    ("Started by Xcode", yesNo(environment["__XCODE_BUILT_PRODUCTS_DIR_PATHS"] != nil)),
                ]),
            ])
    }

    static func format(title: String, blocks: [(heading: String, facts: [(key: String, value: String)])]) -> String {
        let blocks = blocks.map { block in
            ([block.heading + ":"] + block.facts.map { "- \($0.key): \($0.value)" }).joined(separator: "\n")
        }
        return ([title] + blocks).joined(separator: "\n\n") + "\n"
    }

    private static func yesNo(_ value: Bool) -> String { value ? "yes" : "no" }

    private static var architecture: String {
        #if arch(arm64)
            "arm64"
        #else
            "x86_64"
        #endif
    }

    private static var configuration: String {
        #if DEBUG
            "debug"
        #else
            "release"
        #endif
    }
}

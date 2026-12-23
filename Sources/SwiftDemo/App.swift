import AppKit
import SwiftUI

@main
struct SwiftDemoApp: App {
    @AppStorage("appearance") private var appearance = Appearance.system

    var body: some Scene {
        Window("Swift Demo", id: "main") {
            MainWindow()
                .onChange(of: appearance, initial: true) { NSApp.appearance = appearance.nsAppearance }
        }
        .defaultSize(width: 1000, height: 720)
        .commands {
            DemoCommands(appearance: $appearance)
            TabCommands()
        }

        WindowGroup("Demo", for: DemoWindow.self) { $demo in
            if let demo {
                demo.content.frame(
                    minWidth: 360, idealWidth: demo.size.width, maxWidth: .infinity,
                    minHeight: 300, idealHeight: demo.size.height, maxHeight: .infinity)
            }
        }
        .defaultWindowPlacement { content, _ in WindowPlacement(size: content.sizeThatFits(.unspecified)) }
        .restorationBehavior(.disabled)
        .commandsRemoved()

        Window("About Swift Demo", id: "about") { AboutWindow() }
            .windowResizability(.contentSize)
            .restorationBehavior(.disabled)
            .commandsRemoved()

        Window("Keyboard Shortcuts", id: "shortcuts") { ShortcutsWindow() }
            .defaultSize(width: 540, height: 620)
            .restorationBehavior(.disabled)
            .commandsRemoved()

        Settings { SettingsView() }
    }
}

enum Appearance: String, CaseIterable, Identifiable {
    case system, light, dark

    var id: Self { self }
    var title: String { rawValue.capitalized }

    var nsAppearance: NSAppearance? {
        switch self {
        case .system: nil
        case .light: NSAppearance(named: .aqua)
        case .dark: NSAppearance(named: .darkAqua)
        }
    }
}

extension FocusedValues {
    @Entry var findPages: FocusState<Bool>.Binding?
}

struct DemoCommands: Commands {
    @Binding var appearance: Appearance
    @FocusedValue(\.findPages) private var findPages
    @Environment(\.openWindow) private var openWindow

    var body: some Commands {
        CommandGroup(replacing: .appInfo) {
            Button("About Swift Demo", systemImage: "info.circle") { openWindow(id: "about") }
        }
        CommandGroup(after: .pasteboard) {
            Divider()
            Button("Find Pages", systemImage: "magnifyingglass") { findPages?.wrappedValue = true }
                .keyboardShortcut("f")
                .disabled(findPages == nil)
        }
        SidebarCommands()
        CommandGroup(before: .sidebar) {
            Picker("Appearance", systemImage: "circle.lefthalf.filled", selection: $appearance) {
                ForEach(Appearance.allCases) { Text($0.title) }
            }
            Button("Toggle Compact Width", systemImage: "arrow.left.and.right.square", action: toggleCompactWidth)
                .keyboardShortcut("m", modifiers: [.command, .shift])
            Divider()
        }
        CommandGroup(replacing: .help) {
            Button("Keyboard Shortcuts", systemImage: "keyboard") { openWindow(id: "shortcuts") }
                .keyboardShortcut("/", modifiers: .command)
        }
    }

    private static var fullWidths: [Int: CGFloat] = [:]

    /// Stands in for Adwaita's adaptive preview: makes the front window narrow, or gives it its width back.
    private func toggleCompactWidth() {
        guard let window = NSApp.mainWindow else { return }
        var frame = window.frame
        if frame.width > 500 {
            Self.fullWidths[window.windowNumber] = frame.width
            frame.size.width = 400
        } else if let width = Self.fullWidths.removeValue(forKey: window.windowNumber) {
            frame.size.width = width
        }
        window.setFrame(frame, display: true, animate: true)
    }
}

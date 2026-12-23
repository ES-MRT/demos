import AppKit
import SwiftUI

/// Opens a view in a window of its own, without a scene in `App`.
enum StyleClassesWindow {
    static func open(_ view: some View, size: NSSize) {
        let controller = NSHostingController(rootView: view)
        controller.sceneBridgingOptions = .all
        let window = NSWindow(contentViewController: controller)
        window.isReleasedWhenClosed = false
        window.isRestorable = false
        window.tabbingMode = .disallowed
        window.styleMask.insert(.fullSizeContentView)
        window.setContentSize(size)
        window.center()
        window.makeKeyAndOrderFront(nil)
    }
}

// MARK: Status pages

struct StatusPagesDemo: View {
    @State private var showsSidebar = true
    @State private var isNarrow = false

    /// A narrow window floats the sidebar over the content, so the split view only shows its detail then.
    private var columns: Binding<NavigationSplitViewVisibility> {
        Binding { showsSidebar && !isNarrow ? .all : .detailOnly } set: {
            if !isNarrow { showsSidebar = $0 != .detailOnly }
        }
    }

    var body: some View {
        NavigationSplitView(columnVisibility: columns) {
            compact
                .toolbar(removing: .sidebarToggle)
                .navigationSplitViewColumnWidth(min: 180, ideal: 220, max: 260)
        } detail: {
            ContentUnavailableView {
                Label("Regular", systemImage: "hand.wave")
            } description: {
                Text("ContentUnavailableView fills an empty window or pane.")
            } actions: {
                Button("Button") {}.buttonBorderShape(.capsule).controlSize(.large)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .contentShape(.rect)
            .onTapGesture { if isNarrow { showsSidebar = false } }
            .overlay(alignment: .leading) {
                if isNarrow && showsSidebar {
                    compact.frame(width: 220).glassEffect(in: .rect(cornerRadius: 16)).padding(8)
                }
            }
            .toolbar {
                ToolbarItem(placement: .navigation) {
                    Toggle("Sidebar", systemImage: "sidebar.leading", isOn: $showsSidebar)
                        .help(showsSidebar ? "Hide Sidebar" : "Show Sidebar")
                }
            }
        }
        .navigationTitle("Status Pages")
        .frame(minWidth: 360, minHeight: 200)
        .onGeometryChange(for: Bool.self) { $0.size.width <= 450 } action: { isNarrow = $0 }
    }

    private var compact: some View {
        VStack(spacing: 8) {
            Image(systemName: "hand.wave").font(.largeTitle).foregroundStyle(.secondary).accessibilityHidden(true)
            Text("Compact").font(.headline).accessibilityAddTraits(.isHeader)
            Text("Smaller text styles fit a sidebar or a popover.")
                .font(.callout).foregroundStyle(.secondary).multilineTextAlignment(.center)
            Button("Button") {}.buttonBorderShape(.capsule).padding(.top, 4)
        }
        .padding()
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

// MARK: Sidebar

struct SidebarStyleDemo: View {
    @State private var selection = 1
    @State private var path: [Int] = []
    @State private var isNarrow = false

    var body: some View {
        Group {
            if isNarrow {
                // NavigationSplitView does not turn into a stack on macOS.
                NavigationStack(path: $path) {
                    List(1...5, id: \.self) { item in
                        NavigationLink("Item \(item)", value: item)
                    }
                    .listStyle(.sidebar)
                    .navigationTitle("Sidebar")
                    .navigationDestination(for: Int.self) { _ in detail }
                }
                .onChange(of: path) { if let item = path.last { selection = item } }
            } else {
                NavigationSplitView {
                    List(1...5, id: \.self, selection: Binding<Int?> { selection } set: { selection = $0 ?? selection }) {
                        Text("Item \($0)")
                    }
                    .listStyle(.sidebar)
                    .navigationSplitViewColumnWidth(min: 140, ideal: 190, max: 240)
                } detail: {
                    detail
                }
            }
        }
        .frame(minWidth: 360, minHeight: 240)
        .onGeometryChange(for: Bool.self) { $0.size.width <= 400 } action: { isNarrow = $0 }
    }

    private var detail: some View {
        ContentUnavailableView(
            "Sidebar", systemImage: "sidebar.left",
            description: Text("listStyle(.sidebar) gives a List the look of a sidebar. It works with plain rows, sections and outlines."))
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .navigationTitle("Sidebar")
    }
}

// MARK: Development window

/// Marks the main window as a development version with a striped bar under its toolbar.
enum DevelopmentStripe {
    private static let identifier = NSUserInterfaceItemIdentifier("developmentStripe")

    private static var mainWindow: NSWindow? {
        NSApp.windows.first { $0.identifier?.rawValue.hasPrefix("main") == true }
    }

    /// Kept by the window itself, so it survives closing the demo.
    static var isShown: Bool {
        get { mainWindow?.titlebarAccessoryViewControllers.contains { $0.view.identifier == identifier } ?? false }
        set {
            guard let window = mainWindow, newValue != isShown else { return }
            if newValue {
                let accessory = NSTitlebarAccessoryViewController()
                accessory.view = NSHostingView(rootView: StripeBar())
                accessory.view.identifier = identifier
                accessory.view.frame.size.height = 10
                accessory.layoutAttribute = .bottom
                window.addTitlebarAccessoryViewController(accessory)
            } else if let index = window.titlebarAccessoryViewControllers.firstIndex(where: { $0.view.identifier == identifier }) {
                window.removeTitlebarAccessoryViewController(at: index)
            }
        }
    }
}

private struct StripeBar: View {
    var body: some View {
        Canvas { context, size in
            for x in stride(from: -size.height, to: size.width, by: 20) {
                let stripe = Path { path in
                    path.move(to: CGPoint(x: x, y: size.height))
                    path.addLine(to: CGPoint(x: x + size.height, y: 0))
                    path.addLine(to: CGPoint(x: x + size.height + 10, y: 0))
                    path.addLine(to: CGPoint(x: x + 10, y: size.height))
                }
                context.fill(stripe, with: .style(.orange))
            }
        }
        .frame(height: 10)
        .accessibilityLabel("Development version")
    }
}

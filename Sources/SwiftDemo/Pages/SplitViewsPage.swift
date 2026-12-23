import SwiftUI

struct SplitViewsPage: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        StatusPage(
            page: .splitViews, elements: "NavigationSplitView, inspector, NavigationStack",
            note: """
                On macOS a split view does not turn into a stack in a narrow window, and a sidebar cannot change sides. \
                Here a narrow window uses a NavigationStack or a floating panel, and the sidebar on the right is an inspector.
                """
        ) {
            VStack(spacing: 18) {
                RunDemoButton(title: "Navigation Split View") { openWindow(value: DemoWindow.navigationSplit) }
                RunDemoButton(title: "Overlay Split View") { openWindow(value: DemoWindow.overlaySplit) }
            }
        }
    }
}

struct NavigationSplitDemo: View {
    @State private var isCompact = false
    @State private var showsContent = false

    var body: some View {
        Group {
            if isCompact {
                NavigationStack {
                    ContentUnavailableView {
                        Label("Sidebar", systemImage: "sidebar.left")
                    } actions: {
                        RunDemoButton(title: "Open Content") { showsContent = true }
                    }
                    .navigationTitle("Navigation Split View")
                    .navigationDestination(isPresented: $showsContent) { ContentPane().navigationTitle("Content") }
                }
                .onEscape(isEnabled: showsContent) { showsContent = false }
            } else {
                NavigationSplitView {
                    ContentUnavailableView("Sidebar", systemImage: "sidebar.left")
                        .navigationSplitViewColumnWidth(min: 180, ideal: 200, max: 280)
                } detail: {
                    ContentPane().navigationTitle("Navigation Split View")
                }
            }
        }
        .frame(minWidth: 360, maxWidth: .infinity, minHeight: 200, maxHeight: .infinity)
        .onGeometryChange(for: Bool.self) { $0.size.width <= 400 } action: { isCompact = $0 }
    }
}

struct OverlaySplitDemo: View {
    @State private var isCompact = false
    @State private var isShown = true
    @State private var side = HorizontalEdge.leading
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        Group {
            if isCompact {
                floating
            } else if side == .leading {
                NavigationSplitView(columnVisibility: columnVisibility) {
                    SidebarPane(side: $side).navigationSplitViewColumnWidth(min: 180, ideal: 220, max: 280)
                } detail: {
                    ContentPane()
                }
            } else {
                ContentPane()
                    .inspector(isPresented: $isShown) {
                        SidebarPane(side: $side).inspectorColumnWidth(min: 180, ideal: 220, max: 280)
                    }
                    .toolbar { ToolbarItem(placement: .primaryAction) { sidebarToggle } }
            }
        }
        .navigationTitle("Overlay Split View")
        .frame(minWidth: 360, maxWidth: .infinity, minHeight: 200, maxHeight: .infinity)
        .onGeometryChange(for: Bool.self) { $0.size.width <= 400 } action: { isCompact = $0 }
        .onChange(of: isCompact) { isShown = !isCompact }
    }

    private var columnVisibility: Binding<NavigationSplitViewVisibility> {
        Binding {
            isShown ? .all : .detailOnly
        } set: {
            isShown = $0 != .detailOnly
        }
    }

    /// The split view brings its own sidebar button; the other two layouts need this one.
    private var sidebarToggle: some View {
        Toggle(
            "Toggle Sidebar", systemImage: side == .leading ? "sidebar.left" : "sidebar.right",
            isOn: $isShown.animation(reduceMotion ? nil : .snappy)
        )
        .help("Toggle Sidebar")
    }

    /// The narrow layout: the sidebar floats over the dimmed content.
    private var floating: some View {
        ZStack(alignment: side == .leading ? .leading : .trailing) {
            ContentPane().disabled(isShown).accessibilityHidden(isShown)
            if isShown {
                Color.black.opacity(0.3)
                    .ignoresSafeArea()
                    .onTapGesture { show(false) }
                    .accessibilityHidden(true)
                    .transition(.opacity)
                SidebarPane(side: $side)
                    .frame(width: 260)
                    .glassEffect(.regular, in: .rect(cornerRadius: 18))
                    .padding(8)
                    .accessibilityElement(children: .contain)
                    .accessibilityAddTraits(.isModal)
                    .transition(reduceMotion ? .opacity : .move(edge: side == .leading ? .leading : .trailing))
            } else {
                // The strip at the window's edge that a drag starts from.
                Color.clear.frame(width: 24).contentShape(.rect).accessibilityHidden(true)
            }
        }
        .simultaneousGesture(
            DragGesture(minimumDistance: 10).onEnded { drag in
                let inward = side == .leading ? drag.translation.width : -drag.translation.width
                if isShown, inward < -40 { show(false) }
                if !isShown, inward > 40, startsAtEdge(drag) { show(true) }
            }
        )
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
        .onEscape(isEnabled: isShown) { show(false) }
        .toolbar {
            ToolbarItem(placement: side == .leading ? .navigation : .primaryAction) { sidebarToggle }
        }
    }

    @State private var width: CGFloat = 0

    private func startsAtEdge(_ drag: DragGesture.Value) -> Bool {
        side == .leading ? drag.startLocation.x < 24 : drag.startLocation.x > width - 24
    }

    private func show(_ shown: Bool) {
        withAnimation(reduceMotion ? nil : .snappy) { isShown = shown }
    }
}

private struct SidebarPane: View {
    @Binding var side: HorizontalEdge

    var body: some View {
        ContentUnavailableView {
            Label("Sidebar", systemImage: side == .leading ? "sidebar.left" : "sidebar.right")
        } actions: {
            Picker("Sidebar Position", selection: $side) {
                Text("Start").tag(HorizontalEdge.leading)
                Text("End").tag(HorizontalEdge.trailing)
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .controlSize(.large)
            .fixedSize()
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

private struct ContentPane: View {
    var body: some View {
        ContentUnavailableView("Content", systemImage: "doc.text")
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

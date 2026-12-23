import SwiftUI

struct MainWindow: View {
    // Launch arguments land in UserDefaults: `-page toasts`, `-window styleClasses`.
    @State private var selection =
        UserDefaults.standard.string(forKey: "page").flatMap(DemoPage.init) ?? .welcome
    @State private var search = ""
    @State private var columns = NavigationSplitViewVisibility.all
    @State private var toasts = ToastQueue()
    @FocusState private var sidebarFocused: Bool
    @FocusState private var searchFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        NavigationSplitView(columnVisibility: $columns) {
            sidebar.navigationSplitViewColumnWidth(min: 220, ideal: 230)
        } detail: {
            selection.content
                .id(selection)
                .navigationTitle(selection.title)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .toasts(toasts)
        }
        // The demo's links stay inside the demo.
        .environment(\.openURL, OpenURLAction { url in
            toasts.show("This would open \(url.absoluteString)")
            return .handled
        })
        // macOS does not collapse a split view, so a narrow window hides the sidebar here.
        .onGeometryChange(for: Bool.self) { $0.size.width <= 600 } action: { columns = $0 ? .detailOnly : .all }
        .frame(minWidth: columns == .detailOnly ? 360 : 540, minHeight: 360)
        .onAppear {
            if let demo = UserDefaults.standard.string(forKey: "window").flatMap(DemoWindow.init) {
                openWindow(value: demo)
            }
        }
    }

    private var sidebar: some View {
        let groups = DemoPage.groups(matching: search)
        // A Command-click asks for no selection; the page stays.
        return ScrollViewReader { proxy in List(selection: Binding { selection } set: { selection = $0 ?? selection }) {
            ForEach(groups) { group in
                Section {
                    ForEach(group.pages) { page in
                        Label(page.title, systemImage: page.symbol)
                            .symbolEffect(
                                .variableColor.iterative, options: .repeat(.continuous),
                                isActive: page == .spinner && !reduceMotion)
                    }
                } header: {
                    if let title = group.title { Text(title) }
                }
            }
        }
        // A page given at launch may be below the fold.
        .onAppear { proxy.scrollTo(selection, anchor: .center) }
        }
        .focused($sidebarFocused)
        .overlay {
            if groups.isEmpty { ContentUnavailableView.search(text: search) }
        }
        .searchable(text: $search, placement: .sidebar, prompt: "Find pages")
        .searchFocused($searchFocused)
        .focusedSceneValue(\.findPages, $searchFocused)
        .onSubmit(of: .search) { sidebarFocused = true }
    }
}

import SwiftUI

enum SettingsTab: String {
    case layout = "Layout"
    case search = "Search"
}

/// The text of a settings row, shared by the pages and the search.
struct SettingsRow: Identifiable, Hashable {
    let tab: SettingsTab
    let group: String
    let title: String
    var subtitle = ""

    var id: Self { self }

    static let all = [
        SettingsRow(tab: .layout, group: "Pages", title: "Layout", subtitle: "The tab you see first"),
        SettingsRow(tab: .layout, group: "Pages", title: "Search", subtitle: "The tab about finding settings"),
        SettingsRow(tab: .layout, group: "Groups", title: "A Group Without a Title"),
        SettingsRow(tab: .layout, group: "Groups", title: "Pages"),
        SettingsRow(tab: .layout, group: "Groups", title: "Groups"),
        SettingsRow(tab: .layout, group: "Groups", title: "Preferences"),
        SettingsRow(tab: .layout, group: "Preferences", title: "Settings go in rows like this one"),
        SettingsRow(tab: .layout, group: "Toasts", title: "Show a Toast"),
        SettingsRow(tab: .layout, group: "Subpages", title: "Open Subpage"),
        SettingsRow(tab: .layout, group: "Subpages", title: "Open Another Subpage"),
        SettingsRow(tab: .search, group: "Searching", title: "Click the search field"),
        SettingsRow(tab: .search, group: "Searching", title: "Press the keyboard shortcut"),
        SettingsRow(tab: .search, group: "Searching", title: "Just start typing"),
    ]

    static func rows(in group: String) -> [SettingsRow] { all.filter { $0.group == group } }

    static func matching(_ search: String) -> [SettingsRow] {
        let search = search.trimmingCharacters(in: .whitespaces)
        return all.filter { $0.title.localizedStandardContains(search) || $0.subtitle.localizedStandardContains(search) }
    }
}

private enum Subpage: String {
    case first = "Subpage"
    case second = "Another Subpage"
}

struct SettingsView: View {
    @State private var tab = SettingsTab.layout
    @State private var path: [Subpage] = []
    @State private var search = ""
    /// The search result to scroll to and mark for a moment.
    @State private var target: SettingsRow?
    @State private var toasts = ToastQueue()
    @FocusState private var searchFocused: Bool

    var body: some View {
        TabView(selection: $tab) {
            Tab("Layout", systemImage: "rectangle.3.group", value: SettingsTab.layout) {
                NavigationStack(path: $path) {
                    searchable { LayoutSettings(path: $path, target: target) }
                        .navigationDestination(for: Subpage.self) { SubpageView(subpage: $0, path: $path) }
                }
            }
            Tab("Search", systemImage: "magnifyingglass", value: SettingsTab.search) {
                searchable { SearchSettings(target: target) }
            }
        }
        .frame(width: 560, height: 640)
        .toasts(toasts)
        .background {
            Button("Find") {
                path = []
                searchFocused = true
            }
            .keyboardShortcut("f")
            .opacity(0)
            .accessibilityHidden(true)
        }
        // With the focus in the field, typing searches right away.
        .onAppear { searchFocused = true }
        .onChange(of: tab) { searchFocused = true }
        .task(id: target) {
            guard target != nil else { return }
            try? await Task.sleep(for: .seconds(1.5))
            if !Task.isCancelled { target = nil }
        }
    }

    /// The page under a search field, or the results while there is something to search for.
    private func searchable(@ViewBuilder page: () -> some View) -> some View {
        Group {
            if search.trimmingCharacters(in: .whitespaces).isEmpty {
                page()
            } else {
                SearchResults(search: search) { row in
                    search = ""
                    path = []
                    tab = row.tab
                    target = row
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .searchable(text: $search, prompt: "Search Settings")
        .searchFocused($searchFocused)
    }
}

private struct SearchResults: View {
    let search: String
    let open: (SettingsRow) -> Void

    var body: some View {
        let rows = SettingsRow.matching(search)
        if rows.isEmpty {
            ContentUnavailableView.search(text: search)
        } else {
            Form {
                ForEach(rows) { row in
                    Button { open(row) } label: {
                        LinkRow(title: row.title, subtitle: "\(row.tab.rawValue) → \(row.group)")
                    }
                    .buttonStyle(.plain)
                }
            }
            .formStyle(.grouped)
        }
    }
}

private struct LinkRow: View {
    let title: String
    var subtitle = ""

    var body: some View {
        LabeledContent {
            Image(systemName: "chevron.forward").foregroundStyle(.tertiary).accessibilityHidden(true)
        } label: {
            Text(title)
            if !subtitle.isEmpty { Text(subtitle) }
        }
        .contentShape(.rect)
    }
}

/// A grouped form that scrolls to the search result.
private struct SettingsForm<Content: View>: View {
    let target: SettingsRow?
    @ViewBuilder let content: Content
    @State private var position = ScrollPosition(edge: .top)

    var body: some View {
        ScrollViewReader { proxy in
            Form { content }
                .formStyle(.grouped)
                // The toolbar grows after the first layout and leaves the form scrolled down a little.
                .scrollPosition($position)
                .task {
                    try? await Task.sleep(for: .milliseconds(50))
                    if target == nil { position.scrollTo(edge: .top) }
                }
                .task(id: target) {
                    if let target { withAnimation { proxy.scrollTo(target, anchor: .center) } }
                }
        }
    }
}

extension View {
    /// Lets the search scroll to the row and marks it when it is the result.
    fileprivate func settingsRow(_ row: SettingsRow, target: SettingsRow?) -> some View {
        background {
            RoundedRectangle(cornerRadius: 8)
                .fill(.tint.opacity(row == target ? 0.3 : 0))
                .padding(-6)
        }
        .id(row)
    }
}

private struct SettingsRowView<Accessory: View>: View {
    let row: SettingsRow
    let target: SettingsRow?
    @ViewBuilder var accessory: Accessory

    var body: some View {
        LabeledContent {
            accessory
        } label: {
            Text(row.title)
            if !row.subtitle.isEmpty { Text(row.subtitle) }
        }
        .settingsRow(row, target: target)
    }
}

private struct LayoutSettings: View {
    @Binding var path: [Subpage]
    let target: SettingsRow?
    @Environment(ToastQueue.self) private var toasts

    var body: some View {
        VStack(spacing: 0) {
            Label("A page can have a banner", systemImage: "info.circle")
                .frame(maxWidth: .infinity)
                .padding(8)
                .background(.tint.quaternary, ignoresSafeAreaEdges: [])
            form
        }
    }

    private var form: some View {
        SettingsForm(target: target) {
            Section {
                Text("A page can start with a description of what its settings are for.")
                    .foregroundStyle(.secondary)
            }
            plainSection("Pages", "Settings are split into pages. Each page is a tab of this window.")
            plainSection(
                "Groups",
                """
                Rows that belong together form a group. A group can have a title and a description, and a description \
                that is too long for one line continues on the next one, as this one does.
                """)
            Section {
                rows("Preferences") { _ in }
            } header: {
                Text("Preferences")
            } footer: {
                Text("Anything else can go below the rows.")
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            Section("Toasts") {
                rows("Toasts") { _ in Button("Show") { toasts.show("This is a toast") } }
            }
            Section {
                ForEach(SettingsRow.rows(in: "Subpages")) { row in
                    Button { path.append(row.title == "Open Subpage" ? .first : .second) } label: { LinkRow(title: row.title) }
                        .buttonStyle(.plain)
                        .settingsRow(row, target: target)
                }
            } header: {
                Text("Subpages")
                Text("A page can open more pages on top of itself.")
            }
        }
    }

    private func plainSection(_ group: String, _ description: String) -> some View {
        Section {
            rows(group) { _ in }
        } header: {
            Text(group)
            Text(description)
        }
    }

    private func rows(_ group: String, @ViewBuilder accessory: @escaping (SettingsRow) -> some View) -> some View {
        ForEach(SettingsRow.rows(in: group)) { row in
            SettingsRowView(row: row, target: target) { accessory(row) }
        }
    }
}

private struct SearchSettings: View {
    let target: SettingsRow?

    var body: some View {
        SettingsForm(target: target) {
            Section {
                ForEach(SettingsRow.rows(in: "Searching")) { row in
                    SettingsRowView(row: row, target: target) {
                        if row.title == "Press the keyboard shortcut" {
                            Text("⌘F").accessibilityLabel("Command F")
                        }
                    }
                }
            } header: {
                Text("Searching")
                Text("The search looks through the rows of every page. There are three ways to start it.")
            }
        }
    }
}

private struct SubpageView: View {
    let subpage: Subpage
    @Binding var path: [Subpage]

    var body: some View {
        VStack(spacing: 20) {
            Text(subpage.rawValue).font(.largeTitle.bold()).accessibilityAddTraits(.isHeader)
            if subpage == .first {
                RunDemoButton(title: "Open Another Subpage") { path.append(.second) }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .overlay(alignment: .topLeading) {
            Button("Back", systemImage: "chevron.backward") { _ = path.popLast() }
                .keyboardShortcut("[")
                .padding(16)
        }
        .navigationTitle(subpage.rawValue)
        // A settings window takes the system's Back button for a tab, and it does nothing there.
        .navigationBarBackButtonHidden()
    }
}

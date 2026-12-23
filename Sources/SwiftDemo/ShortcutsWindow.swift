import SwiftUI

struct ShortcutsWindow: View {
    private static let groups: [(title: String, shortcuts: [(title: String, keys: String)])] = [
        ("General", [
            ("Move to the Menu Bar", "⌃F2"), ("Find Pages", "⌘F"), ("Settings", "⌘,"), ("Keyboard Shortcuts", "⌘/"),
            ("Show or Hide the Sidebar", "⌃⌘S"), ("Toggle Compact Width", "⇧⌘M"),
            ("Close Current Window", "⌘W"), ("Quit", "⌘Q"),
        ]),
        ("Tab View", [
            ("New Tab", "⌘T"), ("New Window", "⌘N"), ("Close Tab", "⌘W"), ("Show All Tabs", "⇧⌘\\"),
            ("Previous Tab", "⌃⇧⇥"), ("Next Tab", "⌃⇥"), ("First Tab", "⌃↖"), ("Last Tab", "⌃↘"),
            ("Move Tab Left", "⌃⇧⇞"), ("Move Tab Right", "⌃⇧⇟"),
            ("Move Tab to Start", "⌃⇧↖"), ("Move Tab to End", "⌃⇧↘"),
            ("Switch to Tab 1–9", "⌘1 … ⌘9"), ("Switch to Tab 10", "⌘0"),
        ]),
    ]

    @State private var search = ""

    var body: some View {
        let groups = Self.groups
            .map { group in
                (group.title, group.shortcuts.filter { search.isEmpty || $0.title.localizedStandardContains(search) })
            }
            .filter { !$0.1.isEmpty }
        Form {
            ForEach(groups, id: \.0) { title, shortcuts in
                Section(title) {
                    ForEach(shortcuts, id: \.title) { LabeledContent($0.title, value: $0.keys) }
                }
            }
        }
        .formStyle(.grouped)
        .overlay {
            if groups.isEmpty { ContentUnavailableView.search(text: search) }
        }
        .searchable(text: $search, prompt: "Find shortcuts")
    }
}

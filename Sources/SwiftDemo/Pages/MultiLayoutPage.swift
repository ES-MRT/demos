import SwiftUI

struct MultiLayoutPage: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        StatusPage(
            page: .multiLayout, elements: "ZStack, frame, padding, onGeometryChange",
            note: """
                SwiftUI keeps the state of a view that stays in the same place in the code, so one layout with two sets \
                of values is enough. Type in the sidebar, then make the window narrow: the text stays.
                """
        ) {
            RunDemoButton { openWindow(value: DemoWindow.multiLayout) }
        }
    }
}

struct MultiLayoutDemo: View {
    @State private var isCompact = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        // One tree for both layouts. An `if` around the panes would make new ones and lose their state.
        ZStack(alignment: isCompact ? .bottom : .leading) {
            Pane(title: "Content", prompt: "Text in the content")
                .padding(isCompact ? .bottom : .leading, isCompact ? 136 : 236)
            Pane(title: "Sidebar", prompt: "Text in the sidebar")
                .frame(maxWidth: isCompact ? .infinity : 220, maxHeight: isCompact ? 120 : .infinity)
                .glassEffect(.regular, in: .rect(cornerRadius: 18))
                .padding(8)
                .accessibilitySortPriority(isCompact ? 0 : 1)
        }
        .frame(minWidth: 360, maxWidth: .infinity, minHeight: 200, maxHeight: .infinity)
        .animation(reduceMotion ? nil : .snappy, value: isCompact)
        .onGeometryChange(for: Bool.self) { $0.size.width <= 500 } action: { isCompact = $0 }
        .navigationTitle("Multi-Layout View Demo")
        .toolbar(removing: .title)
    }
}

private struct Pane: View {
    let title: String
    let prompt: String
    @State private var text = ""

    var body: some View {
        VStack(spacing: 12) {
            Text(title).font(.largeTitle).accessibilityAddTraits(.isHeader)
            TextField(title, text: $text, prompt: Text(prompt))
                .textFieldStyle(.roundedBorder)
                .frame(maxWidth: 180)
        }
        .padding()
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

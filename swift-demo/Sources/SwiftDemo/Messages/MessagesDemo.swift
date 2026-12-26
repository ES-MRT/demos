import SwiftUI

/// The conversations beside the one that is open.
struct MessagesDemo: View {
    @State private var store = MessageStore()
    @State private var columns = NavigationSplitViewVisibility.all
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        NavigationSplitView(columnVisibility: $columns) {
            List(selection: Binding { store.selection } set: { store.selection = $0 ?? store.selection }) {
                ForEach(store.conversations) { ConversationRow(conversation: $0) }
            }
            .navigationSplitViewColumnWidth(min: 220, ideal: 260)
        } detail: {
            ConversationView().id(store.selection)
        }
        .navigationTitle(store.selection)
        .navigationSubtitle(store.current?.isTyping == true ? "Typing…" : "")
        .environment(store)
        // macOS does not collapse a split view, so a narrow window hides the sidebar here.
        .onGeometryChange(for: Bool.self) { $0.size.width <= 600 } action: { columns = $0 ? .detailOnly : .all }
        .task {
            // `-play slam` sends that effect after launch, to look at it.
            guard let play = UserDefaults.standard.string(forKey: "play") else { return await store.interrupt() }
            try? await Task.sleep(for: .seconds(1.5))
            perform(play)
        }
    }

    private func perform(_ play: String) {
        if let effect = MessageEffect(rawValue: play) { return store.send(effect.sample, effect: effect) }
        switch play {
        case "send": store.send("On my way. Save me a dry seat.")
        case "picture": store.sendPicture()
        case "react": withAnimation(MessageMotion.pop) { store.reacting = 6 }
        case "zoom": withAnimation(MessageMotion.zoom) { store.zoomed = 4 }
        default: break
        }
    }
}

private struct ConversationRow: View {
    let conversation: Conversation

    var body: some View {
        HStack(spacing: 10) {
            AvatarView(name: conversation.name, size: 40).accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                HStack(alignment: .firstTextBaseline) {
                    Text(conversation.name).fontWeight(.semibold).lineLimit(1)
                    Spacer(minLength: 4)
                    Text(conversation.time).font(.caption).foregroundStyle(.secondary)
                }
                HStack(alignment: .top, spacing: 4) {
                    Text(conversation.isTyping ? "Typing…" : conversation.summary)
                        .font(.callout)
                        .foregroundStyle(.secondary)
                        .lineLimit(2, reservesSpace: true)
                        .contentTransition(.opacity)
                    Spacer(minLength: 0)
                    if conversation.unread > 0 {
                        Text(conversation.unread, format: .number)
                            .font(.caption2.bold().monospacedDigit())
                            .foregroundStyle(.white)
                            .contentTransition(.numericText(value: Double(conversation.unread)))
                            .padding(.horizontal, 5)
                            .frame(minWidth: 17, minHeight: 17)
                            .background(.tint, in: .capsule)
                            .transition(.scale(scale: 0.1).combined(with: .opacity))
                            .accessibilityLabel("\(conversation.unread) unread")
                    }
                }
            }
        }
        .padding(.vertical, 5)
        .accessibilityElement(children: .combine)
    }
}

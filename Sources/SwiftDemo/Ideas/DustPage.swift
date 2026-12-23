import SwiftUI

struct ChatMessage: Identifiable, Equatable {
    enum Content: Equatable {
        case text(String), picture(String), voice(seconds: Int)

        var summary: String {
            switch self {
            case .text(let text): text
            case .picture(let caption): "Picture. \(caption)"
            case .voice(let seconds): "Voice message, \(seconds) seconds"
            }
        }
    }
    let id: Int
    let isMine: Bool
    let content: Content

    static let samples = [
        ChatMessage(id: 0, isMine: false, content: .text("Morning! Did the tent dry out?")),
        ChatMessage(id: 1, isMine: true, content: .text("Mostly. It smells like a wet dog, but a happy one.")),
        ChatMessage(id: 2, isMine: false, content: .picture("The view from the ridge")),
        ChatMessage(id: 3, isMine: true, content: .text("That light is unreal. I should have got up with you.")),
        ChatMessage(id: 4, isMine: false, content: .voice(seconds: 14)),
        ChatMessage(id: 5, isMine: true, content: .text("Ha! Next time I bring the good coffee and you bring the map.")),
        ChatMessage(id: 6, isMine: false, content: .text("Deal. The map is the one thing I did not lose.")),
    ]
}

/// The list and what was taken out of it.
@Observable
final class ChatLog {
    private(set) var messages = ChatMessage.samples
    /// The last one is the first that Undo brings back.
    private(set) var deleted: [ChatMessage] = []
    /// Where the bubbles are on the stage. Not observed: it changes with every scroll step.
    @ObservationIgnored var frames: [Int: CGRect] = [:]
    /// Put back, but not laid out yet, so the dust does not know where to land.
    @ObservationIgnored var arriving: Set<Int> = []

    func remove(_ id: Int) {
        guard let index = messages.firstIndex(where: { $0.id == id }) else { return }
        deleted.append(messages.remove(at: index))
    }

    /// Puts messages back where they were. The numbers are the order of the chat.
    func restore(_ restored: [ChatMessage]) {
        deleted.removeAll { restored.contains($0) }
        messages = (messages + restored).sorted { $0.id < $1.id }
    }
}

struct DustPage: View {
    @State private var chat = ChatLog()
    @State private var scene = DustScene()
    @State private var hasDust = false
    /// These are in the list but invisible: the dust shows them.
    @State private var inTheAir: Set<Int> = []
    @State private var selection: Int?
    @State private var userActed = false
    @FocusState private var isFocused: Bool
    @Environment(\.displayScale) private var displayScale
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        IdeaPage(
            page: .dust,
            elements: "ScrollView, ImageRenderer, MTKView, Metal point primitives",
            steps: Self.steps, sources: Self.sources, isFullBleed: false
        ) {
            ScrollViewReader { scroller in
                ScrollView {
                    VStack(spacing: 10) {
                        ForEach(chat.messages) { row($0) }
                    }
                    .padding(20)
                    .frame(maxWidth: 640)
                    .frame(maxWidth: .infinity)
                }
                .focusable()
                .focusEffectDisabled()
                .focused($isFocused)
                .onMoveCommand { direction in
                    move(direction)
                    if let selection { scroller.scrollTo(selection) }
                }
                .onDeleteCommand(perform: deleteSelection)
                .onChange(of: chat.messages) { old, new in
                    guard new.count > old.count, let back = new.first(where: { !old.contains($0) }) else { return }
                    scroller.scrollTo(back.id)
                }
            }
            .overlay {
                if chat.messages.isEmpty {
                    ContentUnavailableView(
                        "All Gone", systemImage: "wind", description: Text("Restore All brings the chat back."))
                }
            }
            .background { background }
            .overlay {
                MetalStage(scene: scene, isPaused: !hasDust)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            .coordinateSpace(.named("stage"))
        } controls: {
            HStack {
                Button("Delete", systemImage: "trash", action: deleteSelection)
                    .disabled(selection == nil)
                    .help("Delete the selected message")
                Button("Undo", systemImage: "arrow.uturn.backward") { restore(chat.deleted.suffix(1)) }
                    .keyboardShortcut("z")
                    .disabled(chat.deleted.isEmpty)
                Button("Restore All", systemImage: "arrow.counterclockwise") { restore(chat.deleted) }
                    .disabled(chat.deleted.isEmpty)
            }
            .fixedSize()
        }
        .onAppear {
            // The page keeps the scene, so the scene must not keep the page: this holds only bindings.
            scene.onFinish = { [hasDust = $hasDust, inTheAir = $inTheAir] id, isBack, isLast in
                if isBack { inTheAir.wrappedValue.remove(id) }
                if isLast { hasDust.wrappedValue = false }
            }
            isFocused = true
        }
        .onDisappear { scene.onFinish = { _, _, _ in } }
        // Starts again if the appearance changes: a task sees the environment as it was when it began.
        .task(id: colorScheme) {
            // One message goes by itself, so the page shows what it is about.
            guard !reduceMotion, (try? await Task.sleep(for: .seconds(1.9))) != nil, !userActed else { return }
            delete(2)
        }
    }

    private var background: some View {
        LinearGradient(
            colors: colorScheme == .dark
                ? [Color(red: 0.07, green: 0.09, blue: 0.16), Color(red: 0.10, green: 0.07, blue: 0.14)]
                : [Color(red: 0.90, green: 0.95, blue: 0.99), Color(red: 0.98, green: 0.93, blue: 0.92)],
            startPoint: .topLeading, endPoint: .bottomTrailing
        )
        .ignoresSafeArea()
    }

    private func row(_ message: ChatMessage) -> some View {
        MessageRow(
            message: message, isSelected: selection == message.id, isHidden: inTheAir.contains(message.id),
            select: {
                selection = message.id
                isFocused = true
            },
            delete: { delete(message.id) },
            moved: { moved(message, to: $0) }
        )
        .id(message.id)
        // The dust is the transition; the others only close the gap.
        .transition(reduceMotion ? .opacity : .identity)
    }

    // MARK: Deleting

    private func deleteSelection() {
        if let selection { delete(selection) }
    }

    private func delete(_ id: Int) {
        guard let index = chat.messages.firstIndex(where: { $0.id == id }) else { return }
        userActed = true
        let message = chat.messages[index]
        if selection == id {
            // The next message, so Delete can be pressed again.
            let rest = chat.messages.filter { $0.id != id }
            selection = rest.isEmpty ? nil : rest[min(index, rest.count - 1)].id
        }
        guard !reduceMotion, !scene.turn(id, back: false), let frame = chat.frames[id],
            let picture = picture(of: message, size: frame.size),
            scene.add(picture, id: id, frame: frame, wind: message.isMine ? -1 : 1, isReturning: false)
        else { return remove(id) }
        hasDust = true
        Task {
            // The dust lies exactly on the bubble at first. Once it is drawn, the bubble can go without a flicker.
            try? await Task.sleep(for: .milliseconds(60))
            remove(id)
        }
    }

    private func remove(_ id: Int) {
        inTheAir.insert(id)
        withAnimation(.smooth(duration: 0.5).delay(reduceMotion ? 0 : 0.2)) { chat.remove(id) }
        AccessibilityNotification.Announcement("Message deleted").post()
    }

    private func restore(_ messages: [ChatMessage]) {
        guard !messages.isEmpty else { return }
        userActed = true
        for id in messages.map(\.id) {
            if reduceMotion {
                inTheAir.remove(id)
            } else if !scene.turn(id, back: true) {
                chat.arriving.insert(id)
            }
        }
        withAnimation(.smooth(duration: 0.4)) { chat.restore(messages) }
    }

    private func moved(_ message: ChatMessage, to frame: CGRect) {
        chat.frames[message.id] = frame
        guard chat.arriving.remove(message.id) != nil else { return scene.move(message.id, to: frame) }
        if let picture = picture(of: message, size: frame.size),
            scene.add(picture, id: message.id, frame: frame, wind: message.isMine ? -1 : 1, isReturning: true)
        {
            hasDust = true
        } else {
            inTheAir.remove(message.id)
        }
    }

    /// The bubble as the screen shows it, pixel for pixel.
    private func picture(of message: ChatMessage, size: CGSize) -> CGImage? {
        let renderer = ImageRenderer(
            content: MessageBubble(message: message)
                .frame(width: size.width, height: size.height)
                .environment(\.colorScheme, colorScheme))
        renderer.scale = displayScale
        return renderer.cgImage
    }

    private func move(_ direction: MoveCommandDirection) {
        let ids = chat.messages.map(\.id)
        guard let selection, let index = ids.firstIndex(of: selection) else { return selection = ids.last }
        switch direction {
        case .up: self.selection = ids[max(index - 1, 0)]
        case .down: self.selection = ids[min(index + 1, ids.count - 1)]
        default: break
        }
    }

    private static let steps = [
        "When you delete a message, the page draws its bubble once more into a picture, at the size and place it has on screen, and lays that picture over the list.",
        "The picture is cut into grains of one pixel, up to 250,000 of them. At rest they fit together without a seam, so nobody sees the bubble being swapped for its double.",
        "Each grain has a moment to leave. It depends mostly on how far it is from the open end, a little on smooth noise, which makes the edge ragged, and a little on luck, which sends strays ahead.",
        "In the air a grain rides the wind through a field of whirls. The field is the curl of smooth noise: it turns the dust without heaping it up. Neighbours feel almost the same air, so they move in veils and not like static.",
        "No grain remembers anything. The vertex shader works out its place from the time alone. Undo just runs the clock backwards, and the dust falls back into place as the message.",
        "The list closes the gap with an ordinary SwiftUI animation. The Metal layer lets clicks through and draws only while there is dust.",
    ]

    private static let sources = [
        IdeaSource(
            title: "Telegram for iOS, DustEffect", detail: "The original: grains in a buffer, moved by a compute shader and stirred by a small fluid simulation.",
            url: "https://github.com/TelegramMessenger/Telegram-iOS/tree/master/submodules/TelegramUI/Components/DustEffect"),
        IdeaSource(
            title: "Adding Particle Effects to DOM Elements with Canvas", detail: "CSS-Tricks: take a picture of the element, then swap it for particles.",
            url: "https://css-tricks.com/adding-particle-effects-to-dom-elements-with-canvas/"),
        IdeaSource(
            title: "Thanos Snap Effect Tutorial by Red Stapler", detail: "The same idea with a few dozen layers in place of single grains.",
            url: "https://redstapler.co/thanos-snap-effect-javascript-tutorial/"),
    ]
}

private struct MessageRow: View {
    let message: ChatMessage
    let isSelected: Bool
    let isHidden: Bool
    let select: () -> Void
    let delete: () -> Void
    let moved: (CGRect) -> Void
    @State private var isHovered = false

    var body: some View {
        HStack(spacing: 8) {
            if message.isMine {
                Spacer(minLength: 0)
                deleteButton
            }
            MessageBubble(message: message)
                .onGeometryChange(for: CGRect.self) { $0.frame(in: .named("stage")) } action: { moved($0) }
                .overlay {
                    if isSelected {
                        RoundedRectangle(cornerRadius: MessageBubble.radius + 3).strokeBorder(.tint, lineWidth: 2).padding(-4)
                    }
                }
                .onTapGesture(perform: select)
                .contextMenu { Button("Delete", systemImage: "trash", role: .destructive, action: delete) }
                .accessibilityElement()
                .accessibilityLabel("\(message.isMine ? "You" : "Robin"): \(message.content.summary)")
                .accessibilityAddTraits(isSelected ? [.isButton, .isSelected] : .isButton)
                .accessibilityAction(.default, select)
                .accessibilityAction(named: "Delete", delete)
            if !message.isMine {
                deleteButton
                Spacer(minLength: 0)
            }
        }
        .contentShape(.rect)
        .onHover { isHovered = $0 }
        .opacity(isHidden ? 0 : 1)
        .allowsHitTesting(!isHidden)
    }

    private var deleteButton: some View {
        Button("Delete Message", systemImage: "trash", action: delete)
            .labelStyle(.iconOnly)
            .buttonStyle(.borderless)
            .frame(width: 28, height: 28)
            .opacity(isHovered || isSelected ? 1 : 0)
            // VoiceOver has the action on the bubble.
            .accessibilityHidden(true)
    }
}

/// Only plain shapes and text, so that ImageRenderer draws the same as the screen.
private struct MessageBubble: View {
    static let radius: CGFloat = 18
    let message: ChatMessage
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        content
            .foregroundStyle(message.isMine ? .white : .primary)
            .background(fill, in: .rect(cornerRadius: Self.radius))
            .clipShape(.rect(cornerRadius: Self.radius))
    }

    private var fill: AnyShapeStyle {
        message.isMine
            ? AnyShapeStyle(
                LinearGradient(
                    colors: [Color(red: 0.16, green: 0.50, blue: 0.98), Color(red: 0.32, green: 0.36, blue: 0.92)],
                    startPoint: .top, endPoint: .bottom))
            : AnyShapeStyle(colorScheme == .dark ? Color(white: 0.23) : .white)
    }

    @ViewBuilder private var content: some View {
        switch message.content {
        case .text(let text):
            Text(text)
                .font(.title3)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.horizontal, 14)
                .padding(.vertical, 9)
        case .picture(let caption):
            VStack(alignment: .leading, spacing: 0) {
                Ridge().frame(idealWidth: 330, maxWidth: 330).frame(height: 190)
                Text(caption).font(.title3).padding(.horizontal, 14).padding(.vertical, 9)
            }
        case .voice(let seconds):
            HStack(spacing: 10) {
                Image(systemName: "waveform.circle.fill").font(.system(size: 30)).foregroundStyle(.pink)
                HStack(spacing: 2.5) {
                    ForEach(0..<30, id: \.self) { bar in
                        Capsule()
                            .fill(Color.pink.opacity(bar < 11 ? 1 : 0.35))
                            .frame(width: 3, height: 5 + 20 * abs(sin(Double(bar) * 0.55) * cos(Double(bar) * 1.7)))
                    }
                }
                Text(Duration.seconds(seconds), format: .time(pattern: .minuteSecond)).font(.callout).monospacedDigit()
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 9)
        }
    }
}

/// A morning in the mountains.
private struct Ridge: View {
    private static let hills: [(base: Double, height: Double, pace: Double, color: Color)] = [
        (0.62, 0.16, 5.1, Color(red: 0.80, green: 0.42, blue: 0.55)),
        (0.74, 0.14, 7.3, Color(red: 0.50, green: 0.26, blue: 0.52)),
        (0.88, 0.12, 9.7, Color(red: 0.22, green: 0.14, blue: 0.36)),
    ]

    var body: some View {
        Canvas { context, size in
            let sky = Gradient(colors: [
                Color(red: 0.27, green: 0.36, blue: 0.72), Color(red: 0.96, green: 0.58, blue: 0.52),
                Color(red: 1, green: 0.82, blue: 0.52),
            ])
            context.fill(
                Path(CGRect(origin: .zero, size: size)),
                with: .linearGradient(sky, startPoint: .zero, endPoint: CGPoint(x: 0, y: size.height * 0.75)))
            let sun = CGPoint(x: size.width * 0.68, y: size.height * 0.44)
            context.fill(
                Path(CGRect(origin: .zero, size: size)),
                with: .radialGradient(
                    Gradient(colors: [Color(red: 1, green: 0.95, blue: 0.75).opacity(0.9), .clear]), center: sun,
                    startRadius: 0, endRadius: size.height * 0.6))
            context.fill(
                Path(ellipseIn: CGRect(x: sun.x - 17, y: sun.y - 17, width: 34, height: 34)),
                with: .color(Color(red: 1, green: 0.97, blue: 0.86)))
            for hill in Self.hills {
                var path = Path()
                path.move(to: CGPoint(x: 0, y: size.height))
                for x in stride(from: 0, through: size.width + 3, by: 3) {
                    let t = x / size.width * hill.pace
                    let rise = 0.55 * sin(t) + 0.3 * sin(t * 2.3 + hill.pace) + 0.15 * sin(t * 6.1)
                    path.addLine(to: CGPoint(x: x, y: size.height * (hill.base - hill.height * rise)))
                }
                path.addLine(to: CGPoint(x: size.width + 3, y: size.height))
                context.fill(path, with: .color(hill.color))
            }
        }
    }
}

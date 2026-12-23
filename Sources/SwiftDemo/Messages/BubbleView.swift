import SwiftUI

nonisolated struct BubbleShape: Shape {
    let isMine: Bool
    let hasTail: Bool

    func path(in rect: CGRect) -> Path {
        let body = Path(roundedRect: rect, cornerRadius: min(17, rect.height / 2), style: .continuous)
        guard hasTail else { return body }
        var tail = Path()
        tail.move(to: CGPoint(x: rect.maxX, y: rect.maxY - 17))
        tail.addQuadCurve(to: CGPoint(x: rect.maxX + 6, y: rect.maxY), control: CGPoint(x: rect.maxX, y: rect.maxY - 4))
        tail.addQuadCurve(to: CGPoint(x: rect.maxX - 13, y: rect.maxY - 3), control: CGPoint(x: rect.maxX - 4, y: rect.maxY + 1))
        tail.closeSubpath()
        if !isMine { tail = tail.applying(CGAffineTransform(a: -1, b: 0, c: 0, d: 1, tx: rect.minX + rect.maxX, ty: 0)) }
        return body.union(tail)
    }
}

/// One message: its bubble, its reaction and the effect it came with.
struct BubbleView: View {
    let message: Message
    let hasTail: Bool
    /// The height of the conversation, over which the colour of your bubbles runs.
    let height: CGFloat
    let pictures: Namespace.ID
    @Environment(MessageStore.self) private var store
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var start: Date?
    @State private var isRevealed = false

    private var anchor: UnitPoint { message.isMine ? .bottomTrailing : .bottomLeading }

    var body: some View {
        let anchor = anchor
        return content
            .overlay(alignment: message.isMine ? .topLeading : .topTrailing) { badge }
            .keyframeAnimator(initialValue: MessageMotion.Pose(), trigger: reduceMotion ? 0 : message.plays) { view, pose in
                view
                    .scaleEffect(pose.scale, anchor: anchor)
                    .rotationEffect(.degrees(pose.degrees), anchor: anchor)
                    .opacity(pose.opacity)
            } keyframes: { _ in
                MessageMotion.keyframes(for: message.effect, isMine: message.isMine)
            }
            .onChange(of: message.plays) { start = reduceMotion ? nil : .now }
            .task(id: start) {
                guard start != nil, let effect = message.effect else { return }
                try? await Task.sleep(for: .seconds(MessageMotion.duration(of: effect)))
                if !Task.isCancelled { start = nil }
            }
    }

    @ViewBuilder private var content: some View {
        switch message.content {
        case .picture(let number): picture(number)
        case .typing, .text: words
        }
    }

    private var words: some View {
        ZStack(alignment: .leading) {
            if case .text(let text) = message.content {
                TimelineView(.animation(paused: start == nil)) { timeline in
                    Text(text)
                        .textRenderer(
                            LetterRenderer(effect: message.effect ?? .slam, time: start.map(timeline.date.timeIntervalSince) ?? 0))
                }
                .fixedSize(horizontal: false, vertical: true)
                .padding(.horizontal, 13)
                .padding(.vertical, 8)
                .transition(.blurReplace)
                .modifier(InvisibleInk(isInked: message.effect == .invisibleInk, isMine: message.isMine, isRevealed: $isRevealed))
            } else {
                TypingDots().padding(.horizontal, 14).padding(.vertical, 12).transition(.blurReplace)
            }
        }
        .font(.system(size: 14))
        .foregroundStyle(message.isMine ? AnyShapeStyle(.white) : AnyShapeStyle(.primary))
        .background {
            if message.isMine {
                GeometryReader { bubble in
                    LinearGradient(colors: MessageMotion.mine, startPoint: .top, endPoint: .bottom)
                        .frame(height: height)
                        .offset(y: -bubble.frame(in: .named("chat")).minY)
                        .padding(.horizontal, -8)
                }
            } else {
                Rectangle().fill(Color.primary.opacity(0.09)).padding(.horizontal, -8)
            }
        }
        .clipShape(BubbleShape(isMine: message.isMine, hasTail: hasTail))
        .contentShape(.rect)
    }

    private func picture(_ number: Int) -> some View {
        Color.clear
            .frame(width: 240, height: 160)
            .overlay {
                if store.zoomed != message.id {
                    Landscape(number: number)
                        .clipShape(.rect(cornerRadius: 16, style: .continuous))
                        .matchedGeometryEffect(id: message.id, in: pictures)
                        .transition(.identity)
                }
            }
            .contentShape(.rect)
            .onTapGesture { withAnimation(reduceMotion ? nil : MessageMotion.zoom) { store.zoomed = message.id } }
            .accessibilityElement()
            .accessibilityLabel("Picture of a lake at sunset")
            .accessibilityAddTraits([.isImage, .isButton])
    }

    @ViewBuilder private var badge: some View {
        if let reaction = message.reaction {
            Image(systemName: reaction.symbol)
                .font(.system(size: 11, weight: .bold))
                .foregroundStyle(reaction == .heart ? AnyShapeStyle(.pink) : AnyShapeStyle(.white))
                .frame(width: 26, height: 26)
                .background(Color(red: 0.42, green: 0.42, blue: 0.47), in: .circle)
                .overlay { Circle().strokeBorder(Color(nsColor: .textBackgroundColor), lineWidth: 2) }
                .offset(x: message.isMine ? -15 : 15, y: -15)
                .transition(.scale(scale: 0.1).combined(with: .opacity))
                .accessibilityLabel(reaction.title)
                .id(reaction)
        }
    }
}

/// Moves each letter on its own.
nonisolated private struct LetterRenderer: TextRenderer {
    let effect: MessageEffect
    let time: Double

    func draw(layout: Text.Layout, in context: inout GraphicsContext) {
        for (index, letter) in layout.flatMap({ $0 }).flatMap({ $0 }).enumerated() {
            let offset = MessageMotion.offset(of: index, effect: effect, time: time)
            var copy = context
            copy.translateBy(x: offset.width, y: offset.height)
            copy.draw(letter)
        }
    }
}

/// Three dots that take turns.
struct TypingDots: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        if reduceMotion { dots(active: nil) } else {
            PhaseAnimator([0, 1, 2]) { dots(active: $0) } animation: { _ in .easeInOut(duration: 0.34) }
        }
    }

    private func dots(active: Int?) -> some View {
        HStack(spacing: 5) {
            ForEach(0..<3) { index in
                Circle()
                    .frame(width: 8, height: 8)
                    .scaleEffect(index == active ? 1.2 : 0.95)
                    .opacity(index == active ? 0.75 : 0.32)
            }
        }
        .accessibilityElement()
        .accessibilityLabel("Typing")
    }
}

/// Hides what it is put on under glittering dust until the pointer is over it.
private struct InvisibleInk: ViewModifier {
    let isInked: Bool
    let isMine: Bool
    @Binding var isRevealed: Bool

    func body(content: Content) -> some View {
        if isInked {
            content
                .blur(radius: isRevealed ? 0 : 7)
                .opacity(isRevealed ? 1 : 0)
                .overlay {
                    TimelineView(.animation(paused: isRevealed)) { timeline in
                        let time = timeline.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 1000)
                        Canvas { Self.dust($0, $1, time) }
                            .foregroundStyle(isMine ? .white : .primary)
                    }
                    .opacity(isRevealed ? 0 : 1)
                    .scaleEffect(isRevealed ? 1.12 : 1)
                }
                .onHover { over in withAnimation(.easeOut(duration: over ? 0.35 : 0.8)) { isRevealed = over } }
                .accessibilityHint("Written in invisible ink")
        } else {
            content
        }
    }

    /// Grains that each live a second and a half, somewhere else every time.
    static func dust(_ context: GraphicsContext, _ size: CGSize, _ time: Double) {
        let count = Int(size.width * size.height / 11)
        for index in 0..<count {
            let clock = time / 1.5 + Double(index) * 0.618034
            let life = clock - clock.rounded(.down)
            var dice = Dice(seed: UInt64(index) &* 7919 &+ UInt64(clock))
            let x = dice.next(3...max(4, size.width - 3)) + life * dice.next(-5...5)
            let y = dice.next(3...max(4, size.height - 3)) + life * dice.next(-5...5)
            let radius = dice.next(0.45...0.95)
            var grain = context
            grain.opacity = sin(life * .pi) * 0.9
            grain.fill(
                Path(ellipseIn: CGRect(x: x - radius, y: y - radius, width: radius * 2, height: radius * 2)), with: .foreground)
        }
    }
}

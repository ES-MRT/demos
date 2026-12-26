import SwiftUI

/// The bubbles of a conversation over the field to answer in.
struct ConversationView: View {
    @Environment(MessageStore.self) private var store
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Namespace private var pictures
    @State private var position = ScrollPosition(edge: .bottom)
    @State private var height: CGFloat = 0

    private var messages: [Message] { store.current?.messages ?? [] }

    var body: some View {
        ScrollView {
            VStack(spacing: 0) {
                Text("Today").font(.caption.weight(.medium)).foregroundStyle(.secondary).padding(.bottom, 8)
                ForEach(Array(messages.enumerated()), id: \.element.id) { index, message in
                    row(message, at: index)
                }
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 16)
        }
        .coordinateSpace(.named("chat"))
        .scrollPosition($position)
        .defaultScrollAnchor(.bottom)
        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { height = $0 }
        .onChange(of: messages.count) { withAnimation(motion(MessageMotion.arrive)) { position.scrollTo(edge: .bottom) } }
        .background {
            // A click beside the reactions closes them.
            Color.clear.contentShape(.rect).onTapGesture { withAnimation(motion(MessageMotion.pop)) { store.reacting = nil } }
        }
        .safeAreaBar(edge: .bottom) { Composer() }
        .overlay {
            if let (effect, play) = store.screenEffect, !reduceMotion {
                ScreenEffectView(effect: effect) { store.endScreenEffect(play) }.id(play).ignoresSafeArea(edges: .vertical)
            }
        }
        .overlay { zoomedPicture }
        .onEscape(isEnabled: store.zoomed != nil || store.reacting != nil) {
            withAnimation(motion(MessageMotion.zoom)) {
                store.zoomed = nil
                store.reacting = nil
            }
        }
    }

    private func closePicture() { withAnimation(motion(MessageMotion.zoom)) { store.zoomed = nil } }

    private func motion(_ animation: Animation) -> Animation? { reduceMotion ? nil : animation }

    private func row(_ message: Message, at index: Int) -> some View {
        let isLast = index == messages.count - 1 || messages[index + 1].isMine != message.isMine
        let isFirst = index == 0 || messages[index - 1].isMine != message.isMine
        let distance = messages.firstIndex { $0.id == store.slam.id }.map { abs($0 - index) } ?? 0
        let isReacting = store.reacting == message.id
        return VStack(alignment: message.isMine ? .trailing : .leading, spacing: 3) {
            BubbleView(message: message, hasTail: isLast, height: height, pictures: pictures)
                .overlay(alignment: message.isMine ? .topTrailing : .topLeading) {
                    if isReacting { ReactionPicker(message: message).offset(y: -50) }
                }
                .onTapGesture(count: 2) { withAnimation(motion(MessageMotion.pop)) { store.reacting = message.id } }
                .contextMenu { menu(for: message) }
                .frame(maxWidth: 420, alignment: message.isMine ? .trailing : .leading)
            if message.effect != nil, message.content != .typing {
                Button("Replay", systemImage: "arrow.counterclockwise") { store.play(message.id) }
                    .buttonStyle(.plain)
                    .font(.caption2.weight(.medium))
                    .foregroundStyle(.tint)
            }
            if message.isMine, let receipt = store.current?.receipt, message.id == messages.last(where: { $0.content != .typing })?.id {
                Text(receipt.rawValue)
                    .font(.caption2.weight(.medium))
                    .foregroundStyle(.secondary)
                    .id(receipt)
                    .transition(.blurReplace)
            }
        }
        .padding(message.isMine ? .leading : .trailing, 60)
        .frame(maxWidth: .infinity, alignment: message.isMine ? .trailing : .leading)
        .padding(.top, (isFirst ? 10 : 2) + (message.reaction == nil ? 0 : 14))
        .opacity(store.reacting == nil || isReacting ? 1 : 0.3)
        .zIndex(isReacting ? 1 : 0)
        .keyframeAnimator(initialValue: MessageMotion.Pose(), trigger: reduceMotion || distance == 0 ? 0 : store.slam.count) {
            $0.offset(y: $1.y)
        } keyframes: { _ in
            MessageMotion.recoil(distance: distance)
        }
        .transition(reduceMotion ? AnyTransition.opacity : AnyTransition(ArrivalTransition(isMine: message.isMine)))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(message.isMine ? "You" : store.selection)
    }

    @ViewBuilder private func menu(for message: Message) -> some View {
        ForEach(Reaction.allCases) { reaction in
            Button(reaction.title, systemImage: reaction.symbol) { store.react(reaction, to: message.id) }
        }
    }

    @ViewBuilder private var zoomedPicture: some View {
        if let id = store.zoomed, case .picture(let number)? = messages.first(where: { $0.id == id })?.content {
            // Two views, so that only the dark one fades.
            Rectangle().fill(.black.opacity(0.82)).ignoresSafeArea(edges: .vertical).transition(.opacity)
                .onTapGesture { closePicture() }
                .accessibilityHidden(true)
            Landscape(number: number)
                .clipShape(.rect(cornerRadius: 16, style: .continuous))
                .matchedGeometryEffect(id: id, in: pictures)
                .aspectRatio(1.5, contentMode: .fit)
                .padding(36)
                .transition(.identity)
                .onTapGesture { closePicture() }
                .accessibilityElement()
                .accessibilityLabel("Close Picture")
                .accessibilityAddTraits(.isButton)
        }
    }
}

/// Your bubble comes up from the field, the other one grows out of its corner.
private struct ArrivalTransition: Transition {
    let isMine: Bool

    func body(content: Content, phase: TransitionPhase) -> some View {
        content
            .scaleEffect(phase.isIdentity ? 1 : isMine ? 0.75 : 0.3, anchor: isMine ? .bottomTrailing : .bottomLeading)
            .offset(y: phase.isIdentity ? 0 : isMine ? 54 : 8)
            .opacity(phase.isIdentity ? 1 : 0)
    }
}

/// Six reactions on glass that pop up one after the other.
private struct ReactionPicker: View {
    let message: Message
    @Environment(MessageStore.self) private var store

    var body: some View {
        HStack(spacing: 2) {
            ForEach(Array(Reaction.allCases.enumerated()), id: \.element) { index, reaction in
                ReactionButton(reaction: reaction, isChosen: message.reaction == reaction, delay: Double(index) * 0.035) {
                    store.react(reaction, to: message.id)
                }
            }
        }
        .padding(5)
        .fixedSize()
        .glassEffect(.regular, in: .capsule)
        .transition(.scale(scale: 0.4, anchor: message.isMine ? .bottomTrailing : .bottomLeading).combined(with: .opacity))
    }
}

private struct ReactionButton: View {
    let reaction: Reaction
    let isChosen: Bool
    let delay: Double
    let action: () -> Void
    @State private var isShown = false
    @State private var isHovered = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        Button(action: action) {
            Image(systemName: reaction.symbol)
                .font(.system(size: 15, weight: .semibold))
                .foregroundStyle(isChosen ? AnyShapeStyle(.white) : reaction == .heart ? AnyShapeStyle(.pink) : AnyShapeStyle(.primary))
                .frame(width: 32, height: 32)
                .background(isChosen ? AnyShapeStyle(.tint) : AnyShapeStyle(.clear), in: .circle)
                .contentShape(.circle)
                .scaleEffect(isHovered && !reduceMotion ? 1.25 : 1)
        }
        .buttonStyle(.plain)
        .help(reaction.title)
        .accessibilityLabel(reaction.title)
        .scaleEffect(isShown || reduceMotion ? 1 : 0.2)
        .opacity(isShown || reduceMotion ? 1 : 0)
        .onHover { over in withAnimation(.snappy(duration: 0.2)) { isHovered = over } }
        .onAppear { withAnimation(MessageMotion.pop.delay(delay)) { isShown = true } }
    }
}

private struct Composer: View {
    @Environment(MessageStore.self) private var store
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var draft = ""
    @FocusState private var isFocused: Bool

    private var isEmpty: Bool { draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }

    var body: some View {
        HStack(alignment: .bottom, spacing: 8) {
            Button { store.sendPicture() } label: {
                Image(systemName: "photo").font(.system(size: 14, weight: .medium)).frame(width: 34, height: 34).contentShape(.circle)
            }
            .buttonStyle(.plain)
            .glassEffect(.regular.interactive(), in: .circle)
            .help("Send a Picture")
            .accessibilityLabel("Send a Picture")
            HStack(alignment: .bottom, spacing: 4) {
                TextField("Message", text: $draft, axis: .vertical)
                    .textFieldStyle(.plain)
                    .font(.system(size: 14))
                    .lineLimit(1...5)
                    .focused($isFocused)
                    .onSubmit { send() }
                    .padding(.vertical, 8.5)
                    .padding(.leading, 14)
                if !isEmpty {
                    Button { send() } label: {
                        Image(systemName: "arrow.up")
                            .font(.system(size: 13, weight: .bold))
                            .foregroundStyle(.white)
                            .frame(width: 26, height: 26)
                            .background(.tint, in: .circle)
                    }
                    .buttonStyle(.plain)
                    .padding(4)
                    .transition(.scale(scale: 0.2).combined(with: .opacity))
                    .help("Send")
                    .accessibilityLabel("Send")
                }
            }
            .glassEffect(.regular, in: .rect(cornerRadius: 17, style: .continuous))
            .animation(reduceMotion ? nil : MessageMotion.pop, value: isEmpty)
            effects
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .onAppear { isFocused = true }
    }

    private var effects: some View {
        Menu {
            section("Bubble", MessageEffect.bubble)
            section("Text", MessageEffect.text)
            section("Screen", MessageEffect.screen)
        } label: {
            Image(systemName: "sparkles").font(.system(size: 14, weight: .medium)).frame(width: 34, height: 34).contentShape(.circle)
        }
        .menuStyle(.button)
        .buttonStyle(.plain)
        .menuIndicator(.hidden)
        .glassEffect(.regular.interactive(), in: .circle)
        .help("Send With Effect")
        .accessibilityLabel("Send With Effect")
    }

    private func section(_ title: String, _ effects: [MessageEffect]) -> some View {
        Section(title) {
            ForEach(effects) { effect in Button(effect.title) { send(effect) } }
        }
    }

    private func send(_ effect: MessageEffect? = nil) {
        store.send(isEmpty ? effect?.sample ?? "" : draft, effect: effect)
        draft = ""
    }
}

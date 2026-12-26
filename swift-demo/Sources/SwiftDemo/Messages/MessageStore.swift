import SwiftUI

/// How a message arrives. Bubble effects move the bubble, text effects its letters and screen effects fill the window.
nonisolated enum MessageEffect: String, CaseIterable, Identifiable {
    case slam, loud, gentle, invisibleInk
    case ripple, shake, jitter
    case balloons, confetti, fireworks

    static let bubble: [Self] = [.slam, .loud, .gentle, .invisibleInk]
    static let text: [Self] = [.ripple, .shake, .jitter]
    static let screen: [Self] = [.balloons, .confetti, .fireworks]

    var id: Self { self }
    var title: String { self == .invisibleInk ? "Invisible Ink" : rawValue.capitalized }

    /// Sent when the field is empty.
    var sample: String {
        switch self {
        case .slam: "Nailed it!"
        case .loud: "WE ARE GOING!"
        case .gentle: "Sleep well."
        case .invisibleInk: "The key is under the blue pot."
        case .ripple: "The lake was so calm today."
        case .shake: "It is minus nine degrees here."
        case .jitter: "Four coffees and counting."
        case .balloons: "Happy birthday, Mara!"
        case .confetti: "Congratulations on the new boat!"
        case .fireworks: "Happy new year!"
        }
    }

    /// Some words bring their own effect.
    static func automatic(for text: String) -> Self? {
        let words: [(String, Self)] = [
            ("happy birthday", .balloons), ("congratulations", .confetti), ("happy new year", .fireworks),
        ]
        return words.first { text.localizedCaseInsensitiveContains($0.0) }?.1
    }
}

enum Reaction: String, CaseIterable, Identifiable {
    case heart, like, dislike, laugh, stress, question

    var id: Self { self }
    var title: String { self == .stress ? "Emphasis" : rawValue.capitalized }

    var symbol: String {
        switch self {
        case .heart: "heart.fill"
        case .like: "hand.thumbsup.fill"
        case .dislike: "hand.thumbsdown.fill"
        case .laugh: "face.smiling.inverse"
        case .stress: "exclamationmark.2"
        case .question: "questionmark"
        }
    }
}

struct Message: Identifiable, Equatable {
    enum Content: Equatable {
        /// The other person is typing. The same bubble then takes the text.
        case typing
        case text(String)
        /// A landscape drawn from this number.
        case picture(Int)
    }

    let id: Int
    var content: Content
    let isMine: Bool
    var effect: MessageEffect?
    var reaction: Reaction?
    /// Grows each time the effect plays.
    var plays = 0

    var summary: String {
        switch content {
        case .typing: "…"
        case .text(let text): text
        case .picture: "Picture"
        }
    }
}

struct Conversation: Identifiable {
    enum Receipt: String { case delivered = "Delivered", read = "Read" }

    /// What the other person does after a message of yours.
    struct Reply {
        let text: String
        var reaction: Reaction?
        var effect: MessageEffect?
    }

    let name: String
    var time: String
    var messages: [Message]
    var replies: [Reply]
    var unread = 0
    /// Shown under the last message, if it is yours.
    var receipt: Receipt?

    var id: String { name }
    var isTyping: Bool { messages.last?.content == .typing }
    var summary: String { messages.last { $0.content != .typing }?.summary ?? "" }
}

/// Everything happens in memory: nothing is sent and nothing is kept.
@Observable final class MessageStore {
    private(set) var conversations: [Conversation]
    var selection: String {
        didSet { mark(selection) { $0.unread = 0 } }
    }
    /// The message whose reactions are open.
    var reacting: Int?
    /// The picture that fills the window.
    var zoomed: Int?
    /// The screen effect that plays, with a number that changes each time.
    private(set) var screenEffect: (effect: MessageEffect, play: Int)?
    /// The last bubble that slammed down, which pushes the others away, and how many did.
    private(set) var slam = (id: 0, count: 0)
    private var lastID: Int
    /// Seconds in tests are shorter.
    private let pace: Double

    init(pace: Double = 1) {
        self.pace = pace
        conversations = Self.samples()
        selection = "Mara Okafor"
        lastID = 1000
    }

    var current: Conversation? { conversations.first { $0.id == selection } }

    func send(_ text: String, effect: MessageEffect? = nil) {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return }
        send(.text(text), effect: effect ?? .automatic(for: text))
    }

    func sendPicture() { send(.picture(lastID % 5 + 1), effect: nil) }

    private func send(_ content: Message.Content, effect: MessageEffect?) {
        let name = selection
        withAnimation(MessageMotion.arrive) {
            add(content, isMine: true, effect: effect, to: name)
            move(name, toTopAt: "Now")
        }
        let id = lastID
        Task {
            // The bubble has to be there before it can play.
            await wait(0.02)
            play(id)
            await answer(in: name)
        }
    }

    /// Delivered, read, a reaction perhaps, three dots, and a text that takes their place.
    private func answer(in name: String) async {
        await wait(0.6)
        withAnimation(MessageMotion.settle) { mark(name) { $0.receipt = .delivered } }
        await wait(0.8)
        guard let index = conversations.firstIndex(where: { $0.id == name }), !conversations[index].replies.isEmpty else { return }
        // The answers go round.
        let reply = conversations[index].replies.removeFirst()
        conversations[index].replies.append(reply)
        withAnimation(MessageMotion.settle) { mark(name) { $0.receipt = .read } }
        if let reaction = reply.reaction,
            let mine = conversations[index].messages.last(where: \.isMine)?.id {
            await wait(0.5)
            react(reaction, to: mine, in: name)
        }
        await wait(0.7)
        await receive(reply, in: name)
    }

    private func receive(_ reply: Conversation.Reply, in name: String) async {
        // Two of your messages in a row get their answers one after the other.
        while conversations.first(where: { $0.id == name })?.isTyping == true { await wait(0.3) }
        withAnimation(MessageMotion.arrive) { add(.typing, isMine: false, effect: nil, to: name) }
        guard let id = conversations.first(where: { $0.id == name })?.messages.last?.id else { return }
        await wait(0.9 + Double(reply.text.count) * 0.03)
        withAnimation(MessageMotion.morph) {
            change(id, in: name) {
                $0.content = .text(reply.text)
                $0.effect = reply.effect ?? .automatic(for: reply.text)
            }
            move(name, toTopAt: "Now")
            if name != selection { mark(name) { $0.unread += 1 } }
        }
        if name == selection { play(id) }
    }

    /// Someone else writes while you look at this conversation.
    func interrupt() async {
        await wait(2.5)
        guard selection != "Jonas Berg" else { return }
        await receive(.init(text: "The ferry is back in service!"), in: "Jonas Berg")
    }

    func react(_ reaction: Reaction, to id: Int, in name: String? = nil) {
        withAnimation(MessageMotion.pop) {
            change(id, in: name ?? selection) { $0.reaction = $0.reaction == reaction ? nil : reaction }
            reacting = nil
        }
    }

    /// Starts the effect of a message, or plays it again.
    func play(_ id: Int) {
        guard let effect = current?.messages.first(where: { $0.id == id })?.effect else { return }
        change(id, in: selection) { $0.plays += 1 }
        if effect == .slam { slam = (id, slam.count + 1) }
        if MessageEffect.screen.contains(effect) { screenEffect = (effect, (screenEffect?.play ?? 0) + 1) }
    }

    func endScreenEffect(_ play: Int) {
        if screenEffect?.play == play { screenEffect = nil }
    }

    private func add(_ content: Message.Content, isMine: Bool, effect: MessageEffect?, to name: String) {
        lastID += 1
        let id = lastID
        mark(name) {
            $0.messages.append(Message(id: id, content: content, isMine: isMine, effect: effect))
            if isMine { $0.receipt = nil }
        }
    }

    private func move(_ name: String, toTopAt time: String) {
        guard let index = conversations.firstIndex(where: { $0.id == name }) else { return }
        var conversation = conversations.remove(at: index)
        conversation.time = time
        conversations.insert(conversation, at: 0)
    }

    private func mark(_ name: String, _ change: (inout Conversation) -> Void) {
        guard let index = conversations.firstIndex(where: { $0.id == name }) else { return }
        change(&conversations[index])
    }

    private func change(_ id: Int, in name: String, _ change: (inout Message) -> Void) {
        mark(name) { conversation in
            guard let index = conversation.messages.firstIndex(where: { $0.id == id }) else { return }
            change(&conversation.messages[index])
        }
    }

    private func wait(_ seconds: Double) async { try? await Task.sleep(for: .seconds(seconds * pace)) }
}

extension MessageStore {
    private static func samples() -> [Conversation] {
        var id = 0
        func says(_ text: String, mine: Bool = false, _ reaction: Reaction? = nil) -> Message {
            id += 1
            return Message(id: id, content: .text(text), isMine: mine, reaction: reaction)
        }
        func shows(_ picture: Int, mine: Bool = false) -> Message {
            id += 1
            return Message(id: id, content: .picture(picture), isMine: mine)
        }
        return [
            Conversation(
                name: "Mara Okafor", time: "9:41",
                messages: [
                    says("Are you still awake?"),
                    says("Barely. Why?", mine: true),
                    says("Look at what the lake is doing."),
                    shows(5),
                    says("Oh wow.", mine: true),
                    says("I am putting my boots on.", mine: true, .heart),
                    says("Bring the small boat. And something warm to drink."),
                ],
                replies: [
                    .init(text: "Perfect. I will be at the pier in ten minutes.", reaction: .like),
                    .init(text: "Ha! You always say that."),
                    .init(text: "Congratulations, you just talked me into it.", reaction: .laugh),
                    .init(text: "Now I am wide awake.", effect: .shake),
                    .init(text: "Do not forget the lamp this time!", effect: .slam),
                ]),
            Conversation(
                name: "Jonas Berg", time: "8:15",
                messages: [
                    says("No ferry until noon, they say."),
                    says("Then we walk around the bay.", mine: true),
                    says("Eleven kilometres. Deal."),
                ],
                replies: [
                    .init(text: "I will pack bread and cheese.", reaction: .like),
                    .init(text: "Weather looks fine until four."),
                ]),
            Conversation(
                name: "Quinn Dahl", time: "Yesterday",
                messages: [
                    says("Did the glue hold?"),
                    says("It held. The chair did not.", mine: true, .laugh),
                    says("One thing at a time."),
                ],
                replies: [
                    .init(text: "I still have clamps if you need them."),
                    .init(text: "Send me a picture when it stands."),
                ]),
            Conversation(
                name: "Ines Lindgren", time: "Yesterday",
                messages: [
                    says("Choir moves to Thursday, half past six."),
                    says("Thursday works for me.", mine: true),
                ],
                replies: [.init(text: "See you there. Bring your folder!", reaction: .heart)]),
            Conversation(
                name: "Hugo Castillo", time: "Sunday",
                messages: [
                    says("Your plant is alive. I checked twice."),
                    shows(3),
                    says("You are a hero.", mine: true),
                ],
                replies: [.init(text: "It has a new leaf. I named it Otto.", reaction: .heart)]),
        ]
    }
}

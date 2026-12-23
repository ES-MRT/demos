import SwiftUI
import Testing

@testable import SwiftDemo

@Test func aTextIsReadAndAnswered() async throws {
    let store = MessageStore(pace: 0.001)
    let count = try #require(store.current).messages.count
    store.send("  ")
    #expect(store.current?.messages.count == count)
    store.send("Hello", effect: .slam)
    #expect(store.current?.messages.last?.isMine == true)
    for _ in 0..<200 where store.current?.messages.last?.isMine != false || store.current?.isTyping != false {
        try await Task.sleep(for: .milliseconds(5))
    }
    #expect(store.current?.receipt == .read)
    #expect(store.current?.messages.dropLast().last?.plays == 1)
    #expect(store.slam.count == 1)
    #expect(store.current?.messages.last?.content == .text("Perfect. I will be at the pier in ten minutes."))
    // The answer brought a reaction to what you sent.
    #expect(store.current?.messages.dropLast().last?.reaction == .like)
}

@Test func aMessageElsewhereComesToTheTopUnread() async throws {
    let store = MessageStore(pace: 0.001)
    await store.interrupt()
    #expect(store.conversations.first?.name == "Jonas Berg")
    #expect(store.conversations.first?.unread == 1)
    store.selection = "Jonas Berg"
    #expect(store.conversations.first?.unread == 0)
}

@Test func wordsBringTheirEffect() {
    #expect(MessageEffect.automatic(for: "CONGRATULATIONS to you both") == .confetti)
    #expect(MessageEffect.automatic(for: "Hello") == nil)
}

@Test func lettersComeBackToTheirPlace() {
    for effect in MessageEffect.text {
        #expect(MessageMotion.offset(of: 3, effect: effect, time: 0) == .zero)
        #expect(MessageMotion.offset(of: 3, effect: effect, time: 0.5) != .zero)
        #expect(MessageMotion.offset(of: 3, effect: effect, time: MessageMotion.duration(of: effect)) == .zero)
    }
}

/// Numbers for the same test in BK-Demo, which has keyframes of its own.
@Test(arguments: [MessageEffect.slam, .loud, .gentle]) func keyframesEndAtRest(effect: MessageEffect) {
    let timeline = KeyframeTimeline(initialValue: MessageMotion.Pose()) { MessageMotion.keyframes(for: effect, isMine: true) }
    for step in 0...10 {
        let pose = timeline.value(time: timeline.duration * Double(step) / 10)
        print("\(effect) \(timeline.duration * Double(step) / 10) \(pose.scale) \(pose.degrees) \(pose.opacity)")
    }
    let end = timeline.value(time: timeline.duration)
    #expect(abs(end.scale - 1) < 0.01 && abs(end.degrees) < 0.2 && end.opacity == 1)
}

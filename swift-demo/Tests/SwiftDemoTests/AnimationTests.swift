import Foundation
import Testing

@testable import SwiftDemo

private func isClose(_ a: Double, _ b: Double) -> Bool { abs(a - b) < 0.0001 }

@Test func easingsMatchTheirReferenceValues() {
    #expect(isClose(Easing.shaped(.quadratic, .easeIn).value(at: 0.3), 0.09))
    #expect(isClose(Easing.shaped(.cubic, .easeOut).value(at: 0.5), 0.875))
    #expect(isClose(Easing.shaped(.back, .easeIn).value(at: 0.5), -0.0876975))
    #expect(isClose(Easing.shaped(.bounce, .easeOut).value(at: 0.5), 0.765625))
    #expect(isClose(Easing.shaped(.elastic, .easeOut).value(at: 0.5), 1.015625))
    for family in Easing.Family.allCases {
        #expect(isClose(Easing.shaped(family, .easeInOut).value(at: 0.5), 0.5))
        // No jump at either end; exponential starts at 1/1024 by definition.
        for direction in Easing.Direction.allCases {
            #expect(abs(Easing.shaped(family, direction).value(at: 0.000001)) < 0.002)
            #expect(abs(Easing.shaped(family, direction).value(at: 0.999999) - 1) < 0.002)
        }
    }
}

@Test func repetitionsReverseAndAlternate() {
    var timed = TimedSettings(easing: .linear, milliseconds: 1000, repeatCount: 2)
    #expect(timed.totalDuration == 2 && timed.endValue == 1 && isClose(timed.value(at: 1.25), 0.25))
    timed.alternate = true
    #expect(timed.endValue == 0 && isClose(timed.value(at: 1.25), 0.75))
    timed.reverse = true
    #expect(timed.endValue == 1 && isClose(timed.value(at: 0.25), 0.75))
    timed.alternate = false
    #expect(timed.endValue == 0)
    timed.repeatCount = 0
    #expect(timed.totalDuration == .infinity)
}

@Test func springEndsWhenItShould() {
    var spring = SpringSettings()
    #expect(abs(spring.value(at: spring.totalDuration) - 1) <= spring.epsilon)
    spring.clamp = true
    #expect(abs(spring.value(at: spring.totalDuration) - 1) < 0.02 && spring.totalDuration < 0.3)
    spring.damping = 0
    #expect(spring.totalDuration == .infinity)
    #expect(SpringSettings(mass: 0).value(at: 0.1).isFinite)
    #expect(SpringSettings(stiffness: 0).totalDuration == .infinity)
}

@Test func playerResumesAndRestarts() {
    let start = Date(timeIntervalSince1970: 0)
    var player = AnimationPlayer()
    player.play(at: start)
    player.pause(at: start + 1)
    #expect(player.phase == .paused && player.elapsed(at: start + 9) == 1)
    player.play(at: start + 10)
    #expect(player.elapsed(at: start + 11) == 2)
    player.finish()
    player.play(at: start + 20)
    #expect(player.elapsed(at: start + 21) == 1)
}

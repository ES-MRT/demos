import SwiftUI

/// The curves of the Messages window and the paths that depend on nothing but time.
nonisolated enum MessageMotion {
    /// A new bubble, and the others that make room for it.
    static let arrive = Animation.spring(duration: 0.5, bounce: 0.24)
    /// Three dots that become a text.
    static let morph = Animation.spring(duration: 0.42, bounce: 0.3)
    /// Reactions.
    static let pop = Animation.spring(duration: 0.38, bounce: 0.45)
    /// A picture that fills the window.
    static let zoom = Animation.spring(duration: 0.5, bounce: 0.16)
    static let settle = Animation.smooth(duration: 0.3)

    /// How a bubble is held for a moment.
    struct Pose: Equatable {
        var scale = 1.0
        var x = 0.0
        var y = 0.0
        var degrees = 0.0
        var opacity = 1.0
    }

    /// The keyframes of the bubble that carries an effect.
    @KeyframesBuilder<Pose> static func keyframes(for effect: MessageEffect?, isMine: Bool) -> some Keyframes<Pose> {
        let side = isMine ? 1.0 : -1.0
        KeyframeTrack(\.scale) {
            switch effect {
            case .slam:
                MoveKeyframe(3.2)
                LinearKeyframe(0.94, duration: 0.24, timingCurve: .easeIn)
                SpringKeyframe(1, duration: 0.5, spring: .init(duration: 0.3, bounce: 0.4))
            case .loud:
                MoveKeyframe(0.4)
                SpringKeyframe(1.9, duration: 0.42, spring: .init(duration: 0.4, bounce: 0.35))
                LinearKeyframe(1.9, duration: 0.5)
                SpringKeyframe(1, duration: 0.6, spring: .init(duration: 0.45, bounce: 0.2))
            case .gentle:
                MoveKeyframe(0.45)
                LinearKeyframe(0.5, duration: 0.7, timingCurve: .easeInOut)
                LinearKeyframe(1, duration: 1.1, timingCurve: .easeInOut)
            default:
                LinearKeyframe(1, duration: 0.01)
            }
        }
        KeyframeTrack(\.degrees) {
            switch effect {
            case .slam:
                MoveKeyframe(-9 * side)
                LinearKeyframe(2 * side, duration: 0.24, timingCurve: .easeIn)
                SpringKeyframe(0, duration: 0.5, spring: .init(duration: 0.3, bounce: 0.5))
            case .loud:
                LinearKeyframe(0, duration: 0.42)
                for turn in 0..<6 { LinearKeyframe(turn.isMultiple(of: 2) ? 2.5 : -2.5, duration: 0.08) }
                LinearKeyframe(0, duration: 0.06)
            default:
                LinearKeyframe(0, duration: 0.01)
            }
        }
        KeyframeTrack(\.opacity) {
            switch effect {
            case .slam:
                MoveKeyframe(0)
                LinearKeyframe(1, duration: 0.18)
            case .gentle:
                MoveKeyframe(0.2)
                LinearKeyframe(1, duration: 0.9, timingCurve: .easeInOut)
            default:
                LinearKeyframe(1, duration: 0.01)
            }
        }
    }

    /// The keyframes of a bubble that a slam pushes away, `distance` bubbles from it.
    @KeyframesBuilder<Pose> static func recoil(distance: Int) -> some Keyframes<Pose> {
        let strength = 16 / (1 + Double(distance) * 0.35)
        KeyframeTrack(\.y) {
            LinearKeyframe(0, duration: 0.22 + Double(distance) * 0.025)
            LinearKeyframe(-strength, duration: 0.09, timingCurve: .easeOut)
            SpringKeyframe(0, duration: 0.7, spring: .init(duration: 0.4, bounce: 0.45))
        }
    }

    // MARK: Letters

    static func duration(of effect: MessageEffect) -> Double {
        switch effect {
        case .ripple: 2.4
        case .shake: 1.6
        case .jitter: 2.2
        case .balloons: 6
        case .confetti: 5
        case .fireworks: 5.5
        default: 1.8
        }
    }

    /// How far a letter is from its place, `time` seconds after the start.
    static func offset(of index: Int, effect: MessageEffect, time: Double) -> CGSize {
        let left = duration(of: effect) - time
        guard time > 0, left > 0 else { return .zero }
        switch effect {
        case .ripple:
            let step = (time - Double(index) * 0.035) / 0.6
            guard step > 0, step < 2 else { return .zero }
            return CGSize(width: 0, height: -7 * sin(step * .pi) * (step > 1 ? 0.35 : 1))
        case .shake:
            let fade = min(1, left / 0.5)
            return CGSize(width: 2.6 * fade * sin(time * 52 + Double(index / 4) * 0.4), height: 0)
        case .jitter:
            let fade = min(1, left / 0.4)
            let frame = UInt64(time * 24)
            var dice = Dice(seed: UInt64(index) &* 977 &+ frame &* 131)
            return CGSize(width: dice.next(-1.5...1.5) * fade, height: dice.next(-1.5...1.5) * fade)
        default: return .zero
        }
    }

    /// The bubble of what you send goes from violet at the top of the window to blue at the bottom.
    static let mine = [Color(red: 0.46, green: 0.32, blue: 0.95), Color(red: 0.08, green: 0.45, blue: 0.98)]
}

/// Numbers that look random and are the same in every run (SplitMix64).
nonisolated struct Dice {
    private var state: UInt64

    init(seed: UInt64) { state = seed }

    mutating func next() -> UInt64 {
        state &+= 0x9E37_79B9_7F4A_7C15
        var mixed = state
        mixed = (mixed ^ (mixed >> 30)) &* 0xBF58_476D_1CE4_E5B9
        mixed = (mixed ^ (mixed >> 27)) &* 0x94D0_49BB_1331_11EB
        return mixed ^ (mixed >> 31)
    }

    mutating func next(_ range: ClosedRange<Double>) -> Double {
        range.lowerBound + (range.upperBound - range.lowerBound) * Double(next() >> 11) / Double(1 << 53)
    }
}

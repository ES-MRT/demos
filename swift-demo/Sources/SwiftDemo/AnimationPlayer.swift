import SwiftUI

/// The clock behind the Animations page: it knows how long a sample has run, not what it looks like.
struct AnimationPlayer {
    enum Phase: String { case idle, playing, paused, finished }

    private(set) var phase = Phase.idle
    private var elapsed: TimeInterval = 0
    private(set) var started = Date.distantPast

    func elapsed(at date: Date) -> TimeInterval {
        phase == .playing ? elapsed + max(0, date.timeIntervalSince(started)) : elapsed
    }

    /// Resumes when paused, otherwise plays from the start.
    mutating func play(at date: Date = .now) {
        if phase != .paused { elapsed = 0 }
        started = date
        phase = .playing
    }

    mutating func pause(at date: Date = .now) {
        elapsed = elapsed(at: date)
        phase = .paused
    }

    mutating func finish() { phase = .finished }
    mutating func reset() { self = AnimationPlayer() }
}

enum Easing: Hashable {
    enum Family: String, CaseIterable {
        case quadratic, cubic, quartic, quintic, sine, exponential, circular, elastic, back, bounce
    }

    enum Direction: String, CaseIterable {
        case easeIn = "Ease-In", easeOut = "Ease-Out", easeInOut = "Ease-In-Out"
    }

    case linear, ease, easeIn, easeOut, easeInOut
    case shaped(Family, Direction)

    static let cssCurves: [Easing] = [.ease, .easeIn, .easeOut, .easeInOut]

    var title: String {
        switch self {
        case .linear: "Linear"
        case .ease: "Ease"
        case .easeIn: "Ease-In"
        case .easeOut: "Ease-Out"
        case .easeInOut: "Ease-In-Out"
        case .shaped(let family, let direction): "\(direction.rawValue) (\(family.rawValue.capitalized))"
        }
    }

    func value(at progress: Double) -> Double {
        guard progress > 0, progress < 1 else { return progress <= 0 ? 0 : 1 }
        return switch self {
        case .linear: progress
        case .ease: Self.bezier(0.25, 0.1, 0.25, 1).value(at: progress)
        case .easeIn: UnitCurve.easeIn.value(at: progress)
        case .easeOut: UnitCurve.easeOut.value(at: progress)
        case .easeInOut: UnitCurve.easeInOut.value(at: progress)
        // The other directions are the ease-in half, turned around or played twice.
        case .shaped(let family, .easeIn): family.easeIn(progress)
        case .shaped(let family, .easeOut): 1 - family.easeIn(1 - progress)
        case .shaped(let family, .easeInOut):
            progress < 0.5
                ? family.easeIn(progress * 2, inOut: true) / 2
                : 1 - family.easeIn(2 - progress * 2, inOut: true) / 2
        }
    }

    fileprivate static func bezier(_ x1: Double, _ y1: Double, _ x2: Double, _ y2: Double) -> UnitCurve {
        .bezier(startControlPoint: UnitPoint(x: x1, y: y1), endControlPoint: UnitPoint(x: x2, y: y2))
    }
}

extension Easing.Family {
    /// `inOut` picks the softer constants that back and elastic use when they ease on both sides.
    fileprivate func easeIn(_ t: Double, inOut: Bool = false) -> Double {
        switch self {
        // With control points at thirds, a Bézier curve is exactly the polynomial.
        case .quadratic: return Easing.bezier(1 / 3, 0, 2 / 3, 1 / 3).value(at: t)
        case .cubic: return Easing.bezier(1 / 3, 0, 2 / 3, 0).value(at: t)
        case .back:
            let overshoot = inOut ? 1.70158 * 1.525 : 1.70158
            return Easing.bezier(1 / 3, 0, 2 / 3, -overshoot / 3).value(at: t)
        case .circular: return UnitCurve.circularEaseIn.value(at: t)
        case .quartic: return pow(t, 4)
        case .quintic: return pow(t, 5)
        case .sine: return 1 - cos(t * .pi / 2)
        case .exponential: return pow(2, 10 * (t - 1))
        case .elastic:
            let period = inOut ? 0.45 : 0.3
            return -pow(2, 10 * (t - 1)) * sin((t - 1 - period / 4) * 2 * .pi / period)
        case .bounce:
            let t = 1 - t
            let centre: Double
            let height: Double
            if t < 1 / 2.75 {
                (centre, height) = (0, 0)
            } else if t < 2 / 2.75 {
                (centre, height) = (1.5 / 2.75, 0.75)
            } else if t < 2.5 / 2.75 {
                (centre, height) = (2.25 / 2.75, 0.9375)
            } else {
                (centre, height) = (2.625 / 2.75, 0.984375)
            }
            return 1 - (7.5625 * (t - centre) * (t - centre) + height)
        }
    }
}

struct TimedSettings {
    var easing = Easing.shaped(.cubic, .easeInOut)
    var milliseconds = 500.0
    var repeatCount = 1.0
    var reverse = false
    var alternate = false

    var totalDuration: TimeInterval {
        repeatCount == 0 ? .infinity : milliseconds / 1000 * repeatCount
    }

    /// Where the last pass stops. An endless animation that is skipped counts as one pass.
    var endValue: Double { isReversed(pass: max(repeatCount - 1, 0)) ? 0 : 1 }

    func value(at elapsed: TimeInterval) -> Double {
        let passes = elapsed / (milliseconds / 1000)
        let pass = passes.rounded(.down)
        let progress = passes - pass
        return easing.value(at: isReversed(pass: pass) ? 1 - progress : progress)
    }

    private func isReversed(pass: Double) -> Bool {
        reverse != (alternate && !pass.truncatingRemainder(dividingBy: 2).isZero)
    }
}

struct SpringSettings {
    var velocity = 0.0
    var damping = 10.0
    var mass = 1.0
    var stiffness = 100.0
    var epsilon = 0.001
    var clamp = false

    private var spring: Spring {
        // A mass of 0 would divide by zero.
        Spring(mass: max(mass, 0.001), stiffness: stiffness, damping: damping, allowOverDamping: true)
    }

    func value(at elapsed: TimeInterval) -> Double {
        spring.value(target: 1.0, initialVelocity: velocity, time: elapsed)
    }

    var totalDuration: TimeInterval {
        guard damping > 0 else { return .infinity }
        let spring = spring
        var settled = spring.settlingDuration(target: 1.0, initialVelocity: velocity, epsilon: epsilon)
        // Spring reports 0 when it finds no end, for example without stiffness.
        if settled <= 0 || !settled.isFinite { settled = .infinity }
        guard clamp else { return settled }
        // shortcut: looks for the first arrival in the first minute only, solve for it if slower springs matter.
        return stride(from: 0.001, to: min(settled, 60), by: 0.001)
            .first { spring.value(target: 1.0, initialVelocity: velocity, time: $0) >= 1 } ?? settled
    }
}

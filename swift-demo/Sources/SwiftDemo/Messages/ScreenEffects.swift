import SwiftUI

/// Balloons, confetti or fireworks over the whole conversation. Every picture depends only on the time and the size.
struct ScreenEffectView: View {
    let effect: MessageEffect
    let end: () -> Void
    @State private var start = Date.now

    var body: some View {
        TimelineView(.animation) { timeline in
            let time = timeline.date.timeIntervalSince(start)
            Canvas { context, size in
                switch effect {
                case .balloons: Self.balloons(context, size, time)
                case .confetti: Self.confetti(context, size, time)
                case .fireworks: Self.fireworks(context, size, time)
                default: break
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
        .task {
            try? await Task.sleep(for: .seconds(MessageMotion.duration(of: effect)))
            if !Task.isCancelled { end() }
        }
    }

    static let colors: [Color] = [
        Color(red: 1, green: 0.27, blue: 0.36), Color(red: 1, green: 0.62, blue: 0.16),
        Color(red: 1, green: 0.82, blue: 0.24), Color(red: 0.22, green: 0.8, blue: 0.5),
        Color(red: 0.2, green: 0.6, blue: 1), Color(red: 0.62, green: 0.38, blue: 1),
    ]

    private static func balloons(_ context: GraphicsContext, _ size: CGSize, _ time: Double) {
        for index in 0..<20 {
            var dice = Dice(seed: UInt64(index) + 11)
            let across = dice.next(0.04...0.96), delay = dice.next(0...1.7), rise = dice.next(3...4)
            let radius = dice.next(24...42), phase = dice.next(0...6.28)
            let age = time - delay
            guard age > 0 else { continue }
            let x = across * size.width + sin(age * 1.7 + phase) * 13
            let y = size.height + radius * 1.2 - age / rise * (size.height + radius * 5)
            let color = colors[index % colors.count]
            var string = Path()
            string.move(to: CGPoint(x: x, y: y + radius * 1.18))
            string.addQuadCurve(
                to: CGPoint(x: x - sin(age * 1.7 + phase - 0.9) * 10, y: y + radius * 2.9),
                control: CGPoint(x: x + sin(age * 2.6 + phase) * 9, y: y + radius * 2))
            context.stroke(string, with: .color(.gray.opacity(0.55)), lineWidth: 1)
            var knot = Path()
            knot.move(to: CGPoint(x: x, y: y + radius * 1.1))
            knot.addLine(to: CGPoint(x: x - radius * 0.14, y: y + radius * 1.26))
            knot.addLine(to: CGPoint(x: x + radius * 0.14, y: y + radius * 1.26))
            knot.closeSubpath()
            context.fill(knot, with: .color(color))
            let body = Path(ellipseIn: CGRect(x: x - radius, y: y - radius * 1.14, width: radius * 2, height: radius * 2.28))
            context.fill(
                body,
                with: .radialGradient(
                    Gradient(stops: [
                        .init(color: color.mix(with: .white, by: 0.62), location: 0),
                        .init(color: color, location: 0.55),
                        .init(color: color.mix(with: .black, by: 0.22), location: 1),
                    ]),
                    center: CGPoint(x: x - radius * 0.36, y: y - radius * 0.5), startRadius: 0, endRadius: radius * 1.75))
        }
    }

    private static func confetti(_ context: GraphicsContext, _ size: CGSize, _ time: Double) {
        let fade = min(1, max(0, (MessageMotion.duration(of: .confetti) - time) / 0.8))
        for index in 0..<220 {
            var dice = Dice(seed: UInt64(index) + 501)
            let isLeft = index.isMultiple(of: 2)
            let age = time - dice.next(0...0.35)
            guard age > 0 else { continue }
            // Shot from the lower corners, slowed by the air, then it only falls.
            let sideways = dice.next(0.12...1.25) * size.width * (isLeft ? 1 : -1)
            let up = -dice.next(1.3...3.1) * size.height, fall = dice.next(90...170)
            let slowing = (1 - exp(-2.1 * age)) / 2.1
            let x = (isLeft ? 0 : size.width) + sideways * slowing + sin(age * dice.next(2...4)) * 9
            let y = size.height + fall * age + (up - fall) * slowing
            var piece = context
            piece.opacity = fade
            piece.translateBy(x: x, y: y)
            piece.rotate(by: .radians(dice.next(0...6.28) + age * dice.next(-3...3)))
            piece.scaleBy(x: 1, y: cos(age * dice.next(5...11) + dice.next(0...6.28)))
            piece.fill(
                Path(roundedRect: CGRect(x: -3.5, y: -5.5, width: 7, height: 11), cornerRadius: 1.5),
                with: .color(colors[index % colors.count]))
        }
    }

    private static func fireworks(_ context: GraphicsContext, _ size: CGSize, _ time: Double) {
        let left = MessageMotion.duration(of: .fireworks) - time
        let night = min(1, time / 0.35) * min(1, max(0, left / 0.6))
        context.fill(Path(CGRect(origin: .zero, size: size)), with: .color(.black.opacity(0.72 * night)))
        var light = context
        light.blendMode = .plusLighter
        for burst in 0..<7 {
            var dice = Dice(seed: UInt64(burst) + 77)
            let top = CGPoint(x: dice.next(0.14...0.86) * size.width, y: dice.next(0.16...0.46) * size.height)
            let age = time - 0.15 - Double(burst) * 0.58
            guard age > 0 else { continue }
            let color = colors[burst * 5 % colors.count]
            if age < 0.55 {
                // The rocket slows down on its way up.
                func height(_ age: Double) -> Double {
                    let step = 1 - max(0, age) / 0.55
                    return top.y + (size.height - top.y) * step * step
                }
                var trail = Path()
                trail.move(to: CGPoint(x: top.x, y: height(age - 0.09)))
                trail.addLine(to: CGPoint(x: top.x, y: height(age)))
                light.stroke(trail, with: .color(.white.opacity(0.8)), style: StrokeStyle(lineWidth: 2, lineCap: .round))
                continue
            }
            let life = age - 0.55
            guard life < 1.9 else { continue }
            let flash = max(0, 1 - life / 0.22)
            light.fill(
                Path(ellipseIn: CGRect(x: top.x - 90, y: top.y - 90, width: 180, height: 180)),
                with: .radialGradient(
                    Gradient(colors: [color.opacity(0.8 * flash), color.opacity(0)]), center: top, startRadius: 0, endRadius: 90))
            for spark in 0..<84 {
                let angle = Double(spark) * 2.399963, speed = dice.next(0.35...1) * min(size.width, size.height) * 0.95
                func place(_ life: Double) -> CGPoint {
                    let slowing = (1 - exp(-2.6 * max(0, life))) / 2.6
                    return CGPoint(
                        x: top.x + cos(angle) * speed * slowing,
                        y: top.y + sin(angle) * speed * slowing + 46 * life * life)
                }
                let fade = pow(1 - life / 1.9, 1.6)
                var streak = Path()
                streak.move(to: place(life - 0.07))
                streak.addLine(to: place(life))
                light.stroke(
                    streak, with: .color(color.mix(with: .white, by: spark.isMultiple(of: 5) ? 0.75 : 0.15).opacity(fade)),
                    style: StrokeStyle(lineWidth: 2.8, lineCap: .round))
            }
        }
    }
}

/// A small landscape, drawn from a number. It has no file and fits any size of 3 by 2.
struct Landscape: View {
    let number: Int

    private static let skies: [[Color]] = [
        [Color(red: 0.13, green: 0.12, blue: 0.34), Color(red: 0.72, green: 0.3, blue: 0.5), Color(red: 1, green: 0.72, blue: 0.42)],
        [Color(red: 0.2, green: 0.45, blue: 0.75), Color(red: 0.55, green: 0.78, blue: 0.9), Color(red: 1, green: 0.93, blue: 0.75)],
        [Color(red: 0.05, green: 0.22, blue: 0.3), Color(red: 0.16, green: 0.52, blue: 0.5), Color(red: 0.92, green: 0.86, blue: 0.55)],
        [Color(red: 0.3, green: 0.14, blue: 0.42), Color(red: 0.9, green: 0.42, blue: 0.5), Color(red: 1, green: 0.84, blue: 0.62)],
        [Color(red: 0.07, green: 0.1, blue: 0.26), Color(red: 0.2, green: 0.32, blue: 0.6), Color(red: 0.75, green: 0.7, blue: 0.86)],
    ]

    var body: some View {
        Canvas { context, size in
            let sky = Self.skies[number % Self.skies.count]
            var dice = Dice(seed: UInt64(number) + 31)
            let (width, height) = (size.width, size.height)
            let shore = height * 0.66
            context.fill(
                Path(CGRect(x: 0, y: 0, width: width, height: shore)),
                with: .linearGradient(Gradient(colors: sky), startPoint: .zero, endPoint: CGPoint(x: 0, y: shore)))
            let sun = CGPoint(x: width * dice.next(0.3...0.7), y: shore * 0.8), radius = height * 0.085
            context.fill(
                Path(CGRect(x: 0, y: 0, width: width, height: shore)),
                with: .radialGradient(
                    Gradient(colors: [.white.opacity(0.65), .white.opacity(0)]), center: sun, startRadius: 0, endRadius: height * 0.5))
            context.fill(
                Path(ellipseIn: CGRect(x: sun.x - radius, y: sun.y - radius, width: radius * 2, height: radius * 2)),
                with: .color(Color(red: 1, green: 0.97, blue: 0.88)))
            for layer in 0..<3 {
                let phase = dice.next(0...6.28), rise = height * (0.2 - Double(layer) * 0.05)
                var hill = Path()
                hill.move(to: CGPoint(x: 0, y: shore))
                for step in 0...60 {
                    let across = Double(step) / 60
                    let ridge = 0.55 + 0.3 * sin(across * 5 + phase) + 0.15 * sin(across * 13 + phase * 2)
                    hill.addLine(to: CGPoint(x: across * width, y: shore - rise * ridge))
                }
                hill.addLine(to: CGPoint(x: width, y: shore))
                hill.closeSubpath()
                context.fill(hill, with: .color(sky[0].mix(with: sky[1], by: 0.55 - Double(layer) * 0.25)))
            }
            context.fill(
                Path(CGRect(x: 0, y: shore, width: width, height: height - shore)),
                with: .linearGradient(
                    Gradient(colors: [sky[2].mix(with: sky[1], by: 0.45), sky[0]]),
                    startPoint: CGPoint(x: 0, y: shore), endPoint: CGPoint(x: 0, y: height)))
            for line in 0..<16 {
                let down = Double(line) / 16
                let half = width * (0.03 + 0.1 * down) * dice.next(0.4...1.2)
                let center = sun.x + dice.next(-0.02...0.02) * width
                context.fill(
                    Path(roundedRect: CGRect(x: center - half, y: shore + (height - shore) * down + height * 0.01, width: half * 2, height: height * 0.008), cornerRadius: height * 0.004),
                    with: .color(.white.opacity(0.6 * (1 - down))))
            }
        }
    }
}

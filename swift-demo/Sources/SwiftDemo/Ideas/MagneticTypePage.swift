import SwiftUI

struct MagneticTypePage: View {
    @State private var poster = Poster()
    @State private var text = "Come Closer"
    @State private var mode = Poster.Mode.swell
    @State private var pointer: CGPoint?
    /// The letter that keyboard and VoiceOver users have moved the pull to.
    @State private var spot: Int?
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        IdeaPage(
            page: .magneticType,
            elements: "Core Text variation axes, Canvas, TimelineView, TextField, Picker",
            steps: [
                "The system font is one variable font. Weight runs from 1 to 1000 and width from 30 to 150, and every value between has its own drawing.",
                "Web pages set font-variation-settings on each letter and let the browser draw and place it again. Here each letter is read from the font once, at fifteen corners of weight and width.",
                "Those fifteen outlines have the same points in the same order. A frame only mixes the points, which is also what a variable font does inside.",
                "The distance from the pointer to a letter becomes a number from 0 to 1 along a bell curve. That number pulls a spring, so letters overshoot a little and settle.",
                "Every row must stay exactly as wide as the poster. A short search finds the width that is left for the letters far away, so they squeeze together when one swells.",
                "Push and Pull use the same bell curve to move and slant the letters. With no pointer around, a wave takes its place.",
            ],
            sources: [
                IdeaSource(
                    title: "React Bits, Variable Proximity",
                    detail: "Distance to each letter, falloff curves, smoothing and an idle wave.",
                    url: "https://github.com/DavidHDev/react-bits/blob/main/src/content/TextAnimations/VariableProximity/VariableProximity.jsx"),
                IdeaSource(
                    title: "SuperHi, Reactive Type",
                    detail: "A lesson that turns distance into scale and weight with one exponential.",
                    url: "https://library.superhi.com/posts/how-to-make-reactive-type-as-seen-on-the-airbnb-cereal-site"),
                IdeaSource(
                    title: "Pixelambacht, Variable Hover Effects",
                    detail: "Why a changing width axis pushes the neighbours, and what to do about it.",
                    url: "https://pixelambacht.nl/2017/variable-hover-effects/"),
            ], isFullBleed: false
        ) {
            stage
        } controls: {
            TextField("Words", text: $text, prompt: Text("Your words"))
                .textFieldStyle(.roundedBorder)
                .frame(minWidth: 120, idealWidth: 200, maxWidth: 220)
                .onChange(of: text) { if text.count > 28 { text = String(text.prefix(28)) } }
            Picker("Effect", selection: $mode) {
                ForEach(Poster.Mode.allCases, id: \.self) { Text($0.title) }
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .fixedSize()
        }
    }

    private var stage: some View {
        TimelineView(.animation(minimumInterval: 1 / 60, paused: reduceMotion)) { timeline in
            Canvas { context, size in
                poster.set(text)
                let pull = spot.flatMap { poster.center(of: $0) } ?? pointer
                poster.step(to: timeline.date, size: size, pull: pull, mode: mode, still: reduceMotion)
                draw(in: context, size: size)
            }
        }
        .background { paper.ignoresSafeArea() }
        .contentShape(.rect)
        .onContinuousHover { phase in
            if case .active(let point) = phase {
                pointer = point
                spot = nil
            } else {
                pointer = nil
            }
        }
        .focusable()
        .focusEffectDisabled()
        .onMoveCommand { direction in
            switch direction {
            case .left, .up: move(-1)
            case .right, .down: move(1)
            @unknown default: break
            }
        }
        .onExitCommand { spot = nil }
        .accessibilityElement()
        .accessibilityLabel("Poster")
        .accessibilityValue(spot.flatMap { poster.name(of: $0) }.map { "\(text), \($0) is largest" } ?? text)
        .accessibilityAdjustableAction { move($0 == .increment ? 1 : -1) }
    }

    private func move(_ step: Int) {
        guard poster.count > 0 else { return }
        spot = spot.map { min(max($0 + step, 0), poster.count - 1) } ?? 0
    }

    private var isDark: Bool { scheme == .dark }
    // Both ends of a letter's colour stand out from the paper, so every mix of them does too.
    private var paper: Color { isDark ? Color(red: 0.07, green: 0.05, blue: 0.13) : Color(red: 1, green: 0.77, blue: 0.12) }
    private var ink: Color { isDark ? Color(red: 1, green: 0.33, blue: 0.2) : Color(red: 0.1, green: 0.05, blue: 0.07) }
    private var hot: Color { isDark ? Color(red: 1, green: 0.88, blue: 0.62) : Color(red: 0.84, green: 0.07, blue: 0.14) }

    private func draw(in context: GraphicsContext, size: CGSize) {
        // Letters that swell lie on top of the ones they lean on.
        for letter in poster.letters.sorted(by: { $0.heat.value < $1.heat.value }) {
            let heat = min(max(letter.heat.value, 0), 1)
            context.fill(letter.path, with: .color(ink.mix(with: hot, by: heat)))
        }
        guard let peak = poster.letters.max(by: { $0.heat.value < $1.heat.value }) else { return }
        // The settings of the largest letter, as on a type specimen.
        let label = Font.system(size: 12, weight: .semibold).monospacedDigit()
        let top = Poster.margin * 0.7
        func note(_ string: String, _ x: CGFloat, _ anchor: UnitPoint) {
            context.draw(
                Text(string).font(label).foregroundStyle(isDark ? hot : ink), at: CGPoint(x: x, y: top), anchor: anchor)
        }
        note("Weight \(Int(peak.weight))", Poster.margin, .leading)
        note(peak.master.name, size.width / 2, .center)
        note("Width \(Int(peak.width))", size.width - Poster.margin, .trailing)
    }
}

/// A letter's outline at the corners of the font's design space, in units of the font size.
/// The corners sit where the system font's axes bend, so mixing them is close to the font's own result.
struct LetterMaster {
    static let weights: [CGFloat] = [1, 400, 1000]
    static let widths: [CGFloat] = [30, 60, 100, 120, 150]
    static let capHeight = NSFont.systemFont(ofSize: 1000).capHeight / 1000

    let name: String
    private var kinds: [CGPathElementType] = []
    private var outlines: [[CGPoint]] = []
    private var advances: [CGFloat] = []

    /// Nil for a character the system font does not draw as a single glyph.
    init?(_ character: Character) {
        name = String(character)
        let units = Array(name.precomposedStringWithCanonicalMapping.utf16)
        for weight in Self.weights {
            for width in Self.widths {
                let font = Self.font(weight: weight, width: width)
                var glyphs = [CGGlyph](repeating: 0, count: units.count)
                guard units.count == 1, CTFontGetGlyphsForCharacters(font, units, &glyphs, 1) else { return nil }
                var advance = CGSize.zero
                CTFontGetAdvancesForGlyphs(font, .horizontal, glyphs, &advance, 1)
                advances.append(advance.width / 1000)
                var kinds: [CGPathElementType] = []
                var points: [CGPoint] = []
                CTFontCreatePathForGlyph(font, glyphs[0], nil)?.applyWithBlock { element in
                    let kind = element.pointee.type
                    kinds.append(kind)
                    for index in 0..<Self.pointCount(kind) {
                        let point = element.pointee.points[index]
                        points.append(CGPoint(x: point.x / 1000, y: point.y / 1000))
                    }
                }
                if outlines.isEmpty { self.kinds = kinds }
                guard kinds == self.kinds else { return nil }
                outlines.append(points)
            }
        }
    }

    static func font(weight: CGFloat, width: CGFloat) -> CTFont {
        let axes: [Int: CGFloat] = [0x7767_6874: weight, 0x7764_7468: width, 0x6F70_737A: 96]  // wght, wdth, opsz
        let descriptor = CTFontDescriptorCreateWithAttributes([kCTFontVariationAttribute: axes] as CFDictionary)
        return CTFontCreateCopyWithAttributes(NSFont.systemFont(ofSize: 1000), 1000, nil, descriptor)
    }

    func advance(weight: CGFloat, width: CGFloat) -> CGFloat {
        Self.mix(weight, width).reduce(0) { $0 + advances[$1.corner] * $1.share }
    }

    func path(weight: CGFloat, width: CGFloat, transform: CGAffineTransform) -> Path {
        let mix = Self.mix(weight, width)
        var next = 0
        func point() -> CGPoint {
            var x: CGFloat = 0
            var y: CGFloat = 0
            for (corner, share) in mix {
                x += outlines[corner][next].x * share
                y += outlines[corner][next].y * share
            }
            next += 1
            return CGPoint(x: x, y: y).applying(transform)
        }
        return Path { path in
            for kind in kinds {
                switch kind {
                case .moveToPoint: path.move(to: point())
                case .addLineToPoint: path.addLine(to: point())
                case .addQuadCurveToPoint:
                    let control = point()
                    path.addQuadCurve(to: point(), control: control)
                case .addCurveToPoint:
                    let first = point()
                    let second = point()
                    path.addCurve(to: point(), control1: first, control2: second)
                case .closeSubpath: path.closeSubpath()
                @unknown default: break
                }
            }
        }
    }

    private static func pointCount(_ kind: CGPathElementType) -> Int {
        switch kind {
        case .moveToPoint, .addLineToPoint: 1
        case .addQuadCurveToPoint: 2
        case .addCurveToPoint: 3
        default: 0
        }
    }

    /// The four corners around a weight and width, and how much of each.
    private static func mix(_ weight: CGFloat, _ width: CGFloat) -> [(corner: Int, share: CGFloat)] {
        func place(_ value: CGFloat, _ stops: [CGFloat]) -> (Int, CGFloat) {
            let index = max(0, (stops.dropLast().lastIndex { $0 <= value }) ?? 0)
            return (index, min(max((value - stops[index]) / (stops[index + 1] - stops[index]), 0), 1))
        }
        let (row, down) = place(weight, weights)
        let (column, across) = place(width, widths)
        let corner = row * widths.count + column
        return [
            (corner, (1 - down) * (1 - across)), (corner + 1, (1 - down) * across),
            (corner + widths.count, down * (1 - across)), (corner + widths.count + 1, down * across),
        ]
    }
}

struct Spring1D {
    var value: CGFloat
    private var velocity: CGFloat = 0

    init(_ value: CGFloat) { self.value = value }

    /// Small fixed steps give the same motion at any frame rate.
    mutating func pull(to target: CGFloat, steps: Int) {
        for _ in 0..<steps {
            velocity += ((target - value) * 130 - velocity * 15) / 240
            value += velocity / 240
        }
    }

    mutating func jump(to target: CGFloat) {
        value = target
        velocity = 0
    }
}

/// Lays the words out as rows that always fill the poster, and moves the letters.
final class Poster {
    enum Mode: CaseIterable {
        case swell, push, pull
        var title: String {
            switch self {
            case .swell: "Swell"
            case .push: "Push"
            case .pull: "Pull"
            }
        }
    }

    struct Letter {
        let master: LetterMaster
        let row: Int
        var heat = Spring1D(0)
        var swell = Spring1D(0)
        var x = Spring1D(0)
        var y = Spring1D(0)
        var lean = Spring1D(0)
        var weight: CGFloat = 400
        var width: CGFloat = 100
        var center = CGPoint.zero
        var path = Path()
    }

    static let margin: CGFloat = 28
    private(set) var letters: [Letter] = []
    private var text: String?
    private var last: Date?
    private var time: Double = 0
    private var remainder: Double = 0

    var count: Int { letters.count }
    func center(of index: Int) -> CGPoint? { letters.indices.contains(index) ? letters[index].center : nil }
    func name(of index: Int) -> String? { letters.indices.contains(index) ? letters[index].master.name : nil }

    /// One word a row, and short words together when there are more than three.
    static func rows(of text: String) -> [String] {
        let words = text.uppercased().split(whereSeparator: \.isWhitespace).map(String.init)
        guard words.count > 3 else { return words }
        let goal = words.joined().count / 3
        return words.reduce(into: []) { rows, word in
            if let last = rows.last, last.count + word.count <= max(goal, 5) {
                rows[rows.count - 1] += word
            } else {
                rows.append(word)
            }
        }
    }

    func set(_ text: String) {
        guard text != self.text else { return }
        self.text = text
        letters = Self.rows(of: text).enumerated().flatMap { row, word in
            word.compactMap { LetterMaster($0) }.map { Letter(master: $0, row: row) }
        }
    }

    func step(to date: Date, size: CGSize, pull: CGPoint?, mode: Mode, still: Bool) {
        let delta = min(date.timeIntervalSince(last ?? date), 1 / 20)
        last = date
        time += delta
        remainder += delta * 240
        let steps = Int(remainder)
        remainder -= Double(steps)
        // Without motion the letters go straight to where they would come to rest.
        for _ in 0..<(still ? 12 : 1) {
            layOut(in: size)
            aim(size: size, pull: pull, mode: mode, steps: still ? nil : steps)
        }
        layOut(in: size)
    }

    /// Finds how strongly each letter is pulled, and gives its springs their targets.
    private func aim(size: CGSize, pull: CGPoint?, mode: Mode, steps: Int?) {
        let reach = max(110, min(size.width, size.height) * 0.42)
        // Push and Pull have an unseen pointer wander about instead of a wave.
        let ghost = CGPoint(
            x: size.width * (0.5 + 0.42 * sin(time * 0.7 + 0.6)), y: size.height * (0.5 + 0.3 * sin(time * 1.1)))
        let source = pull ?? (mode == .swell ? nil : ghost)
        for index in letters.indices {
            let center = letters[index].center
            var strength: CGFloat
            var offset = CGVector.zero
            if let source {
                offset = CGVector(dx: center.x - source.x, dy: center.y - source.y)
                let distance = hypot(offset.dx, offset.dy)
                strength = exp(-pow(distance / reach, 2))
                offset.dx /= max(distance, 1)
                offset.dy /= max(distance, 1)
            } else {
                let phase = (center.x + center.y * 0.5) / max(size.width, 1) - time / 3.6
                strength = 0.95 * pow((1 + cos(phase * 2 * .pi)) / 2, 2.4)
            }
            let swell = mode == .swell ? strength : 0.5
            // At the pointer itself there is no direction, so the move fades out there.
            let distance = source.map { hypot(center.x - $0.x, center.y - $0.y) } ?? 0
            let shift = mode == .swell ? 0 : strength * min(distance, reach * 0.4) * (mode == .push ? 1 : -0.8)
            let targets = (offset.dx * shift, offset.dy * shift, mode == .swell ? 0 : offset.dx * strength * (mode == .push ? 0.5 : -0.5))
            func move(_ spring: WritableKeyPath<Letter, Spring1D>, _ target: CGFloat) {
                if let steps { letters[index][keyPath: spring].pull(to: target, steps: steps) }
                else { letters[index][keyPath: spring].jump(to: target) }
            }
            move(\.heat, strength)
            move(\.swell, swell)
            move(\.x, targets.0)
            move(\.y, targets.1)
            move(\.lean, targets.2)
        }
    }

    private func layOut(in size: CGSize) {
        let area = CGRect(origin: .zero, size: size).insetBy(dx: Self.margin, dy: Self.margin)
            .divided(atDistance: 14, from: .minYEdge).remainder
        let count = (letters.last?.row ?? -1) + 1
        guard count > 0, area.width > 40, area.height > 40 else { return }
        let gap = min(16, area.height * 0.03)
        let rows = (0..<count).map { row in letters.indices.filter { letters[$0].row == row } }

        // A row with swollen letters takes some height from the others.
        let shares = rows.map { row in
            1 + 0.9 * max(0, row.reduce(0) { $0 + letters[$1].swell.value } / CGFloat(max(row.count, 1)))
        }
        let height = area.height - gap * CGFloat(count - 1)
        let sizes = zip(rows, shares).map { row, share in
            let narrowest = row.reduce(0) { $0 + letters[$1].master.advance(weight: 1000, width: 44) }
            return min(height * share / shares.reduce(0, +) / LetterMaster.capHeight, area.width / max(narrowest, 0.1))
        }
        let used = sizes.reduce(0) { $0 + $1 * LetterMaster.capHeight } + gap * CGFloat(count - 1)
        var baseline = area.minY + (area.height - used) / 2

        for (row, fontSize) in zip(rows, sizes) where !row.isEmpty {
            baseline += fontSize * LetterMaster.capHeight
            for index in row {
                letters[index].weight = min(max(170 + 830 * letters[index].swell.value, 1), 1000)
            }
            func width(_ index: Int, _ base: CGFloat) -> CGFloat {
                min(max(base + 85 * letters[index].swell.value, 30), 150)
            }
            func total(_ base: CGFloat) -> CGFloat {
                row.reduce(0) {
                    $0 + letters[$1].master.advance(weight: letters[$1].weight, width: width($1, base)) * fontSize
                }
            }
            // Wider letters always make a wider row, so halving the range finds the base width.
            var low: CGFloat = -60
            var high: CGFloat = 150
            for _ in 0..<14 {
                let middle = (low + high) / 2
                if total(middle) < area.width { low = middle } else { high = middle }
            }
            let slack = area.width - total(low)
            let space = row.count > 1 ? slack / CGFloat(row.count - 1) : 0
            var x = area.minX + (row.count > 1 ? 0 : slack / 2)
            for index in row {
                let letter = letters[index]
                letters[index].width = width(index, low)
                let advance = letter.master.advance(weight: letter.weight, width: letters[index].width) * fontSize
                letters[index].center = CGPoint(x: x + advance / 2, y: baseline - fontSize * LetterMaster.capHeight / 2)
                // Leans around the middle of the letter, not its foot.
                let lean = letter.lean.value * fontSize
                letters[index].path = letter.master.path(
                    weight: letter.weight, width: letters[index].width,
                    transform: CGAffineTransform(
                        a: fontSize, b: 0, c: lean, d: -fontSize,
                        tx: x + letter.x.value - lean * LetterMaster.capHeight / 2, ty: baseline + letter.y.value))
                x += advance + space
            }
            baseline += gap
        }
    }
}

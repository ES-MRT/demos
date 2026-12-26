import SwiftUI

struct LivingGradientPage: View {
    @State private var mesh = LivingMesh()
    @State private var palette = 0
    @State private var lean = LivingMesh.Lean.away
    @State private var grain = 0.35
    @State private var showsMesh = false
    @State private var pointer: UnitPoint?
    /// Counts input, so that the clock can stop between inputs when Reduce Motion is on.
    @State private var stirs = 0
    @State private var isStirred = true
    @FocusState private var isFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        IdeaPage(
            page: .livingGradient, elements: "MeshGradient, TimelineView, Canvas",
            steps: [
                "The colours sit on a grid of 5 by 4 points. MeshGradient fills the patches between them, so moving a "
                    + "point drags its colour along.",
                "Every point has a home and drifts around it on two slow waves whose lengths never line up, so the "
                    + "motion does not visibly repeat.",
                "The pointer pushes or pulls the homes. The push grows with distance, then dies away in a bell curve. "
                    + "Kept below a limit, that shape can never fold the mesh over itself.",
                "A spring takes each point to where it should be. The springs differ a little, so the sheet ripples "
                    + "instead of moving as one.",
                "Colours are mixed in Oklab, where a step looks as large as it is. A palette change goes around the "
                    + "hue circle instead of through its grey centre, and spreads out from the pointer.",
                "Grain on top hides the faint bands that eight bits leave in a slow gradient. Turn on Show Mesh to "
                    + "see the points at work.",
            ],
            sources: [
                IdeaSource(
                    title: "ColorfulX", detail: "Lakr233. Spring-driven colour points, blended in Lab with Metal.",
                    url: "https://github.com/Lakr233/ColorfulX"),
                IdeaSource(
                    title: "MulticolorGradient",
                    detail: "Arthur Guibert. The SwiftUI shader that ColorfulX grew from.",
                    url: "https://github.com/ArthurGuibert/SwiftUI-MulticolorGradient"),
                IdeaSource(
                    title: "Paper Shaders: Mesh Gradient", detail: "Paper. Wandering spots, a swirl and film grain.",
                    url: "https://github.com/paper-design/shaders/blob/main/packages/shaders/src/shaders/mesh-gradient.ts"
                ),
                IdeaSource(
                    title: "A Perceptual Color Space for Image Processing",
                    detail: "Björn Ottosson. The article that introduced Oklab.",
                    url: "https://bottosson.github.io/posts/oklab/"),
            ]
        ) {
            stage
        } controls: {
            SwatchPicker(
                title: "Palette", names: MeshPalette.all.map(\.name),
                styles: MeshPalette.all.map(\.swatch), selection: $palette)
            Picker("Lean", selection: $lean) {
                Text("Away").tag(LivingMesh.Lean.away)
                Text("Towards").tag(LivingMesh.Lean.towards)
            }
            .pickerStyle(.segmented)
            .fixedSize()
            HStack {
                Text("Grain")
                Slider(value: $grain, in: 0...1).frame(width: 90).accessibilityLabel("Grain")
            }
            Toggle("Show Mesh", isOn: $showsMesh).toggleStyle(.switch).controlSize(.small)
        }
        .onChange(of: palette) {
            mesh.fade(to: MeshPalette.all[palette], from: pointer)
            stirs += 1
        }
        .onChange(of: lean) {
            mesh.lean = lean
            stirs += 1
        }
        .onChange(of: reduceMotion, initial: true) { mesh.drifts = !reduceMotion }
        .task(id: stirs) {
            isStirred = true
            try? await Task.sleep(for: .seconds(3))
            if !Task.isCancelled { isStirred = false }
        }
    }

    private var stage: some View {
        TimelineView(.animation(minimumInterval: 1 / 60, paused: reduceMotion && !isStirred)) { context in
            // The mesh is not observed: the clock alone redraws it.
            let _ = mesh.advance(to: context.date.timeIntervalSinceReferenceDate)
            let points = mesh.bezierPoints
            MeshGradient(
                width: LivingMesh.columns, height: LivingMesh.rows,
                locations: .bezierPoints(points),
                colors: .resolvedColors(mesh.colors),
                background: .black, smoothsColors: true, colorSpace: .perceptual
            )
            .overlay {
                if grain > 0 {
                    FilmGrain(frame: reduceMotion ? 0 : Int(context.date.timeIntervalSinceReferenceDate * 12))
                        .opacity(grain * 0.7)
                }
            }
            .overlay { if showsMesh { MeshLines(points: points, colors: mesh.colors) } }
            .clipped()  // The grain is larger than the stage.
        }
        .overlay(alignment: .topLeading) {
            Text(MeshPalette.all[palette].name)
                .font(.system(size: 60, weight: .regular, design: .serif))
                .minimumScaleFactor(0.5)
                .foregroundStyle(.white)
                .contentTransition(.opacity)
                .animation(.easeInOut(duration: 0.9), value: palette)
                .padding(.horizontal, 30)
                .padding(.vertical, 22)
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
        .overlay {
            GeometryReader { geometry in
                Color.clear
                    .contentShape(.rect)
                    .onContinuousHover { phase in
                        if case .active(let place) = phase { point(at: place, in: geometry.size) } else { point(at: nil) }
                    }
                    .gesture(
                        DragGesture(minimumDistance: 0).onChanged { point(at: $0.location, in: geometry.size) })
            }
        }
        .focusable()
        .focused($isFocused)
        .focusEffectDisabled()
        .overlay { if isFocused, let pointer { KeyboardPointer(place: pointer) } }
        .onKeyPress(keys: [.leftArrow, .rightArrow, .upArrow, .downArrow]) { press in
            nudge(press.key)
            return .handled
        }
        .accessibilityElement()
        .accessibilityLabel("Gradient in the \(MeshPalette.all[palette].name) palette")
        .accessibilityHint("Use the arrow keys to move the point it leans from")
    }

    private func point(at place: CGPoint?, in size: CGSize = .zero) {
        pointer = place.map { UnitPoint(x: $0.x / max(size.width, 1), y: $0.y / max(size.height, 1)) }
        mesh.pointer = pointer
        if reduceMotion { stirs += 1 }
    }

    private func nudge(_ key: KeyEquivalent) {
        var place = pointer ?? .center
        switch key {
        case .leftArrow: place.x -= 0.05
        case .rightArrow: place.x += 0.05
        case .upArrow: place.y -= 0.05
        default: place.y += 0.05
        }
        point(at: CGPoint(x: min(max(place.x, 0), 1), y: min(max(place.y, 0), 1)), in: CGSize(width: 1, height: 1))
    }
}

/// Shows where the arrow keys have moved the point that the pointer moves otherwise.
private struct KeyboardPointer: View {
    let place: UnitPoint

    var body: some View {
        GeometryReader { geometry in
            Circle().strokeBorder(.white, lineWidth: 2).frame(width: 22, height: 22).shadow(radius: 2)
                .position(x: place.x * geometry.size.width, y: place.y * geometry.size.height)
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

/// A row of round swatches, one of them chosen.
struct SwatchPicker: View {
    let title: String
    let names: [String]
    let styles: [AnyShapeStyle]
    @Binding var selection: Int

    var body: some View {
        HStack(spacing: 7) {
            ForEach(names.indices, id: \.self) { index in
                Button { selection = index } label: {
                    Circle().fill(styles[index])
                        .overlay { Circle().strokeBorder(.primary.opacity(0.25)) }
                        .frame(width: 20, height: 20)
                        .padding(3)
                        .overlay { if index == selection { Circle().strokeBorder(.primary, lineWidth: 2) } }
                        .contentShape(.circle)
                }
                .buttonStyle(.plain)
                .help(names[index])
                .accessibilityLabel(names[index])
                .accessibilityAddTraits(index == selection ? .isSelected : [])
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(title)
    }
}

/// The points and the curves between them, exactly those that MeshGradient is given.
private struct MeshLines: View {
    let points: [MeshGradient.BezierPoint]
    let colors: [Color.Resolved]

    var body: some View {
        Canvas { canvas, size in
            func place(_ point: SIMD2<Float>) -> CGPoint {
                CGPoint(x: CGFloat(point.x) * size.width, y: CGFloat(point.y) * size.height)
            }
            var lines = Path()
            for (index, point) in points.enumerated() {
                lines.move(to: place(point.position))
                if (index + 1) % LivingMesh.columns != 0 {
                    let next = points[index + 1]
                    lines.addCurve(
                        to: place(next.position), control1: place(point.trailingControlPoint),
                        control2: place(next.leadingControlPoint))
                }
                if index + LivingMesh.columns < points.count {
                    let below = points[index + LivingMesh.columns]
                    lines.move(to: place(point.position))
                    lines.addCurve(
                        to: place(below.position), control1: place(point.bottomControlPoint),
                        control2: place(below.topControlPoint))
                }
            }
            canvas.stroke(lines, with: .color(.black.opacity(0.25)), lineWidth: 3)
            canvas.stroke(lines, with: .color(.white.opacity(0.85)), lineWidth: 1)
            for (point, color) in zip(points, colors) {
                let center = place(point.position)
                let dot = Path(ellipseIn: CGRect(x: center.x - 8, y: center.y - 8, width: 16, height: 16))
                canvas.fill(dot, with: .color(Color(color)))
                canvas.stroke(dot, with: .color(.white), lineWidth: 2)
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

/// One tile of noise, moved to a new place 12 times a second like the frames of a film.
private struct FilmGrain: View {
    let frame: Int
    private static let side = 256
    private static let tile: CGImage? = {
        var random = SystemRandomNumberGenerator()
        // The sum of two dice is closer to film than flat noise.
        let bytes = (0..<side * side).map { _ in UInt8((Int.random(in: 0...255, using: &random) + Int.random(in: 0...255, using: &random)) / 2) }
        guard let data = CGDataProvider(data: Data(bytes) as CFData) else { return nil }
        return CGImage(
            width: side, height: side, bitsPerComponent: 8, bitsPerPixel: 8, bytesPerRow: side,
            space: CGColorSpaceCreateDeviceGray(), bitmapInfo: [], provider: data, decode: nil,
            shouldInterpolate: false, intent: .defaultIntent)
    }()

    var body: some View {
        if let tile = Self.tile {
            Image(decorative: tile, scale: 2)
                .resizable(resizingMode: .tile)
                .padding(-128)
                .offset(x: CGFloat(frame &* 53 % 128), y: CGFloat(frame &* 97 % 128))
                .blendMode(.overlay)
                .allowsHitTesting(false)
        }
    }
}

/// The points of the gradient, each on its own spring, and their colours.
final class LivingMesh {
    enum Lean { case away, towards }

    static let columns = 5
    static let rows = 4

    var lean = Lean.away
    var drifts = true
    var pointer: UnitPoint?

    private(set) var positions: [SIMD2<Float>]
    private var velocities: [SIMD2<Float>]
    private var time: Float = 40  // Not zero: there every wave starts at the same place.
    private var lastDate: Double?
    /// 0 to 1: how much the pointer counts. It eases, so that leaving the window lets go softly.
    private var pull: Float = 0
    private var place = SIMD2<Float>(0.5, 0.5)

    private var from: [OklabColor]
    private var target: [OklabColor]
    private var delays: [Float]
    private var fadeTime: Float = 100

    init() {
        positions = Self.homes
        velocities = Self.homes.map { _ in .zero }
        from = MeshPalette.all[0].grid
        target = from
        delays = Self.homes.map { _ in 0 }
        positions = Self.homes.indices.map(goal)
    }

    static let homes: [SIMD2<Float>] = (0..<rows * columns).map { index in
        SIMD2(Float(index % columns) / Float(columns - 1), Float(index / columns) / Float(rows - 1))
    }

    func advance(to date: Double) {
        advance(by: Float(min(max(date - (lastDate ?? date), 0), 0.1)))
        lastDate = date
    }

    func advance(by delta: Float) {
        fadeTime += delta
        var rest = delta
        while rest > 0 {  // Short fixed steps keep the springs the same at any frame rate.
            let step = min(rest, 1 / 120)
            rest -= step
            if drifts { time += step }
            if let pointer {
                let next = SIMD2(Float(pointer.x), Float(pointer.y))
                place += (next - place) * (pull < 0.02 ? 1 : 1 - exp(-14 * step))
            }
            pull += ((pointer == nil ? 0 : 1) - pull) * (1 - exp(-4 * step))
            for index in positions.indices {
                let frequency = 6.5 + 2.5 * Float(index * 7 % 5) / 4
                let force = (goal(index) - positions[index]) * frequency * frequency
                velocities[index] += (force - velocities[index] * 2 * 0.7 * frequency) * step
                positions[index] += velocities[index] * step
            }
        }
    }

    /// Where a point should be now: home, plus its drift, plus the lean.
    private func goal(_ index: Int) -> SIMD2<Float> {
        let home = Self.homes[index]
        let phase = Float(index)
        var goal = home
        goal.x += 0.055 * sin(time * (0.41 + 0.05 * Float(index % 3)) + phase * 2.4)
        goal.y += 0.075 * sin(time * (0.33 + 0.04 * Float(index % 4)) + phase * 1.7)
        let offset = goal - place
        // x + k x exp(-x²) rises everywhere for -1 < k < 2.2: points never pass each other.
        let strength: Float = lean == .away ? 0.8 : -0.6
        goal += offset * strength * pull * exp(-(offset * offset).sum() / (0.3 * 0.3))
        // The rim stays on the rim, or the background would show.
        if home.x == 0 || home.x == 1 { goal.x = home.x }
        if home.y == 0 || home.y == 1 { goal.y = home.y }
        return goal
    }

    /// Points with handles that continue the line through their neighbours (Catmull-Rom).
    var bezierPoints: [MeshGradient.BezierPoint] {
        positions.indices.map { index in
            let point = positions[index]
            let column = index % Self.columns
            let leading = column > 0 ? positions[index - 1] : nil
            let trailing = column < Self.columns - 1 ? positions[index + 1] : nil
            let top = index >= Self.columns ? positions[index - Self.columns] : nil
            let bottom = index + Self.columns < positions.count ? positions[index + Self.columns] : nil
            func slope(_ before: SIMD2<Float>?, _ after: SIMD2<Float>?) -> SIMD2<Float> {
                ((after ?? point) - (before ?? point)) / (before == nil || after == nil ? 3 : 6)
            }
            let across = slope(leading, trailing)
            let down = slope(top, bottom)
            return .init(
                position: point, leadingControlPoint: point - across, topControlPoint: point - down,
                trailingControlPoint: point + across, bottomControlPoint: point + down)
        }
    }

    func fade(to palette: MeshPalette, from origin: UnitPoint?) {
        let origin = SIMD2(Float(origin?.x ?? 0.5), Float(origin?.y ?? 0.5))
        from = currentColors
        target = palette.grid
        delays = positions.map { point in
            let offset = point - origin
            return 0.8 * (offset * offset).sum().squareRoot()
        }
        fadeTime = 0
    }

    private var currentColors: [OklabColor] {
        from.indices.map { index in
            let part = min(max((fadeTime - delays[index]) / 1.1, 0), 1)
            return from[index].mixed(with: target[index], part * part * (3 - 2 * part))
        }
    }

    var colors: [Color.Resolved] { currentColors.map(\.resolved) }
}

/// A colour by lightness, chroma and hue in Oklab.
struct OklabColor {
    var lightness: Float
    var chroma: Float
    var hue: Float  // Degrees.

    /// Mixes around the hue circle, the short way. A straight line would cross the grey centre.
    func mixed(with other: Self, _ part: Float) -> Self {
        let turn = (other.hue - hue).remainder(dividingBy: 360)
        return Self(
            lightness: lightness + (other.lightness - lightness) * part,
            chroma: chroma + (other.chroma - chroma) * part, hue: hue + turn * part)
    }

    /// Linear sRGB with Ottosson's matrices. Values outside 0 to 1 are colours of wider displays.
    var linear: SIMD3<Float> {
        let angle = hue * .pi / 180
        let a = chroma * cos(angle)
        let b = chroma * sin(angle)
        let cones = SIMD3(
            lightness + 0.3963377774 * a + 0.2158037573 * b,
            lightness - 0.1055613458 * a - 0.0638541728 * b,
            lightness - 0.0894841775 * a - 1.2914855480 * b)
        let light = cones * cones * cones
        return SIMD3(
            (light * SIMD3(4.0767416621, -3.3077115913, 0.2309699292)).sum(),
            (light * SIMD3(-1.2684380046, 2.6097574011, -0.3413193965)).sum(),
            (light * SIMD3(-0.0041960863, -0.7034186147, 1.7076147010)).sum())
    }

    var resolved: Color.Resolved {
        let linear = linear
        return Color.Resolved(colorSpace: .sRGBLinear, red: linear.x, green: linear.y, blue: linear.z)
    }
}

/// Six colours from dark to bright and their places on the grid. Neighbours are close in hue or
/// one of them is nearly white, so that no patch turns grey.
struct MeshPalette {
    let name: String
    let colors: [OklabColor]
    let layout: [Int]

    var grid: [OklabColor] { layout.map { colors[$0] } }
    var swatch: AnyShapeStyle {
        AnyShapeStyle(
            LinearGradient(
                colors: colors[1...].map { Color($0.resolved) }, startPoint: .topLeading, endPoint: .bottomTrailing))
    }

    private init(_ name: String, _ colors: [(Float, Float, Float)], _ layout: [Int]) {
        self.name = name
        self.colors = colors.map { OklabColor(lightness: $0.0, chroma: $0.1, hue: $0.2) }
        self.layout = layout
    }

    static let all = [
        MeshPalette(
            "Last Light",
            [(0.27, 0.13, 282), (0.45, 0.22, 300), (0.61, 0.25, 350), (0.71, 0.19, 32), (0.84, 0.14, 70), (0.94, 0.07, 92)],
            [
                0, 0, 1, 0, 0,
                0, 1, 2, 3, 1,
                1, 2, 4, 5, 3,
                2, 3, 3, 4, 2,
            ]),
        MeshPalette(
            "Reef",
            [(0.27, 0.09, 250), (0.47, 0.18, 258), (0.72, 0.14, 218), (0.88, 0.13, 172), (0.96, 0.07, 110), (0.80, 0.14, 48)],
            [
                0, 0, 0, 1, 1,
                0, 1, 2, 3, 2,
                1, 2, 4, 4, 3,
                2, 3, 4, 5, 4,
            ]),
        MeshPalette(
            "Orchid House",
            [(0.29, 0.13, 345), (0.55, 0.24, 356), (0.74, 0.18, 350), (0.95, 0.04, 40), (0.90, 0.18, 118), (0.70, 0.19, 142)],
            [
                0, 0, 1, 1, 0,
                0, 1, 2, 3, 2,
                1, 2, 3, 4, 3,
                1, 2, 3, 5, 4,
            ]),
        MeshPalette(
            "Furnace",
            [(0.18, 0.05, 20), (0.36, 0.15, 26), (0.62, 0.24, 32), (0.75, 0.18, 56), (0.90, 0.17, 94), (0.98, 0.05, 100)],
            [
                0, 0, 0, 1, 0,
                0, 1, 2, 1, 0,
                1, 3, 5, 3, 1,
                2, 4, 3, 2, 1,
            ]),
        MeshPalette(
            "Polar Night",
            [(0.19, 0.07, 275), (0.40, 0.20, 272), (0.61, 0.21, 290), (0.74, 0.14, 205), (0.88, 0.19, 158), (0.95, 0.10, 135)],
            [
                0, 0, 0, 0, 1,
                0, 0, 3, 4, 3,
                1, 3, 4, 5, 3,
                2, 1, 2, 1, 0,
            ]),
    ]
}

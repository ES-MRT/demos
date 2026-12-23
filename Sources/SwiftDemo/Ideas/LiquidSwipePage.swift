import SwiftUI

struct LiquidSwipePage: View {
    @State private var index = 0
    @State private var leading = Pull(centerY: 0.72)
    @State private var trailing = Pull(centerY: 0.52)
    /// The side whose wave is on top.
    @State private var active = WaveSide.trailing
    @State private var isDragging = false
    @State private var isTurning = false
    @FocusState private var isFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    /// How far one wave has come in: 0 at rest, 1 when it covers the stage, below 0 when it hides.
    struct Pull {
        var progress = 0.0
        var centerY: Double
    }

    private var places: [Place] { Place.all }

    var body: some View {
        IdeaPage(
            page: .liquidSwipe, elements: "Shape, animatableData, mask, TimelineView, DragGesture, Animation.spring",
            steps: [
                "The next page already lies on top of this one, at full size. A mask hides all of it except a strip at the edge.",
                "The mask is one shape: a straight ledge with a bulge. A single number, the progress, sets the ledge, the height and the reach of the bulge.",
                "The bulge grows first and the ledge follows later. The liquid seems to stick to your finger before the rest gives in.",
                "SwiftUI animates that number and asks for a new outline in every frame. On release a spring takes over with the speed of your hand.",
                "Near the end the bulge swings a little past flat and back, like water that hits the far wall.",
                "Then the new page becomes the real one, and fresh waves slide in from both edges.",
            ],
            sources: [
                IdeaSource(
                    title: "Liquid Swipe by Cuberto", detail: "The original for iOS: a wave-shaped layer mask (MIT).",
                    url: "https://github.com/Cuberto/liquid-swipe"),
                IdeaSource(
                    title: "LiquidSwipe by Exyte", detail: "The same idea as a SwiftUI Shape (MIT).",
                    url: "https://github.com/exyte/LiquidSwipe"),
                IdeaSource(
                    title: "Liquid Swipe in After Effects", detail: "Cuberto on the design and its springs.",
                    url: "https://cuberto.com/blog/liquid-swipe-animation-in-after-effects/"),
                IdeaSource(
                    title: "Animation in React: LiquidSwipe", detail: "A rebuild for the web, explained step by step.",
                    url: "https://lexanth.github.io/blog/liquid-swipe"),
            ]
        ) {
            GeometryReader { proxy in
                ZStack {
                    PlaceView(place: places[index], number: index + 1)
                    ForEach(WaveSide.allCases, id: \.self) { side in
                        wave(side, in: proxy.size).zIndex(side == active ? 1 : 0)
                    }
                }
                .contentShape(.rect)
                .gesture(drag(in: proxy.size))
            }
            .focusable()
            .focused($isFocused)
            .focusEffectDisabled()
            .onKeyPress(.leftArrow) { turn(.leading); return .handled }
            .onKeyPress(.rightArrow) { turn(.trailing); return .handled }
            .accessibilityElement()
            .accessibilityLabel("Pages")
            .accessibilityValue("\(places[index].title). \(places[index].line) Page \(index + 1) of \(places.count)")
            .accessibilityAdjustableAction { turn($0 == .increment ? .trailing : .leading) }
        } controls: {
            Button("Previous Page", systemImage: "chevron.left") { turn(.leading) }
                .labelStyle(.iconOnly)
            HStack(spacing: 7) {
                ForEach(places.indices, id: \.self) { page in
                    Capsule()
                        .fill(page == index ? AnyShapeStyle(.primary) : AnyShapeStyle(.tertiary))
                        .frame(width: page == index ? 20 : 7, height: 7)
                }
            }
            .animation(.snappy, value: index)
            .accessibilityHidden(true)
            Button("Next Page", systemImage: "chevron.right") { turn(.trailing) }
                .labelStyle(.iconOnly)
        }
    }

    private func neighbor(_ side: WaveSide) -> Int {
        (index + (side == .trailing ? 1 : -1) + places.count) % places.count
    }

    private func wave(_ side: WaveSide, in size: CGSize) -> some View {
        let pull = side == .leading ? leading : trailing
        let place = places[neighbor(side)]
        // Only the mask depends on the clock, so the page inside is not built again.
        return TimelineView(.animation(paused: reduceMotion)) { timeline in
            let clock = reduceMotion ? 0 : timeline.date.timeIntervalSinceReferenceDate
            let phase = clock * 1.7 + (side == .leading ? 2 : 0)
            ZStack {
                // A thinner layer runs ahead of the page, as light does in the rim of a wave.
                WaveShape(side: side, progress: pull.progress, centerY: pull.centerY, phase: phase - 0.7, lead: 13)
                    .fill(place.rim.opacity(0.55))
                PlaceView(place: place, number: neighbor(side) + 1)
                    .equatable()
                    .mask { WaveShape(side: side, progress: pull.progress, centerY: pull.centerY, phase: phase) }
                Image(systemName: side == .leading ? "chevron.left" : "chevron.right")
                    .font(.system(size: 15, weight: .bold))
                    .foregroundStyle(place.ink)
                    .frame(width: 40, height: 40)
                    .background { Circle().stroke(place.ink.opacity(0.35), lineWidth: 1) }
                    .contentShape(.circle)
                    .onTapGesture { turn(side) }
                    .modifier(WaveHandle(side: side, progress: pull.progress, centerY: pull.centerY, phase: phase, size: size))
            }
        }
    }

    private func drag(in size: CGSize) -> some Gesture {
        DragGesture(minimumDistance: 3)
            .onChanged { value in
                guard !isTurning else { return }
                isFocused = true
                if !isDragging {
                    isDragging = true
                    // The edge decides; from the middle, the direction does.
                    active = value.startLocation.x > size.width * 0.8 ? .trailing
                        : value.startLocation.x < size.width * 0.2 ? .leading
                        : value.translation.width < 0 ? .trailing : .leading
                }
                let distance = active.inward * value.translation.width
                let progress = Wave.progress(reaching: distance, width: size.width)
                // The spring only smooths the height; it closes in on the pointer in a few frames.
                withAnimation(.interactiveSpring(duration: 0.12)) {
                    set(active) {
                        $0.progress = progress
                        $0.centerY = min(max(value.location.y / max(size.height, 1), 0.05), 0.95)
                    }
                }
            }
            .onEnded { value in
                guard isDragging else { return }
                isDragging = false
                let speed = active.inward * value.velocity.width / max(size.width, 1)
                let progress = active == .leading ? leading.progress : trailing.progress
                // Where the hand would come to rest decides, so a short flick is enough.
                if progress + speed * 0.22 > 0.32 {
                    finish(active, speed: speed)
                } else {
                    withAnimation(.spring(duration: 0.65, bounce: 0.5)) { set(active) { $0.progress = 0 } }
                }
            }
    }

    private func set(_ side: WaveSide, _ change: (inout Pull) -> Void) {
        if side == .leading { change(&leading) } else { change(&trailing) }
    }

    private func turn(_ side: WaveSide) {
        guard !isTurning, !isDragging else { return }
        isFocused = true
        active = side
        finish(side, speed: 0)
    }

    private func finish(_ side: WaveSide, speed: Double) {
        guard !reduceMotion else {
            withAnimation(.easeInOut(duration: 0.25)) { index = neighbor(side) }
            set(side) { $0.progress = 0 }
            return
        }
        isTurning = true
        let left = max(1 - (side == .leading ? leading : trailing).progress, 0.05)
        // Velocity is in distances to go for each second.
        let push = min(max(speed / left, 0), 12)
        withAnimation(.interpolatingSpring(duration: 0.75, bounce: 0, initialVelocity: push), completionCriteria: .logicallyComplete) {
            set(side) { $0.progress = 1 }
        } completion: {
            index = neighbor(side)
            leading.progress = Wave.hidden
            trailing.progress = Wave.hidden
            // In a later update, or both changes would merge and nothing would move.
            Task {
                withAnimation(.spring(duration: 0.7, bounce: 0.45)) {
                    leading.progress = 0
                    trailing.progress = 0
                }
                isTurning = false
            }
        }
    }
}

nonisolated enum WaveSide: CaseIterable {
    case leading, trailing
    /// The sign of a drag that pulls this wave in.
    var inward: Double { self == .leading ? 1 : -1 }
}

/// The outline of the liquid for one progress value. Distances are measured from the wave's own edge.
nonisolated struct Wave: Equatable {
    /// The straight part.
    var ledge: Double
    /// How far the bulge comes out of it.
    var reach: Double
    /// Half the height of the bulge.
    var spread: Double

    static let hidden = -1.0
    private static let restLedge = 14.0
    private static let restReach = 46.0

    init(progress: Double, size: CGSize) {
        guard progress > 0 else {
            // Below zero it sinks into the edge; at -1 nothing is left.
            let rest = max(1 + progress, 0)
            ledge = Self.restLedge * rest
            reach = Self.restReach * rest
            spread = 88
            return
        }
        let width = size.width
        let late = Self.ease((progress - 0.18) / 0.72)
        ledge = Self.restLedge + (width + 24 - Self.restLedge) * late
        let peak = Self.restReach + (width * 0.62 - Self.restReach) * Self.ease(progress / 0.5)
        // After the middle the bulge dies out in a damped swing.
        let after = max(0, (progress - 0.5) / 0.5)
        reach = peak * exp(-3.2 * after) * cos(after * 4.4)
        spread = 88 + (size.height * 0.85 - 88) * Self.ease(progress / 0.65)
    }

    var tip: Double { ledge + reach }

    /// Distance from the edge at a height `offset` from the middle of the bulge.
    func depth(at offset: Double) -> Double {
        let t = abs(offset) / spread
        guard t < 1 else { return ledge }
        // A cosine bell, sharpened so that the foot is long and the head round.
        let bell = 0.5 + 0.5 * cos(.pi * t)
        return ledge + reach * bell * (0.45 + 0.55 * bell)
    }

    /// The progress whose tip lies `distance` further in than at rest.
    static func progress(reaching distance: Double, width: Double) -> Double {
        guard distance > 0 else { return max(distance / 300, -0.4) }
        let size = CGSize(width: width, height: 1), goal = restLedge + restReach + distance
        // The tip only moves inward up to here, so halving finds it.
        var low = 0.0, high = 0.5
        for _ in 0..<20 {
            let middle = (low + high) / 2
            if Wave(progress: middle, size: size).tip < goal { low = middle } else { high = middle }
        }
        return low
    }

    private static func ease(_ t: Double) -> Double {
        let t = min(max(t, 0), 1)
        return t * t * (3 - 2 * t)
    }
}

nonisolated struct WaveShape: Shape {
    let side: WaveSide
    var progress: Double
    /// Middle of the bulge as a part of the height.
    var centerY: Double
    /// Moves the slow swell. Not animated: the clock sets it.
    var phase = 0.0
    /// Extra reach of the bulge, for the layer that runs ahead.
    var lead = 0.0

    var animatableData: AnimatablePair<Double, Double> {
        get { AnimatablePair(progress, centerY) }
        set {
            progress = newValue.first
            centerY = newValue.second
        }
    }

    /// The breathing: strongest at rest, gone once the wave is on its way.
    static func swell(_ phase: Double, progress: Double) -> Double {
        8 * sin(phase) * max(0, 1 - abs(progress) * 4)
    }

    func path(in rect: CGRect) -> Path {
        var wave = Wave(progress: progress, size: rect.size)
        wave.reach += Self.swell(phase, progress: progress)
        if progress > Wave.hidden { wave.reach += lead * max(0, 1 - progress * 0.6) * min(1, 1 + progress) }
        let middle = rect.minY + centerY * rect.height
        func point(_ depth: Double, _ y: Double) -> CGPoint {
            CGPoint(x: side == .leading ? rect.minX + depth : rect.maxX - depth, y: y)
        }
        let steps = 90
        return Path { path in
            path.move(to: point(-60, rect.minY))
            for step in 0...steps {
                let y = rect.minY + rect.height * Double(step) / Double(steps)
                // A small ripple along the edge keeps the straight part alive.
                let ripple = 1.6 * sin(y * 0.021 + phase * 1.3) * max(0, 1 - abs(progress) * 2)
                path.addLine(to: point(wave.depth(at: y - middle) + ripple, y))
            }
            path.addLine(to: point(-60, rect.maxY))
            path.closeSubpath()
        }
    }
}

/// Keeps the arrow inside the head of the wave and fades it once the wave moves.
private struct WaveHandle: ViewModifier, Animatable {
    let side: WaveSide
    var progress: Double
    var centerY: Double
    let phase: Double
    let size: CGSize

    var animatableData: AnimatablePair<Double, Double> {
        get { AnimatablePair(progress, centerY) }
        set {
            progress = newValue.first
            centerY = newValue.second
        }
    }

    func body(content: Content) -> some View {
        let depth = Wave(progress: progress, size: size).tip + WaveShape.swell(phase, progress: progress) - 28
        content
            .opacity(min(max(1 - progress * 5, 0), max(1 + progress * 2, 0)))
            .position(x: side == .leading ? depth : size.width - depth, y: centerY * size.height)
    }
}

/// One page: its words, its colors and the scene it draws.
struct Place: Equatable {
    enum Scenery { case dunes, tide, orchard, orbit }
    let title: String
    let line: String
    let scenery: Scenery
    let ink: Color
    /// The color of the layer that runs ahead of the page.
    let rim: Color

    static let all = [
        Place(title: "Dune", line: "Walk until the wind has erased the way back.", scenery: .dunes, ink: Color(red: 0.30, green: 0.05, blue: 0.16), rim: Color(red: 1, green: 0.93, blue: 0.74)),
        Place(title: "Tide", line: "Twice a day the sea returns what it borrowed.", scenery: .tide, ink: Color(red: 0.93, green: 0.98, blue: 1), rim: Color(red: 0.36, green: 0.86, blue: 0.92)),
        Place(title: "Grove", line: "Every tree here is older than its name.", scenery: .orchard, ink: Color(red: 0.05, green: 0.24, blue: 0.20), rim: Color(red: 0.99, green: 0.97, blue: 0.62)),
        Place(title: "Orbit", line: "The longest way around is also the quietest.", scenery: .orbit, ink: Color(red: 1, green: 0.92, blue: 0.97), rim: Color(red: 1, green: 0.55, blue: 0.68)),
    ]
}

private struct PlaceView: View, Equatable {
    let place: Place
    let number: Int

    nonisolated static func == (a: Self, b: Self) -> Bool { a.number == b.number }

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let title = min(size.width * 0.19, size.height * 0.27)
            ZStack(alignment: .topLeading) {
                Canvas { context, size in place.scenery.draw(in: &context, size: size) }
                VStack(alignment: .leading, spacing: title * 0.02) {
                    Text("0\(number)").font(.system(size: max(13, title * 0.13), weight: .bold).monospacedDigit())
                    Text(place.title)
                        .font(.system(size: title, weight: .black).width(.expanded))
                        .tracking(-title * 0.015)
                        .lineLimit(1).minimumScaleFactor(0.5)
                    Text(place.line)
                        .font(.system(size: min(max(15, title * 0.16), 24), weight: .medium))
                        .frame(maxWidth: max(170, title * 2.2), alignment: .leading)
                }
                .foregroundStyle(place.ink)
                .padding(.top, size.height * 0.07)
                .padding(.horizontal, min(92, max(66, size.width * 0.09)))
            }
        }
    }
}

extension Place.Scenery {
    private static func rgb(_ red: Double, _ green: Double, _ blue: Double) -> Color { Color(red: red, green: green, blue: blue) }

    func draw(in context: inout GraphicsContext, size: CGSize) {
        let w = size.width, h = size.height
        let unit = min(w, h * 1.5)

        func sky(_ colors: [Color]) {
            context.fill(
                Path(CGRect(origin: .zero, size: size)),
                with: .linearGradient(Gradient(colors: colors), startPoint: .zero, endPoint: CGPoint(x: 0, y: h)))
        }
        func disc(_ x: Double, _ y: Double, _ r: Double, _ colors: [Color]) {
            context.fill(
                Path(ellipseIn: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2)),
                with: .linearGradient(Gradient(colors: colors), startPoint: CGPoint(x: x - r * 0.6, y: y - r), endPoint: CGPoint(x: x + r * 0.6, y: y + r)))
        }
        /// Land below a line made of two waves.
        func ground(_ level: Double, _ swing: Double, _ turns: Double, _ shift: Double, _ colors: [Color]) {
            func y(_ t: Double) -> Double { h * (level + swing * (sin(t * turns + shift) + 0.35 * sin(t * turns * 2.3 + shift * 1.7))) }
            let path = Path { path in
                path.move(to: CGPoint(x: 0, y: h))
                for step in 0...80 { path.addLine(to: CGPoint(x: w * Double(step) / 80, y: y(Double(step) / 80))) }
                path.addLine(to: CGPoint(x: w, y: h))
            }
            context.fill(
                path, with: .linearGradient(Gradient(colors: colors), startPoint: CGPoint(x: 0, y: h * (level - swing)), endPoint: CGPoint(x: 0, y: h)))
        }

        switch self {
        case .dunes:
            sky([Self.rgb(1, 0.72, 0.36), Self.rgb(1, 0.50, 0.38), Self.rgb(0.98, 0.36, 0.42)])
            for ring in 0..<3 {
                let r = unit * (0.30 - Double(ring) * 0.05)
                disc(w * 0.70, h * 0.50, r, [Self.rgb(1, 0.95, 0.70).opacity(ring == 2 ? 1 : 0.22), Self.rgb(1, 0.76, 0.42).opacity(ring == 2 ? 1 : 0.22)])
            }
            // Each dune has a lit side and a shaded side that meet on a curved ridge.
            func dune(_ peak: CGPoint, _ foot: Double, _ lit: [Color], _ shade: [Color]) {
                let base = h * 1.02
                let left = Path { path in
                    path.move(to: CGPoint(x: peak.x - foot, y: base))
                    path.addCurve(to: peak, control1: CGPoint(x: peak.x - foot * 0.55, y: base - (base - peak.y) * 0.25), control2: CGPoint(x: peak.x - foot * 0.25, y: peak.y + (base - peak.y) * 0.05))
                    path.addCurve(to: CGPoint(x: peak.x + foot, y: base), control1: CGPoint(x: peak.x + foot * 0.3, y: peak.y + (base - peak.y) * 0.25), control2: CGPoint(x: peak.x + foot * 0.6, y: base - (base - peak.y) * 0.15))
                }
                let right = Path { path in
                    path.move(to: peak)
                    path.addCurve(to: CGPoint(x: peak.x - foot * 0.12, y: base), control1: CGPoint(x: peak.x + foot * 0.16, y: peak.y + (base - peak.y) * 0.35), control2: CGPoint(x: peak.x - foot * 0.30, y: peak.y + (base - peak.y) * 0.6))
                    path.addLine(to: CGPoint(x: peak.x + foot, y: base))
                    path.addCurve(to: peak, control1: CGPoint(x: peak.x + foot * 0.6, y: base - (base - peak.y) * 0.15), control2: CGPoint(x: peak.x + foot * 0.3, y: peak.y + (base - peak.y) * 0.25))
                }
                let top = CGPoint(x: peak.x, y: peak.y), bottom = CGPoint(x: peak.x, y: base)
                context.fill(left, with: .linearGradient(Gradient(colors: lit), startPoint: top, endPoint: bottom))
                context.fill(right, with: .linearGradient(Gradient(colors: shade), startPoint: top, endPoint: bottom))
            }
            ground(0.70, 0.025, 5, 0.6, [Self.rgb(0.93, 0.34, 0.40), Self.rgb(0.80, 0.22, 0.38)])
            dune(CGPoint(x: w * 0.88, y: h * 0.56), w * 0.52, [Self.rgb(1, 0.66, 0.42), Self.rgb(0.93, 0.36, 0.38)], [Self.rgb(0.72, 0.18, 0.36), Self.rgb(0.55, 0.10, 0.32)])
            dune(CGPoint(x: w * 0.42, y: h * 0.66), w * 0.60, [Self.rgb(1, 0.80, 0.50), Self.rgb(0.98, 0.48, 0.36)], [Self.rgb(0.62, 0.13, 0.32), Self.rgb(0.40, 0.06, 0.26)])
            ground(0.92, 0.02, 4, 2.2, [Self.rgb(0.36, 0.05, 0.22), Self.rgb(0.24, 0.03, 0.18)])
        case .tide:
            sky([Self.rgb(0.05, 0.13, 0.42), Self.rgb(0.08, 0.30, 0.66), Self.rgb(0.16, 0.55, 0.80)])
            let moon = CGPoint(x: w * 0.72, y: h * 0.565), r = unit * 0.16
            disc(moon.x, moon.y, r * 1.5, [.white.opacity(0.10), .white.opacity(0.04)])
            disc(moon.x, moon.y, r, [Self.rgb(1, 0.98, 0.90), Self.rgb(0.80, 0.90, 1)])
            disc(moon.x - r * 0.3, moon.y + r * 0.2, r * 0.18, [Self.rgb(0.76, 0.85, 0.96), Self.rgb(0.88, 0.94, 1)])
            disc(moon.x + r * 0.35, moon.y - r * 0.25, r * 0.12, [Self.rgb(0.80, 0.87, 0.95), Self.rgb(0.90, 0.95, 1)])
            ground(0.62, 0.012, 9, 0, [Self.rgb(0.10, 0.45, 0.74), Self.rgb(0.04, 0.24, 0.55)])
            // The moon's path on the water, wider toward us.
            for bar in 0..<9 {
                let t = Double(bar) / 8, width = r * (0.5 + 1.7 * t) * (bar.isMultiple(of: 2) ? 1 : 0.62), thick = h * (0.006 + 0.009 * t)
                context.fill(
                    Path(roundedRect: CGRect(x: moon.x - width / 2 + (bar.isMultiple(of: 3) ? r * 0.2 : -r * 0.1), y: h * (0.655 + 0.24 * t), width: width, height: thick), cornerRadius: thick / 2),
                    with: .color(Self.rgb(1, 0.98, 0.88).opacity(0.85 - 0.45 * t)))
            }
            ground(0.78, 0.028, 7.5, 1.1, [Self.rgb(0.20, 0.78, 0.86).opacity(0.75), Self.rgb(0.05, 0.36, 0.66).opacity(0.9)])
            ground(0.855, 0.030, 6, 3.4, [Self.rgb(0.10, 0.52, 0.76), Self.rgb(0.03, 0.20, 0.48)])
            ground(0.94, 0.022, 8, 5.2, [Self.rgb(0.05, 0.22, 0.52), Self.rgb(0.02, 0.09, 0.30)])
        case .orchard:
            sky([Self.rgb(0.99, 0.90, 0.45), Self.rgb(0.80, 0.90, 0.50), Self.rgb(0.45, 0.80, 0.56)])
            disc(w * 0.58, h * 0.44, unit * 0.12, [Self.rgb(1, 1, 0.88), Self.rgb(1, 0.95, 0.62)])
            ground(0.62, 0.03, 5, 2.5, [Self.rgb(0.42, 0.76, 0.52), Self.rgb(0.20, 0.56, 0.44)])
            func tree(_ x: Double, _ base: Double, _ tall: Double, _ tone: [Color]) {
                let height = unit * tall, wide = height * 0.40, foot = CGPoint(x: w * x, y: h * base)
                let crown = CGRect(x: foot.x - wide / 2, y: foot.y - height, width: wide, height: height * 0.80)
                context.fill(Path(ellipseIn: crown), with: .linearGradient(Gradient(colors: tone), startPoint: CGPoint(x: crown.minX, y: crown.minY), endPoint: CGPoint(x: crown.maxX, y: crown.maxY)))
                var half = context
                half.clip(to: Path(CGRect(x: foot.x, y: crown.minY, width: wide, height: crown.height)))
                half.fill(Path(ellipseIn: crown), with: .color(.black.opacity(0.13)))
                context.stroke(
                    Path { path in
                        path.move(to: CGPoint(x: foot.x, y: foot.y + 4))
                        path.addLine(to: CGPoint(x: foot.x, y: foot.y - height * 0.62))
                        for (y, reach) in [(0.30, 0.26), (0.40, -0.24), (0.50, 0.17)] {
                            path.move(to: CGPoint(x: foot.x, y: foot.y - height * y))
                            path.addLine(to: CGPoint(x: foot.x + wide * reach, y: foot.y - height * (y + 0.10)))
                        }
                    }, with: .color(Self.rgb(0.10, 0.22, 0.20)), style: StrokeStyle(lineWidth: max(1.5, height * 0.017), lineCap: .round))
            }
            tree(0.50, 0.68, 0.17, [Self.rgb(0.30, 0.70, 0.50), Self.rgb(0.14, 0.50, 0.42)])
            tree(0.93, 0.70, 0.22, [Self.rgb(0.98, 0.70, 0.36), Self.rgb(0.88, 0.45, 0.32)])
            tree(0.66, 0.71, 0.25, [Self.rgb(0.22, 0.64, 0.48), Self.rgb(0.08, 0.42, 0.38)])
            ground(0.74, 0.03, 4.5, 0.4, [Self.rgb(0.18, 0.58, 0.44), Self.rgb(0.07, 0.36, 0.34)])
            tree(0.80, 0.84, 0.42, [Self.rgb(0.13, 0.55, 0.45), Self.rgb(0.03, 0.30, 0.31)])
            tree(0.30, 0.83, 0.20, [Self.rgb(1, 0.58, 0.44), Self.rgb(0.90, 0.32, 0.36)])
            tree(0.45, 0.87, 0.30, [Self.rgb(0.99, 0.80, 0.38), Self.rgb(0.94, 0.52, 0.30)])
            ground(0.88, 0.025, 5.5, 3.9, [Self.rgb(0.04, 0.30, 0.29), Self.rgb(0.02, 0.17, 0.20)])
        case .orbit:
            sky([Self.rgb(0.13, 0.04, 0.32), Self.rgb(0.36, 0.08, 0.52), Self.rgb(0.80, 0.18, 0.52)])
            for star in 0..<70 {
                // Two steps that never repeat spread the stars evenly.
                let x = (Double(star) * 0.618034).truncatingRemainder(dividingBy: 1), y = (Double(star) * 0.754878).truncatingRemainder(dividingBy: 1)
                let r = star.isMultiple(of: 6) ? 1.8 : 0.9
                context.fill(Path(ellipseIn: CGRect(x: w * x - r, y: h * y - r, width: r * 2, height: r * 2)), with: .color(.white.opacity(0.75)))
            }
            let middle = CGPoint(x: w * 0.64, y: h * 0.62), r = unit * 0.21
            func ring(_ scale: Double, _ line: Double, _ color: Color, front: Bool) {
                var layer = context
                layer.translateBy(x: middle.x, y: middle.y)
                layer.rotate(by: .degrees(-18))
                let box = CGRect(x: -r * scale, y: -r * scale * 0.27, width: r * scale * 2, height: r * scale * 0.54)
                layer.clip(to: Path(CGRect(x: -r * 4, y: front ? 0 : -r * 2, width: r * 8, height: r * 2)))
                layer.stroke(Path(ellipseIn: box), with: .color(color), lineWidth: line)
            }
            let rings: [(Double, Double, Color)] = [(1.45, r * 0.12, Self.rgb(1, 0.80, 0.55)), (1.72, r * 0.07, Self.rgb(1, 0.55, 0.60)), (2.35, 1, .white.opacity(0.4))]
            for (scale, line, color) in rings { ring(scale, line, color, front: false) }
            disc(middle.x, middle.y, r, [Self.rgb(1, 0.72, 0.50), Self.rgb(0.95, 0.30, 0.52), Self.rgb(0.40, 0.10, 0.52)])
            var stripes = context
            stripes.clip(to: Path(ellipseIn: CGRect(x: middle.x - r, y: middle.y - r, width: r * 2, height: r * 2)))
            stripes.translateBy(x: middle.x, y: middle.y)
            stripes.rotate(by: .degrees(-18))
            for (y, thick) in [(-0.62, 0.10), (-0.36, 0.16), (0.02, 0.07), (0.30, 0.20), (0.68, 0.08)] {
                stripes.fill(Path(ellipseIn: CGRect(x: -r * 1.2, y: r * y, width: r * 2.4, height: r * thick)), with: .color(.white.opacity(0.13)))
            }
            for (scale, line, color) in rings { ring(scale, line, color, front: true) }
            disc(middle.x + r * 1.75, middle.y - r * 1.15, r * 0.20, [Self.rgb(0.70, 0.92, 1), Self.rgb(0.25, 0.40, 0.85)])
            disc(middle.x - r * 2.05, middle.y + r * 0.98, r * 0.11, [Self.rgb(1, 0.90, 0.65), Self.rgb(0.95, 0.50, 0.42)])
        }
    }
}

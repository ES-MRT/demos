import MetalKit
import SwiftUI

typealias Point2 = SIMD2<Double>

private func dot(_ a: Point2, _ b: Point2) -> Double { a.x * b.x + a.y * b.y }
private func length(_ a: Point2) -> Double { dot(a, a).squareRoot() }
private func rotated(_ p: Point2, by angle: Double) -> Point2 {
    Point2(p.x * cos(angle) - p.y * sin(angle), p.x * sin(angle) + p.y * cos(angle))
}

/// A sheet that rolls over a cylinder lying on it. `s` is the distance along the peel direction:
/// beyond `fold` the sheet is still flat, before it the sheet goes up, over and back.
/// The shader has the same rules.
struct Curl: Equatable {
    var fold: Double
    var radius: Double

    /// Which part of the raised sheet is seen from above at `s`; nil beside the cylinder.
    func raisedSource(at s: Double) -> Double? {
        if s >= fold { return fold - .pi * radius - (s - fold) }
        guard s > fold - radius else { return nil }
        return fold - radius * (.pi - asin((fold - s) / radius))
    }

    /// The fold that brings the part of the sheet at `source` to `target`, on the far side of the cylinder.
    static func fold(bringing source: Double, to target: Double, radius: Double) -> Double {
        (source + target + .pi * radius) / 2
    }
}

/// Where a picture is opaque, on a coarse grid.
struct Silhouette {
    static let side = 96
    private let opaque: [Bool]
    /// Centers of the opaque cells at the edge; the middle of the picture is (0, 0) and its side 1.
    private let rim: [Point2]

    init(isOpaque: (Int, Int) -> Bool) {
        let side = Self.side
        var opaque = [Bool]()
        for y in 0..<side { for x in 0..<side { opaque.append(isOpaque(x, y)) } }
        self.opaque = opaque
        rim = opaque.indices.compactMap { index in
            let x = index % side, y = index / side
            let isInner = x > 0 && y > 0 && x < side - 1 && y < side - 1
                && opaque[index - 1] && opaque[index + 1] && opaque[index - side] && opaque[index + side]
            guard opaque[index], !isInner else { return nil }
            return (Point2(Double(x), Double(y)) + 0.5) / Double(side) - 0.5
        }
    }

    init(_ picture: RenderedPicture) {
        self.init { x, y in
            let column = x * picture.width / Self.side, row = y * picture.height / Self.side
            return picture.pixels[(row * picture.width + column) * 4 + 3] > 110
        }
    }

    func contains(_ p: Point2) -> Bool {
        let cell = ((p + 0.5) * Double(Self.side)).rounded(.down)
        guard cell.x >= 0, cell.y >= 0, cell.x < Double(Self.side), cell.y < Double(Self.side) else { return false }
        return opaque[Int(cell.y) * Self.side + Int(cell.x)]
    }

    /// The first and last position of the shape along `direction`.
    func extent(along direction: Point2) -> ClosedRange<Double> {
        let all = rim.map { dot($0, direction) }
        guard let low = all.min(), let high = all.max() else { return -0.5...0.5 }
        return low...high
    }
}

/// Lengths inside a sticker are in its own side, places are fractions of the lid.
private struct Sticker {
    enum Grip {
        case none
        /// Still glued. `anchor` is what the hand holds, `start` where the hand came down.
        case peeling(anchor: Point2, start: Point2, isOnFlap: Bool)
        case held(Point2)
    }

    let art: Int
    let home: Point2
    let homeAngle: Double
    var grip = Grip.none
    /// How far the sticker is peeled when nobody touches it.
    var restPeel = 0.0
    var x: Sprung
    var y: Sprung
    var angle: Sprung
    var target: Point2
    var targetAngle: Double
    var direction = Point2(-1, 0)
    var fold = Sprung(value: -1)
    var radius = 0.0
    var lift = Sprung(value: 0)
    var scale = Sprung(value: 1)
    /// Goes from 1 to 0 after the sticker lands.
    var press = 0.0

    init(art: Int, home: Point2, angle: Double) {
        self.art = art
        self.home = home
        homeAngle = angle
        x = Sprung(value: home.x)
        y = Sprung(value: home.y)
        self.angle = Sprung(value: angle)
        target = home
        targetAngle = angle
    }

    var isHeld: Bool { if case .held = grip { true } else { false } }
    var curl: Curl { Curl(fold: fold.value, radius: radius) }
}

@Observable
final class StickerPeelScene: MetalScene {
    var selection = 0
    /// Whether the selected sticker is off the lid and waits for the arrow keys or the pointer.
    private(set) var isHolding = false

    @ObservationIgnored var reduceMotion = false
    @ObservationIgnored var isDark = false
    @ObservationIgnored private var hand = Point2(0, 0)
    @ObservationIgnored private var gaze = Point2(0.35, 0.2)
    @ObservationIgnored private var dragged: Int?
    @ObservationIgnored private var hasMissed = false
    @ObservationIgnored private var time = 0.0
    @ObservationIgnored private var view = Point2(1000, 600)
    @ObservationIgnored private var lidPipeline: MTLRenderPipelineState?
    @ObservationIgnored private var stickerPipeline: MTLRenderPipelineState?
    @ObservationIgnored private var textures: [MTLTexture] = []
    @ObservationIgnored private var silhouettes: [Silhouette] = []
    /// From the bottom of the pile to the top.
    @ObservationIgnored private var stickers = [
        Sticker(art: 3, home: Point2(0.16, 0.27), angle: 0.14),
        Sticker(art: 1, home: Point2(0.34, 0.68), angle: -0.12),
        Sticker(art: 6, home: Point2(0.12, 0.76), angle: 0.2),
        Sticker(art: 5, home: Point2(0.63, 0.25), angle: 0.07),
        Sticker(art: 4, home: Point2(0.88, 0.30), angle: 0.16),
        Sticker(art: 2, home: Point2(0.80, 0.74), angle: -0.1),
        Sticker(art: 0, home: Point2(0.385, 0.36), angle: -0.06),
    ]

    init() {
        stickers[5].restPeel = 0.47
        stickers[5].direction = Point2(-0.84, 0.54)
    }

    // MARK: Layout

    private var lidOrigin: Point2 { Point2(repeating: margin) }
    private var margin: Double { min(26, min(view.x, view.y) * 0.05) }
    private var lidSize: Point2 { Point2(max(view.x - margin * 2, 1), max(view.y - margin * 2, 1)) }
    /// The side of a sticker's picture, in points.
    private var side: Double { min(max(min((lidSize.x * lidSize.y).squareRoot() * 0.30, lidSize.x * 0.27), 80), 250) }

    private func center(_ sticker: Sticker) -> Point2 { lidOrigin + Point2(sticker.x.value, sticker.y.value) * lidSize }
    private func local(_ point: Point2, in sticker: Sticker) -> Point2 {
        rotated(point - center(sticker), by: -sticker.angle.value) / side
    }

    // MARK: Hands

    func look(at point: CGPoint) { gaze = Point2(point.x, point.y) / view }

    func hasSticker(at point: CGPoint) -> Bool { grab(Point2(point.x, point.y)) != nil }

    /// The topmost sticker under a point, the part of it that is there, and whether that part is folded over.
    private func grab(_ point: Point2) -> (index: Int, part: Point2, isOnFlap: Bool)? {
        for index in stickers.indices.reversed() where silhouettes.indices.contains(stickers[index].art) {
            let sticker = stickers[index], shape = silhouettes[sticker.art]
            let p = local(point, in: sticker), s = dot(p, sticker.direction)
            if let source = sticker.curl.raisedSource(at: s) {
                let part = p + sticker.direction * (source - s)
                if shape.contains(part) { return (index, part, true) }
            }
            if s >= sticker.fold.value, shape.contains(p) { return (index, p, false) }
        }
        return nil
    }

    func drag(from start: CGPoint, to end: CGPoint) {
        hand = Point2(end.x, end.y)
        look(at: end)
        guard dragged == nil, !hasMissed else { return }
        let origin = Point2(start.x, start.y)
        guard let found = grab(origin) else {
            hasMissed = true
            return
        }
        // One sticker in hand at a time.
        if isHolding, !stickers[found.index].isHeld { putDown() }
        bringToFront(found.index)
        let index = stickers.count - 1
        dragged = index
        selection = stickers[index].art
        if stickers[index].isHeld {
            stickers[index].grip = .held(found.part)
        } else {
            if !found.isOnFlap, length(found.part) > 0.02 {
                stickers[index].direction = -found.part / length(found.part)
                stickers[index].fold = Sprung(value: extent(of: stickers[index]).lowerBound)
            }
            stickers[index].grip = .peeling(anchor: found.part, start: local(origin, in: stickers[index]), isOnFlap: found.isOnFlap)
        }
    }

    func release() {
        hasMissed = false
        guard let index = dragged else { return }
        dragged = nil
        if stickers[index].isHeld { putDown() } else { stickers[index].grip = .none }
        stickers[index].restPeel = 0
    }

    func togglePeel() {
        guard dragged == nil else { return }
        if isHolding { return putDown() }
        guard let index = stickers.firstIndex(where: { $0.art == selection }) else { return }
        bringToFront(index)
        let last = stickers.count - 1
        stickers[last].restPeel = 0
        stickers[last].grip = .held(.zero)
        stickers[last].target.y -= 0.03
        isHolding = true
    }

    func moveHeld(x: Double, y: Double) {
        guard isHolding, dragged == nil, let index = stickers.lastIndex(where: \.isHeld) else { return }
        stickers[index].target = Self.onLid(stickers[index].target + Point2(x, y) * 28 / lidSize)
    }

    private func putDown() {
        for index in stickers.indices where stickers[index].isHeld {
            stickers[index].grip = .none
            stickers[index].target = Self.onLid(stickers[index].target)
            stickers[index].targetAngle = stickers[index].angle.value
        }
        isHolding = false
    }

    func tidyUp() {
        guard dragged == nil else { return }
        putDown()
        for index in stickers.indices {
            stickers[index].target = stickers[index].home
            stickers[index].targetAngle = stickers[index].homeAngle
            stickers[index].restPeel = 0
        }
    }

    private static func onLid(_ place: Point2) -> Point2 { place.clamped(lowerBound: Point2(0.05, 0.06), upperBound: Point2(0.95, 0.94)) }

    private func bringToFront(_ index: Int) { stickers.append(stickers.remove(at: index)) }

    private func extent(of sticker: Sticker) -> ClosedRange<Double> {
        silhouettes.indices.contains(sticker.art) ? silhouettes[sticker.art].extent(along: sticker.direction) : -0.5...0.5
    }

    // MARK: Motion

    private func advance(_ index: Int, by delta: Double) {
        var sticker = stickers[index]
        let widest = 0.085
        var range = extent(of: sticker)
        var foldTarget = range.lowerBound - 0.03
        var foldSpring = SwiftUI.Spring(duration: 0.42, bounce: 0)
        var isUp = false

        switch sticker.grip {
        case .none:
            if sticker.restPeel > 0 {
                let breath = reduceMotion ? 0 : 0.05 * sin(time * 1.5) + 0.02 * sin(time * 2.7)
                foldTarget = range.lowerBound + (range.upperBound - range.lowerBound) * (sticker.restPeel + breath)
                foldSpring = SwiftUI.Spring(duration: 0.7, bounce: 0)
            }
        case .peeling(let anchor, let start, let isOnFlap):
            let now = local(hand, in: sticker)
            var pull = now - (isOnFlap ? anchor : start)
            let distance = length(pull)
            // Pulling away from the sticker still lifts the edge that was grabbed.
            let inward = length(anchor) > 0.02 ? -anchor / length(anchor) : sticker.direction
            pull -= inward * min(dot(pull, inward), 0)
            let wish = pull + inward * 0.05
            if distance > 0.01, length(wish) > 0.001 {
                let turned = sticker.direction + (wish / length(wish) - sticker.direction) * (1 - exp(-delta * 14))
                if length(turned) > 0.05 { sticker.direction = turned / length(turned) }
            }
            range = extent(of: sticker)
            // From the flat side the edge comes along, so the grabbed spot does not have to jump.
            let source = isOnFlap ? dot(anchor, sticker.direction) : range.lowerBound
            foldTarget = max(
                Curl.fold(bringing: source, to: source + distance, radius: sticker.radius), range.lowerBound - 0.03)
            foldSpring = SwiftUI.Spring(duration: 0.16, bounce: 0)
            if sticker.fold.value > range.lowerBound + (range.upperBound - range.lowerBound) * 0.6 {
                sticker.grip = .held(anchor)
                isHolding = true
            }
        case .held(let anchor):
            isUp = true
            if index == dragged {
                let reach = rotated(anchor * side, by: sticker.angle.value) * sticker.scale.value
                sticker.target = (hand - reach - lidOrigin) / lidSize
            }
            let speed = min(length(Point2(sticker.x.velocity, sticker.y.velocity) * lidSize) / 2600, 0.16)
            let flutter = reduceMotion ? 0 : 0.012 * sin(time * 3.1)
            foldTarget = range.lowerBound + (range.upperBound - range.lowerBound) * (0.13 + speed + flutter)
        }

        sticker.fold.move(to: foldTarget, foldSpring, delta)
        // A short flap cannot go all the way around, so the cylinder grows with it.
        sticker.radius = min(widest, max(sticker.fold.value - range.lowerBound, 0) * 0.42 + 0.004)

        let follow = isUp ? SwiftUI.Spring(duration: 0.24, bounce: 0.18) : SwiftUI.Spring(duration: 0.5, bounce: 0.1)
        sticker.x.move(to: sticker.target.x, follow, delta)
        sticker.y.move(to: sticker.target.y, follow, delta)
        // It hangs from the hand, so moving sideways makes it swing.
        let swing = isUp && !reduceMotion ? min(max(sticker.x.velocity * lidSize.x * 0.00028, -0.4), 0.4) : 0
        sticker.angle.move(to: sticker.targetAngle + swing, SwiftUI.Spring(duration: 0.55, bounce: 0.35), delta)

        let wasUp = sticker.lift.value > 0.12
        sticker.lift.move(to: isUp ? 1 : 0, SwiftUI.Spring(duration: isUp ? 0.35 : 0.26, bounce: 0), delta)
        if wasUp, !isUp, sticker.lift.value <= 0.12, !reduceMotion {
            sticker.press = 1
            sticker.scale.velocity -= 1.6
        }
        sticker.press = max(0, sticker.press - delta * 1.7)
        sticker.scale.move(to: isUp ? 1.07 : 1, SwiftUI.Spring(duration: 0.34, bounce: 0.4), delta)
        stickers[index] = sticker
    }

    // MARK: Drawing

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shader)
        lidPipeline = try gpu.render(library, fragment: "lid")
        stickerPipeline = try gpu.render(library, vertex: "stickerCorner", fragment: "sticker", blending: true)
        let pictures = try StickerArt.names.indices.map {
            try gpu.picture(of: StickerArt.view($0), size: CGSize(width: StickerArt.side, height: StickerArt.side), scale: 3)
        }
        textures = pictures.map(\.texture)
        silhouettes = pictures.map(Silhouette.init)
    }

    private struct LidUniforms {
        var size: SIMD2<Float>
        var origin: SIMD2<Float>
        var gaze: SIMD2<Float>
        var scale: Float
        var dark: Float
    }

    private struct StickerUniforms {
        var view: SIMD2<Float>
        var center: SIMD2<Float>
        var direction: SIMD2<Float>
        var gaze: SIMD2<Float>
        var side: Float
        var angle: Float
        var fold: Float
        var radius: Float
        var lift: Float
        var press: Float
        var dark: Float
        /// Of one pixel, in sticker sides.
        var pixel: Float
    }

    func draw(in canvas: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let lidPipeline, let stickerPipeline, let pass = canvas.currentRenderPassDescriptor,
            let encoder = commands.makeRenderCommandEncoder(descriptor: pass)
        else { return }
        view = Point2(max(canvas.bounds.width, 1), max(canvas.bounds.height, 1))
        time += Double(delta)
        for index in stickers.indices { advance(index, by: Double(delta)) }

        let pixels = canvas.drawableSize.width / view.x
        var lid = LidUniforms(
            size: SIMD2<Float>(view), origin: SIMD2<Float>(lidOrigin), gaze: SIMD2<Float>(gaze), scale: Float(pixels),
            dark: isDark ? 1 : 0)
        encoder.setRenderPipelineState(lidPipeline)
        encoder.setFragmentBytes(&lid, length: MemoryLayout<LidUniforms>.stride, index: 0)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)

        encoder.setRenderPipelineState(stickerPipeline)
        for sticker in stickers where textures.indices.contains(sticker.art) {
            let size = side * sticker.scale.value
            var uniforms = StickerUniforms(
                view: SIMD2<Float>(view), center: SIMD2<Float>(center(sticker)), direction: SIMD2<Float>(sticker.direction),
                gaze: SIMD2<Float>(gaze), side: Float(size), angle: Float(sticker.angle.value), fold: Float(sticker.fold.value),
                radius: Float(sticker.radius), lift: Float(sticker.lift.value), press: Float(sticker.press), dark: isDark ? 1 : 0,
                pixel: Float(1 / (size * pixels)))
            encoder.setVertexBytes(&uniforms, length: MemoryLayout<StickerUniforms>.stride, index: 0)
            encoder.setFragmentBytes(&uniforms, length: MemoryLayout<StickerUniforms>.stride, index: 0)
            encoder.setFragmentTexture(textures[sticker.art], index: 0)
            encoder.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4)
        }
        encoder.endEncoding()
    }

    static let shader = """
        struct Lid { float2 size, origin, gaze; float scale, dark; };
        struct Sticker { float2 view, center, direction, gaze; float side, angle, fold, radius, lift, press, dark, pixel; };

        float grain(float2 p) { p = fract(p * float2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
        float box(float2 p, float2 half_, float r) {
            float2 q = abs(p) - half_ + r;
            return length(max(q, 0)) + min(max(q.x, q.y), 0.0) - r;
        }

        // A bead-blasted metal lid on a desk.
        fragment float4 lid(Pixel in [[stage_in]], constant Lid &u [[buffer(0)]]) {
            float2 p = in.uv * u.size, half_ = u.size / 2 - u.origin;
            float d = box(p - u.size / 2, half_, 24);
            float3 desk = mix(mix(float3(0.93, 0.80, 0.66), float3(0.80, 0.62, 0.48), in.uv.y),
                              mix(float3(0.20, 0.13, 0.13), float3(0.09, 0.06, 0.08), in.uv.y), u.dark);
            desk *= 1 + 0.035 * sin(p.y * 0.35 + 3 * sin(p.x * 0.006 + p.y * 0.01));
            float under = box(p - u.size / 2 - float2(4, 9), half_, 26);
            desk *= 1 - 0.5 * smoothstep(16.0, -8.0, under);

            float2 q = p - u.size * mix(float2(0.3, 0.05), u.gaze, 0.35);
            float sheen = exp(-dot(q, q) / (0.22 * dot(u.size, u.size)));
            float band = 0.5 + 0.5 * sin((in.uv.x * 0.9 + in.uv.y * 0.5 + u.gaze.x * 0.15) * 5.5);
            float3 metal = mix(mix(float3(0.66, 0.70, 0.78), float3(0.90, 0.92, 0.96), sheen * 0.75 + band * 0.2),
                               mix(float3(0.095, 0.115, 0.185), float3(0.245, 0.285, 0.410), sheen * 0.8 + band * 0.15), u.dark);
            metal += (grain(floor(p * u.scale)) - 0.5) * mix(0.035, 0.022, u.dark);
            float rim = smoothstep(2.2, 0.0, abs(d + 1.4));
            metal += rim * mix(0.05, 0.40, saturate(0.5 - (p.y / u.size.y - 0.5) * 1.2)) * mix(0.8, 0.45, u.dark);
            return float4(mix(metal, desk, smoothstep(-0.6, 0.6, d)), 1);
        }

        struct Corner { float4 position [[position]]; float2 p; };
        float2 turn(float2 p, float a) { return float2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)); }

        vertex Corner stickerCorner(uint id [[vertex_id]], constant Sticker &u [[buffer(0)]]) {
            // Room for the flap, which can reach past the far edge, and for the shadow.
            float2 p = (float2(id & 1, id >> 1) * 2 - 1) * 1.15;
            float2 place = (u.center + turn(p, u.angle) * u.side) / u.view;
            return { float4(place.x * 2 - 1, 1 - place.y * 2, 0, 1), p };
        }

        constexpr sampler print(filter::linear, mip_filter::linear, address::clamp_to_zero);

        // Same rules as `Curl` in Swift. x: the part of the sheet seen there, y: how far around it is.
        float2 raised(float s, constant Sticker &u) {
            float r = u.radius;
            if (s >= u.fold) return float2(u.fold - M_PI_F * r - (s - u.fold), M_PI_F);
            float around = M_PI_F - asin(clamp((u.fold - s) / r, 0.0, 1.0));
            return float2(u.fold - r * around, around);
        }
        float flapAlpha(float2 p, float lod, texture2d<float> art, constant Sticker &u) {
            float s = dot(p, u.direction);
            if (s < u.fold - u.radius) return 0;
            return art.sample(print, p + u.direction * (raised(s, u).x - s) + 0.5, level(lod)).a;
        }
        float flatAlpha(float2 p, float lod, texture2d<float> art, constant Sticker &u) {
            return dot(p, u.direction) < u.fold ? 0 : art.sample(print, p + 0.5, level(lod)).a;
        }
        // A soft shadow: a few taps on a disc, each from a smaller copy of the picture.
        float2 softShape(float2 p, float blur, texture2d<float> art, constant Sticker &u) {
            float2 sum = 0;
            float lod = max(0.0, log2(blur * 512 * 0.55));
            for (int i = 0; i < 12; i++) {
                float2 q = p + blur * sqrt((i + 0.5) / 12) * float2(cos(i * 2.4), sin(i * 2.4));
                float flap = flapAlpha(q, lod, art, u);
                sum += float2(max(flap, flatAlpha(q, lod, art, u)), flap);
            }
            return sum / 12;
        }

        fragment float4 sticker(Corner in [[stage_in]], constant Sticker &u [[buffer(0)]], texture2d<float> art [[texture(0)]]) {
            float2 p = in.p, d = u.direction;
            // Set by hand: at the fold the lookups jump, and an automatic choice would draw a seam there.
            level sharp(max(0.0, log2(u.pixel * 510)));
            float s = dot(p, d), r = u.radius;
            float2 light = turn(float2(0.45, 0.89), -u.angle);  // Where shadows fall.
            float dark = mix(0.30, 0.55, u.dark);

            // The shadow of everything on the lid: thin when stuck, wide when in hand.
            float rise = 0.006 + u.lift * 0.10;
            float shadow = softShape(p - light * rise, 0.008 + u.lift * 0.075, art, u).x * mix(dark * 1.25, dark, u.lift);
            // The flap stands higher than the rest and throws its own.
            float flapShadow = softShape(p - light * r * 1.1, 0.012 + r * 0.85, art, u).y * smoothstep(0.0, 0.05, r);
            float4 color = float4(0, 0, 0, 1 - (1 - shadow) * (1 - flapShadow * dark * 1.15));

            // Shared by both sides of the glossy vinyl.
            float shine = dot(turn(p, u.angle), float2(0.77, 0.64)) + (u.gaze.x - 0.5) * 0.55 - 0.12;
            float gloss = exp(-shine * shine * 90) + 0.5 * exp(-pow(shine - 0.17, 2) * 900);

            // Still flat.
            if (s >= u.fold) {
                float4 c = art.sample(print, p + 0.5, sharp);
                float2 e = turn(float2(0.006, 0.009), -u.angle);
                float bevel = art.sample(print, p + 0.5 + e, level(1.5)).a - art.sample(print, p + 0.5 - e, level(1.5)).a;
                float3 ink = c.rgb * (1 - 0.62 * flapShadow) + c.a * (gloss * 0.13 + bevel * 0.16);
                float ring = length(p) - (1 - u.press) * 0.75;
                ink += c.a * u.press * 0.55 * exp(-ring * ring * 160);
                color = color * (1 - c.a) + float4(ink, c.a);
            } else if (s > u.fold - r) {
                // Bending up: the print faces the cylinder's far side and turns away from us.
                float t = (u.fold - s) / r;
                float around = asin(clamp(t, 0.0, 1.0));
                float4 c = art.sample(print, p + d * (u.fold - r * around - s) + 0.5, sharp);
                c *= smoothstep(0.0, u.pixel * 1.5, s - u.fold + r);
                color = color * (1 - c.a) + float4(c.rgb * (1 - 0.62 * flapShadow) * mix(1.0, 0.45, smoothstep(0.0, 0.8, t)), c.a);
            }
            // Over the top and back: the white underside.
            if (s > u.fold - r) {
                float2 at = raised(s, u);
                float2 source = p + d * (at.x - s) + 0.5;
                float a = art.sample(print, source, sharp).a * smoothstep(0.0, u.pixel * 1.5, s - u.fold + r);
                float side = dot(d, turn(float2(-0.45, -0.89), -u.angle));  // Does the bend face the lamp?
                float beyond = max(0.0, s - u.fold);
                float shade = 0.955 - 0.34 * pow(saturate((M_PI_F - at.y) / 1.571), 2.2) * (1.0 + 0.45 * side)
                    - 0.09 * smoothstep(0.0, 0.5, beyond) + 0.10 * exp(-pow((at.y - 2.45) / 0.30, 2));
                float3 back = float3(0.985, 0.980, 0.965) * shade;
                // The print shows through a little, as on thin vinyl.
                float4 ghost = art.sample(print, source, level(2.5));
                back = mix(back, back * (ghost.rgb / max(ghost.a, 0.01)), 0.10);
                back += gloss * 0.07;
                float2 e = d * 0.007;
                back -= 0.16 * saturate(art.sample(print, source, level(1)).a - art.sample(print, source - e, level(1)).a);
                color = color * (1 - a) + float4(saturate(back) * a, a);
            }
            return color;
        }
        """
}

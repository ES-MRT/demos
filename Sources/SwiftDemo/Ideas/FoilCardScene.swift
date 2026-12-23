import MetalKit
import SwiftUI

/// The order is the number the shader gets.
enum FoilFinish: Int, CaseIterable {
    case rainbow, etched, glitter, sunburst, ice

    var title: String {
        switch self {
        case .rainbow: "Rainbow"
        case .etched: "Etched"
        case .glitter: "Glitter"
        case .sunburst: "Sunburst"
        case .ice: "Ice"
        }
    }
}

final class FoilCardScene: MetalScene {
    /// Where the pointer is, from -1 to 1. Nil lets the card sway by itself.
    var pointer: CGPoint? { didSet { if pointer != nil { keyTilt = nil } } }
    var isFlipped = false
    var isDark = false
    var reduceMotion = false

    private var keyTilt: CGPoint?
    private var finish = FoilFinish.rainbow
    private var oldFinish = FoilFinish.rainbow
    private var finishMix: Float = 1
    private var time = 0.0
    private var pitch = Sprung(value: 0.12)
    private var yaw = Sprung(value: -0.3)
    private var flip = Sprung(value: 0)
    private var pipeline: MTLRenderPipelineState?
    private var textures: [MTLTexture] = []

    func show(_ new: FoilFinish) {
        oldFinish = finish
        finish = new
        finishMix = 0
    }

    func nudge(_ key: KeyEquivalent) {
        var tilt = keyTilt ?? pointer ?? .zero
        switch key {
        case .leftArrow: tilt.x -= 0.25
        case .rightArrow: tilt.x += 0.25
        case .upArrow: tilt.y -= 0.25
        default: tilt.y += 0.25
        }
        keyTilt = CGPoint(x: min(max(tilt.x, -1), 1), y: min(max(tilt.y, -1), 1))
    }

    func setUp(_ gpu: GPU) throws {
        pipeline = try gpu.render(gpu.library(Self.shader), fragment: "foilCard")
        let size = CGSize(width: CardArt.width, height: CardArt.height)
        textures = try [
            CardArt.sky, CardArt.sun, CardArt.sea, CardArt.border, CardArt.bird, CardArt.lettering, CardArt.back,
        ].map { try gpu.picture(of: $0, size: size, scale: 3).texture }
    }

    private struct Uniforms {
        var size: SIMD2<Float>
        var tilt: SIMD2<Float>
        var light: SIMD2<Float>
        var finishes: SIMD2<Float>
        var mix: Float
        var dark: Float
        var controls: Float
    }

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let pipeline, let pass = view.currentRenderPassDescriptor,
            let encoder = commands.makeRenderCommandEncoder(descriptor: pass)
        else { return }
        let step = Double(delta)
        if !reduceMotion { time += step }
        finishMix = min(1, finishMix + delta * 2.5)
        // Two slow waves that never line up keep the sway from looking like a loop.
        let sway = reduceMotion
            ? CGPoint(x: -0.5, y: -0.3)
            : CGPoint(x: 0.75 * sin(time * 0.55 - 0.9), y: 0.5 * sin(time * 0.83 - 0.6))
        let isLed = keyTilt != nil || pointer != nil
        let target = keyTilt ?? pointer ?? sway
        let spring = isLed ? SwiftUI.Spring(duration: 0.45, bounce: 0.3) : SwiftUI.Spring(duration: 1.6, bounce: 0)
        pitch.move(to: target.y * 0.36, spring, step)
        yaw.move(to: target.x * 0.5, spring, step)
        let side = isFlipped ? Double.pi : 0
        if reduceMotion { flip = Sprung(value: side) }
        flip.move(to: side, SwiftUI.Spring(duration: 0.8, bounce: 0.28), step)

        var uniforms = Uniforms(
            size: [Float(view.drawableSize.width), Float(view.drawableSize.height)],
            tilt: [Float(pitch.value), Float(yaw.value + flip.value)],
            light: [Float(yaw.value), Float(-pitch.value)],
            finishes: [Float(oldFinish.rawValue), Float(finish.rawValue)],
            mix: finishMix * finishMix * (3 - 2 * finishMix), dark: isDark ? 1 : 0,
            // The card stays above the controls, which take a second line in a narrow window.
            controls: Float(view.drawableSize.height / max(view.bounds.height, 1)) * (view.bounds.width < 560 ? 104 : 68))
        encoder.setRenderPipelineState(pipeline)
        encoder.setFragmentBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 0)
        encoder.setFragmentTextures(textures, range: 0..<textures.count)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.endEncoding()
    }

    static let shader = """
        struct Uniforms { float2 size, tilt, light, finishes; float mix, dark, controls; };
        // Lengths are in card heights.
        constant float2 halfCard = float2(0.358, 0.5);
        constant float wallDepth = 0.42;

        float hash(float2 p) { p = fract(p * float2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
        float2 hash2(float2 p) { float a = hash(p); return float2(a, hash(p + a + 7.1)); }
        float2 direction(float a) { return float2(cos(a), sin(a)); }
        float cardEdge(float2 p) {
            float2 q = abs(p) - halfCard + 0.036;
            return length(max(q, 0)) + min(max(q.x, q.y), 0.0) - 0.036;
        }

        float bell(float x, float middle, float width) { x = (x - middle) / width; return exp(-x * x); }
        // The color of a wavelength in nanometers.
        float3 spectrum(float w) {
            return float3(bell(w, 612, 52) + 0.38 * bell(w, 432, 26), bell(w, 540, 44), bell(w, 458, 36));
        }
        // Grooves `spacing` nm apart send wavelength spacing * u / n our way, for every whole n.
        float3 diffract(float u) {
            const float spacing = 3000;
            float3 sum = 0;
            for (int n = 1; n <= 5; n++) sum += spectrum(abs(u) * spacing / n) / (0.75 + 0.25 * n);
            return sum + 0.35 * exp(-u * u * 500);
        }

        // Nearest and second nearest point of a jittered grid: xy the cell, z the distance to its border.
        float3 shards(float2 p) {
            float2 cell = floor(p), best = 0;
            float first = 9, second = 9;
            for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
                float2 id = cell + float2(x, y);
                float d = length(id + 0.1 + 0.8 * hash2(id) - p);
                if (d < first) { second = first; first = d; best = id; } else if (d < second) { second = d; }
            }
            return float3(best, second - first);
        }

        float land(float2 p) {
            return sin(p.x * 7 + 1.7 * sin(p.y * 5)) + sin(p.y * 9 + 1.3 * sin(p.x * 6 + 1)) + 0.7 * sin((p.x - p.y) * 11);
        }

        // `h` is the direction to the light plus the direction to the eye, in the card's own space.
        float3 foil(int finish, float2 p, float2 h) {
            if (finish == 0) {  // Straight grooves, slightly wavy like rolled film.
                float bend = 0.35 + 0.16 * sin(p.y * 7 + sin(p.x * 9)) + 0.05 * sin(p.x * 34);
                return diffract(dot(direction(bend), h)) * 0.95;
            }
            if (finish == 1) {  // Grooves follow the contour lines of an invented landscape.
                float2 e = float2(0.004, 0);
                float z = land(p);
                float2 slope = float2(land(p + e.xy) - z, land(p + e.yx) - z) / e.x;
                float2 across = slope / (length(slope) + 0.001);
                float period = z * 26;
                float soft = clamp(1.4 - fwidth(period) * 0.35, 0.0, 1.0);
                float line = mix(0.5, 0.5 + 0.5 * cos(period), soft);
                float ridge = max(0.0, dot(across, normalize(h + 0.001)) * sin(period));
                return diffract(dot(across, h) * 0.8 + 0.1) * (0.35 + 1.1 * line) + 0.35 * ridge * soft;
            }
            if (finish == 2) {  // Two sizes of flake, each glued on at its own angle.
                float3 sum = diffract(dot(direction(0.5), h)) * 0.28;
                for (int i = 0; i < 2; i++) {
                    float3 flake = shards(p * (i == 0 ? 62.0 : 27.0) + i * 9.0);
                    float2 r = hash2(flake.xy + 3.0);
                    float2 lean = (hash2(flake.xy + 11.0) - 0.5) * 2.1;
                    float flash = exp(-dot(h - lean, h - lean) * 15);
                    sum += (diffract(dot(direction(r.x * 6.28), h) + r.y * 0.3) * 0.9 + 0.8) * flash * (i == 0 ? 1.5 : 1.0)
                        * smoothstep(0.0, 0.12, flake.z);
                }
                return sum;
            }
            if (finish == 3) {  // Rays from the middle of the sun, every other one cut the other way.
                float2 q = p - float2(0, 0.12);
                float around = atan2(q.y, q.x) / 6.2832 * 44;
                float ray = floor(around);
                float a = (ray + 0.5) / 44 * 6.2832 + (fmod(abs(ray), 2.0) < 1 ? 0.35 : -0.35);
                float side = abs(fract(around) - 0.5);
                float cut = smoothstep(0.5, 0.5 - max(0.04, fwidth(side) * 1.5), side);
                float rings = 0.85 + 0.15 * sin(length(q) * 190);
                return diffract(dot(direction(a), h) + 0.05 * length(q)) * mix(0.55, 1.0, cut) * rings * smoothstep(0.0, 0.05, length(q));
            }
            float3 shard = shards(p * 6.5);  // Broken ice: one groove direction for each shard.
            float2 r = hash2(shard.xy + 1.0);
            float2 lean = (r - 0.5) * 0.5;
            float flash = 0.75 + 1.0 * exp(-dot(h - lean, h - lean) * 7);
            return diffract(dot(direction(r.x * 6.28), h) * 0.8 + 0.12 * r.y) * flash + 0.5 * smoothstep(0.05, 0.0, shard.z) * flash;
        }

        constexpr sampler smooth(filter::linear, mip_filter::linear, address::clamp_to_edge);
        constexpr sampler inside(filter::linear, mip_filter::linear, address::clamp_to_zero);
        float2 toPicture(float2 p) { return float2(p.x, -p.y) / (halfCard * 2) + 0.5; }

        fragment float4 foilCard(Pixel in [[stage_in]], constant Uniforms &u [[buffer(0)]],
                                 array<texture2d<float>, 7> art [[texture(0)]]) {
            float unit = min((u.size.y - u.controls) * 0.88, u.size.x * 0.86 / 0.716);
            float2 screen = ((in.uv - 0.5) * u.size + float2(0, u.controls / 2)) / unit * float2(1, -1);
            float pixel = 1 / unit;

            float cx = cos(u.tilt.x), sx = sin(u.tilt.x), cy = cos(u.tilt.y), sy = sin(u.tilt.y);
            // Columns: the card's right, up and outward directions in the room.
            float3x3 turn = float3x3(float3(cy, 0, -sy), float3(sx * sy, cx, sx * cy), float3(cx * sy, -sx, cx * cy));
            float3 eye = float3(0, 0, 2.7);
            float3 ray = normalize(float3(screen, 0) - eye);
            float3 lamp = float3(-0.55 + 0.5 * u.light.x, 0.95 + 0.4 * u.light.y, 1.7);

            // The wall behind, lit from the top left.
            float2 wall = (eye + ray * (eye.z + wallDepth) / -ray.z).xy;
            float fall = length(wall - float2(-0.35, 0.45));
            float3 color = mix(mix(float3(0.965, 0.945, 0.975), float3(0.765, 0.735, 0.865), smoothstep(0.0, 1.9, fall)),
                               mix(float3(0.175, 0.150, 0.300), float3(0.030, 0.026, 0.062), smoothstep(0.0, 1.5, fall)), u.dark);
            // The foil throws a faint rainbow on the wall, opposite to where the card leans.
            float2 thrown = wall - float2(1.1 * sin(u.tilt.y), 0.1 - 0.9 * u.light.y);
            float3 spill = diffract(0.12 + 0.12 * length(thrown * float2(1, 0.8))) * exp(-dot(thrown, thrown) * 2.2);
            color += spill * mix(0.05, 0.10, u.dark);
            // Shadow: does the card stand between this spot and the lamp?
            float3 spot = transpose(turn) * float3(wall, -wallDepth), lampIn = transpose(turn) * lamp;
            float3 toLamp = lampIn - spot;
            float along = abs(toLamp.z) < 0.001 ? -1 : -spot.z / toLamp.z;
            float2 crossing = (spot + toLamp * along).xy;
            float shade = (1 - smoothstep(-0.20, 0.16, cardEdge(crossing))) * step(0.0, along);
            color *= 1 - shade * mix(0.42, 0.72, u.dark);
            color += (hash(in.position.xy) - 0.5) / 255;

            // The card, in its own space. It is a stack of thin sheets, so its cut edge shows.
            float3 from = transpose(turn) * eye, way = transpose(turn) * ray;
            float face = sign(from.z);
            float2 hit = 0;
            float cover = 0, edge = 0;
            for (int i = 0; i < 5; i++) {
                float z = face * (0.006 - 0.003 * i);
                float3 at = from + way * ((z - from.z) / way.z);
                float c = 1 - smoothstep(-pixel, pixel, cardEdge(at.xy));
                if (i == 0) { hit = at.xy; cover = c; }
                edge = max(edge, c);
            }
            if (edge <= 0) return float4(color, 1);

            float2 slide = way.xy / max(abs(way.z), 0.2);
            float3 toLight = normalize(lampIn - float3(hit, 0));
            float3 h = toLight - way;
            h.x *= face;
            float2 p = float2(hit.x * face, hit.y);
            slide.x *= face;
            float3 print;
            float shine;
            if (face > 0) {
                print = art[0].sample(smooth, toPicture(p + slide * 0.17)).rgb;
                shine = 0.85;
                const float depths[5] = { 0.11, 0.045, 0.0, -0.045, 0.0 };
                const float shines[5] = { 0.55, 0.6, 0.95, 0.42, 0.06 };
                for (int i = 0; i < 5; i++) {
                    float2 q = p + slide * depths[i];
                    if (i == 3) {  // The bird casts a shadow on everything behind it.
                        print *= 1 - 0.45 * art[4].sample(inside, toPicture(p + float2(-0.012, 0.022) + slide * 0.02), level(4)).a;
                    }
                    float4 layer = art[i + 1].sample(inside, toPicture(q));
                    print = print * (1 - layer.a) + layer.rgb;
                    shine = mix(shine, shines[i], layer.a);
                }
            } else {
                print = art[6].sample(smooth, toPicture(p)).rgb;
                shine = smoothstep(0.12, 0.6, dot(print, float3(0.3, 0.59, 0.11))) * 0.9 + 0.12;
            }

            float3 gleam = mix(foil(int(u.finishes.x), p, h.xy), foil(int(u.finishes.y), p, h.xy), u.mix);
            // Like a dodge blend: bright ink takes much more of the foil than dark ink.
            print = print * (1 - 0.22 * shine) + gleam * shine * (0.13 + 0.62 * print);
            float facing = saturate(dot(normalize(h), float3(0, 0, face)));
            print += 0.30 * pow(facing, 220.0) + 0.13 * pow(facing, 28.0);
            print *= 0.86 + 0.2 * saturate(dot(toLight, float3(0, 0, face)));
            print += 0.22 * smoothstep(0.006, 0.0, abs(cardEdge(hit) + 0.004));

            float3 paper = mix(float3(0.93, 0.90, 0.86), float3(0.60, 0.57, 0.62), smoothstep(-0.3, 0.3, hit.x * face + hit.y));
            float3 card = mix(paper, saturate(print), cover);
            return float4(mix(color, card, edge), 1);
        }
        """
}

/// A number on a spring. The solution is exact, so it does not depend on the frame rate.
struct Sprung {
    var value: Double
    var velocity = 0.0

    mutating func move(to target: Double, _ spring: SwiftUI.Spring, _ delta: Double) {
        spring.update(value: &value, velocity: &velocity, target: target, deltaTime: delta)
    }
}

/// A SwiftUI view as pixels, on the graphics processor and for the app.
struct RenderedPicture {
    let texture: MTLTexture
    /// Premultiplied red, green, blue and alpha, from the top left corner.
    let pixels: [UInt8]
    let width: Int
    let height: Int
}

extension GPU {
    func picture(of view: some View, size: CGSize, scale: CGFloat) throws -> RenderedPicture {
        let renderer = ImageRenderer(content: view.frame(width: size.width, height: size.height).environment(\.colorScheme, .light))
        renderer.scale = scale
        let width = Int(size.width * scale), height = Int(size.height * scale)
        // Redrawn because the renderer does not promise a pixel layout.
        var pixels = [UInt8](repeating: 0, count: width * height * 4)
        guard let image = renderer.cgImage, let space = CGColorSpace(name: CGColorSpace.sRGB) else {
            throw GPUError.missing("picture")
        }
        let isDrawn = pixels.withUnsafeMutableBytes { bytes in
            guard let context = CGContext(
                data: bytes.baseAddress, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            else { return false }
            context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
            return true
        }
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .rgba8Unorm, width: width, height: height, mipmapped: true)
        guard isDrawn, let texture = device.makeTexture(descriptor: descriptor),
            let commands = device.makeCommandQueue()?.makeCommandBuffer(), let blit = commands.makeBlitCommandEncoder()
        else { throw GPUError.missing("picture") }
        texture.replace(
            region: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0, withBytes: pixels, bytesPerRow: width * 4)
        blit.generateMipmaps(for: texture)
        blit.endEncoding()
        commands.commit()
        return RenderedPicture(texture: texture, pixels: pixels, width: width, height: height)
    }
}

/// The printed layers of the card, from the deepest to the nearest, and its back.
private enum CardArt {
    nonisolated static let width = 358.0
    nonisolated static let height = 500.0
    nonisolated private static let ink = Color(red: 0.05, green: 0.07, blue: 0.20)
    nonisolated private static let cream = Color(red: 1.0, green: 0.94, blue: 0.82)
    nonisolated private static let gold = Color(red: 0.96, green: 0.77, blue: 0.42)
    nonisolated private static let center = CGPoint(x: 179, y: 190)

    static var sky: AnyView {
        AnyView(
            Canvas { context, size in
                context.fill(
                    Path(CGRect(origin: .zero, size: size)),
                    with: .linearGradient(
                        Gradient(colors: [
                            Color(red: 0.07, green: 0.05, blue: 0.25), Color(red: 0.30, green: 0.12, blue: 0.48),
                            Color(red: 0.80, green: 0.26, blue: 0.50), Color(red: 1.0, green: 0.58, blue: 0.42),
                        ]), startPoint: .zero, endPoint: CGPoint(x: 0, y: 360)))
                // The golden angle spreads the stars without clumps.
                for index in 0..<90 {
                    let angle = Double(index) * 2.39996, radius = 24 * sqrt(Double(index)) + 60
                    let star = CGPoint(x: center.x + radius * cos(angle), y: center.y + radius * sin(angle))
                    let dot = index % 7 == 0 ? 1.7 : 0.8
                    context.fill(
                        Path(ellipseIn: CGRect(x: star.x - dot, y: star.y - dot, width: dot * 2, height: dot * 2)),
                        with: .color(cream.opacity(index % 7 == 0 ? 0.95 : 0.6)))
                }
            })
    }

    static var sun: AnyView {
        AnyView(
            Canvas { context, _ in
                func ring(_ radius: Double, _ line: StrokeStyle, _ color: Color) {
                    let box = CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2)
                    context.stroke(Path(ellipseIn: box), with: .color(color), style: line)
                }
                ring(116, StrokeStyle(lineWidth: 1), gold.opacity(0.9))
                ring(126, StrokeStyle(lineWidth: 6, dash: [1.5, 9.5]), cream.opacity(0.75))
                ring(138, StrokeStyle(lineWidth: 0.7), gold.opacity(0.7))
                ring(168, StrokeStyle(lineWidth: 0.6, dash: [2, 5]), cream.opacity(0.6))
                let disc = CGRect(x: center.x - 102, y: center.y - 102, width: 204, height: 204)
                context.fill(
                    Path(ellipseIn: disc),
                    with: .linearGradient(
                        Gradient(colors: [Color(red: 1, green: 0.93, blue: 0.66), Color(red: 1, green: 0.62, blue: 0.36), Color(red: 0.93, green: 0.27, blue: 0.42)]),
                        startPoint: CGPoint(x: 179, y: 88), endPoint: CGPoint(x: 179, y: 292)))
                // Slits that widen toward the horizon.
                context.blendMode = .destinationOut
                for index in 0..<6 {
                    let y = 222 + Double(index) * 13
                    context.fill(Path(CGRect(x: 70, y: y, width: 220, height: 1.5 + Double(index))), with: .color(.black))
                }
            })
    }

    static var sea: AnyView {
        AnyView(
            Canvas { context, _ in
                let tones = [
                    Color(red: 0.99, green: 0.78, blue: 0.60), Color(red: 0.32, green: 0.75, blue: 0.78),
                    Color(red: 0.12, green: 0.48, blue: 0.66), Color(red: 0.07, green: 0.24, blue: 0.47),
                ]
                scales(&context, rows: 0..<14, top: 318, tones: tones, radius: 34)
            })
    }

    /// Rows of overlapping scales with rings, each row half a scale to the side.
    nonisolated private static func scales(
        _ context: inout GraphicsContext, rows: Range<Int>, top: Double, tones: [Color], radius: Double
    ) {
        for row in rows {
            let shift = row.isMultiple(of: 2) ? 0 : radius
            for column in -1...Int(width / radius / 2) + 1 {
                let middle = CGPoint(x: Double(column) * radius * 2 + shift + 9, y: top + Double(row) * radius * 0.5 + radius * 0.3)
                for (index, tone) in tones.enumerated() {
                    let r = radius * (1 - Double(index) * 0.23)
                    context.fill(
                        Path(ellipseIn: CGRect(x: middle.x - r, y: middle.y - r, width: r * 2, height: r * 2)),
                        with: .color(tone))
                }
            }
        }
    }

    static var border: AnyView {
        AnyView(
            ZStack {
                Rectangle().fill(
                    LinearGradient(
                        colors: [Color(red: 0.98, green: 0.86, blue: 0.62), Color(red: 0.80, green: 0.55, blue: 0.36), Color(red: 0.97, green: 0.80, blue: 0.56)],
                        startPoint: .topLeading, endPoint: .bottomTrailing))
                window.fill(.black).blendMode(.destinationOut)
                window.stroke(ink.opacity(0.85), lineWidth: 1.6)
                UnevenRoundedRectangle(cornerRadii: .init(topLeading: 26, bottomLeading: 12, bottomTrailing: 12, topTrailing: 26))
                    .fill(ink)
                    .overlay {
                        UnevenRoundedRectangle(cornerRadii: .init(topLeading: 22, bottomLeading: 8, bottomTrailing: 8, topTrailing: 22))
                            .stroke(gold.opacity(0.7), lineWidth: 0.8).padding(4)
                    }
                    .frame(width: 326, height: 104)
                    .position(x: 179, y: 432)
            }
            .compositingGroup())
    }

    private static var window: some Shape {
        UnevenRoundedRectangle(cornerRadii: .init(topLeading: 120, bottomLeading: 12, bottomTrailing: 12, topTrailing: 120))
            .inset(by: 16)
    }

    /// One feather from its root, `turn` radians clockwise from straight up.
    nonisolated private static func feather(root: CGPoint, turn: Double, length: Double, width: Double) -> Path {
        Path { path in
            path.move(to: .zero)
            path.addCurve(
                to: CGPoint(x: 0, y: -length), control1: CGPoint(x: -width, y: -length * 0.35),
                control2: CGPoint(x: -width * 0.75, y: -length * 0.9))
            path.addCurve(
                to: .zero, control1: CGPoint(x: width * 0.75, y: -length * 0.9),
                control2: CGPoint(x: width, y: -length * 0.35))
        }
        .applying(CGAffineTransform(translationX: root.x, y: root.y).rotated(by: turn))
    }

    static var bird: AnyView {
        AnyView(
            Canvas { context, _ in
                let teal = Color(red: 0.05, green: 0.55, blue: 0.62), sky = Color(red: 0.45, green: 0.90, blue: 0.88)
                let night = Color(red: 0.08, green: 0.13, blue: 0.40), coral = Color(red: 1.0, green: 0.45, blue: 0.36)
                func draw(_ path: Path, _ near: Color, _ far: Color, from root: CGPoint, length: Double) {
                    context.fill(path, with: .radialGradient(Gradient(colors: [near, far]), center: root, startRadius: 0, endRadius: length))
                    context.stroke(path, with: .color(cream.opacity(0.85)), lineWidth: 0.9)
                }
                for index in -2...2 {  // Tail.
                    let root = CGPoint(x: 179, y: 262), length = 118 - 14 * abs(Double(index))
                    draw(feather(root: root, turn: .pi + Double(index) * 0.2, length: length, width: 13), teal, index.isMultiple(of: 2) ? coral : gold, from: root, length: length)
                }
                for side in [-1.0, 1.0] {
                    let root = CGPoint(x: 179 + side * 11, y: 228)
                    for index in 0..<9 {  // Long feathers.
                        let part = Double(index) / 8, length = 172 - 66 * part
                        draw(feather(root: root, turn: side * (0.32 + 1.62 * part), length: length, width: 17), night, index.isMultiple(of: 2) ? teal : sky, from: root, length: length)
                    }
                    for index in 0..<7 {  // The short ones on top.
                        let part = Double(index) / 6, length = 96 - 34 * part
                        draw(feather(root: root, turn: side * (0.42 + 1.45 * part), length: length, width: 13), coral, gold, from: root, length: length)
                    }
                }
                for index in -1...1 {  // Crest.
                    let root = CGPoint(x: 174, y: 178)
                    draw(feather(root: root, turn: -0.65 + Double(index) * 0.35, length: 34, width: 6), night, sky, from: root, length: 34)
                }
                let beak = Path { path in
                    path.move(to: CGPoint(x: 190, y: 176))
                    path.addLine(to: CGPoint(x: 246, y: 171))
                    path.addLine(to: CGPoint(x: 189, y: 191))
                    path.closeSubpath()
                }
                context.fill(beak, with: .color(gold))
                context.stroke(beak, with: .color(night), lineWidth: 1)
                let body = Path { path in
                    path.move(to: CGPoint(x: 179, y: 284))
                    path.addCurve(to: CGPoint(x: 161, y: 183), control1: CGPoint(x: 142, y: 250), control2: CGPoint(x: 158, y: 214))
                    path.addArc(center: CGPoint(x: 179, y: 183), radius: 18, startAngle: .degrees(180), endAngle: .degrees(0), clockwise: false)
                    path.addCurve(to: CGPoint(x: 179, y: 284), control1: CGPoint(x: 200, y: 214), control2: CGPoint(x: 216, y: 250))
                }
                context.fill(body, with: .linearGradient(Gradient(colors: [teal, night]), startPoint: CGPoint(x: 179, y: 165), endPoint: CGPoint(x: 179, y: 284)))
                context.stroke(body, with: .color(cream.opacity(0.9)), lineWidth: 1)
                context.fill(feather(root: CGPoint(x: 179, y: 274), turn: 0, length: 76, width: 17), with: .color(cream))
                context.fill(feather(root: CGPoint(x: 179, y: 274), turn: 0, length: 52, width: 10), with: .color(coral))
                context.fill(Path(ellipseIn: CGRect(x: 182, y: 175, width: 9, height: 9)), with: .color(cream))
                context.fill(Path(ellipseIn: CGRect(x: 184.5, y: 177, width: 5, height: 5)), with: .color(ink))
            })
    }

    static var lettering: AnyView {
        AnyView(
            ZStack {
                VStack(spacing: 4) {
                    Text("Halcyon").font(.system(size: 34, weight: .bold, design: .serif)).tracking(1).foregroundStyle(cream)
                    Text("KEEPER OF THE NINTH TIDE").font(.system(size: 9.5, weight: .semibold)).tracking(2.6).foregroundStyle(gold)
                    Text("Where she nests, storms forget their names.")
                        .font(.system(size: 11, design: .serif).italic()).foregroundStyle(cream.opacity(0.85)).padding(.top, 3)
                }
                .position(x: 179, y: 432)
                Text("IX").font(.system(size: 17, weight: .bold, design: .serif)).foregroundStyle(cream)
                    .frame(width: 38, height: 38)
                    .background(ink, in: .circle)
                    .overlay { Circle().stroke(gold, lineWidth: 1).padding(3) }
                    .position(x: 34, y: 34)
                HStack(spacing: 3) {
                    ForEach(0..<3, id: \.self) { _ in Rectangle().fill(ink).frame(width: 7, height: 7).rotationEffect(.degrees(45)).padding(2) }
                }
                .position(x: 322, y: 28)
                HStack {
                    Text("STILL WATERS")
                    Spacer()
                    Text("09 / 24")
                }
                .font(.system(size: 7.5, weight: .bold)).tracking(1.4).foregroundStyle(ink)
                .frame(width: 310)
                .position(x: 179, y: 492)
            })
    }

    static var back: AnyView {
        AnyView(
            ZStack {
                Canvas { context, _ in
                    scales(
                        &context, rows: -2..<34, top: 0,
                        tones: [
                            Color(red: 0.42, green: 0.36, blue: 0.60), Color(red: 0.07, green: 0.07, blue: 0.24),
                            Color(red: 0.30, green: 0.27, blue: 0.52), Color(red: 0.05, green: 0.05, blue: 0.19),
                        ], radius: 32)
                }
                Rectangle().strokeBorder(ink, lineWidth: 16)
                RoundedRectangle(cornerRadius: 12).stroke(gold, lineWidth: 1.6).padding(15)
                RoundedRectangle(cornerRadius: 9).stroke(gold.opacity(0.6), lineWidth: 0.8).padding(20)
                Circle().fill(ink).frame(width: 214)
                Circle().stroke(gold, lineWidth: 2).frame(width: 206)
                Circle().stroke(gold, style: StrokeStyle(lineWidth: 6, dash: [1.5, 7])).frame(width: 190)
                Canvas { context, _ in
                    for index in 0..<16 {
                        let turn = Double(index) / 16 * 2 * .pi, root = CGPoint(x: 179, y: 250)
                        let path = feather(root: root, turn: turn, length: index.isMultiple(of: 2) ? 82 : 60, width: 13)
                        context.fill(path, with: .color(index.isMultiple(of: 2) ? Color(red: 0.95, green: 0.50, blue: 0.42) : Color(red: 0.20, green: 0.66, blue: 0.70)))
                        context.stroke(path, with: .color(cream), lineWidth: 1)
                    }
                }
                Circle().fill(cream).frame(width: 34)
                Circle().fill(ink).frame(width: 26)
                Circle().fill(gold).frame(width: 12)
                ForEach([92.0, 408.0], id: \.self) { y in
                    Text("STILL WATERS").font(.system(size: 17, weight: .bold, design: .serif)).tracking(5).foregroundStyle(cream)
                        .padding(.horizontal, 16).padding(.vertical, 7)
                        .background(ink, in: .capsule).overlay { Capsule().stroke(gold, lineWidth: 1.2) }
                        .position(x: 179, y: y)
                }
            })
    }
}

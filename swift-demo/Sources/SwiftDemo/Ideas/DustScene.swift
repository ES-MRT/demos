import MetalKit

/// One picture on its way to dust, or back. Its grains have no memory: the shader works out where each one is
/// from the time alone, so running the clock backwards puts the picture together again.
struct DustCloud {
    let id: Int
    /// In points, from the top left corner of the stage.
    var frame: CGRect
    /// 1 blows to the right, -1 to the left.
    let wind: Float
    fileprivate let texture: MTLTexture
    private(set) var time: Float
    private(set) var isReturning: Bool

    /// The last grain leaves after `sweep` seconds and lives for `life` seconds at most.
    static let sweep: Float = 1.15
    static let life: Float = 2.1
    static let duration = sweep + life

    init(id: Int, frame: CGRect, wind: Float, texture: MTLTexture, isReturning: Bool) {
        self.id = id
        self.frame = frame
        self.wind = wind
        self.texture = texture
        self.isReturning = isReturning
        time = isReturning ? Self.duration : 0
    }

    var isDone: Bool { isReturning ? time <= 0 : time >= Self.duration }

    mutating func turn(back: Bool) { isReturning = back }

    /// Coming back is quicker: the user is waiting for the message.
    mutating func advance(_ delta: Float) {
        time = min(max(time + (isReturning ? -2.2 : 1) * delta, 0), Self.duration)
    }
}

final class DustScene: MetalScene {
    private struct Grains {
        var stage: SIMD2<Float>
        var origin: SIMD2<Float>
        var cells: SIMD2<UInt32>
        var cell: Float
        var scale: Float
        var time: Float
        var wind: Float
        var sweep: Float
        var seed: Float
    }

    private(set) var clouds: [DustCloud] = []
    /// `isBack` is true when the message has come back whole, `isLast` when there is nothing left to draw.
    var onFinish: (_ id: Int, _ isBack: Bool, _ isLast: Bool) -> Void = { _, _, _ in }

    private var device: MTLDevice?
    private var pipeline: MTLRenderPipelineState?

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shaders)
        pipeline = try gpu.render(library, vertex: "grain", fragment: "grainColor", blending: true)
        device = gpu.device
    }

    /// Returns false if the picture cannot become a texture; then there is no effect.
    func add(_ image: CGImage, id: Int, frame: CGRect, wind: Float, isReturning: Bool) -> Bool {
        guard let device, let texture = Self.texture(image, device: device) else { return false }
        clouds.removeAll { $0.id == id }
        clouds.append(DustCloud(id: id, frame: frame, wind: wind, texture: texture, isReturning: isReturning))
        return true
    }

    /// Turns a cloud that is still in the air around. False if there is none.
    func turn(_ id: Int, back: Bool) -> Bool {
        guard let index = clouds.firstIndex(where: { $0.id == id }) else { return false }
        clouds[index].turn(back: back)
        return true
    }

    /// A message on its way back lands where the list has put it by now.
    func move(_ id: Int, to frame: CGRect) {
        guard let index = clouds.firstIndex(where: { $0.id == id && $0.isReturning }) else { return }
        clouds[index].frame = frame
    }

    private static func texture(_ image: CGImage, device: MTLDevice) -> MTLTexture? {
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: GPU.pixelFormat, width: image.width, height: image.height, mipmapped: false)
        let info = CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue
        guard let texture = device.makeTexture(descriptor: descriptor),
            let space = CGColorSpace(name: CGColorSpace.sRGB),
            let context = CGContext(
                data: nil, width: image.width, height: image.height, bitsPerComponent: 8, bytesPerRow: 0,
                space: space, bitmapInfo: info)
        else { return nil }
        context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        guard let data = context.data else { return nil }
        texture.replace(
            region: MTLRegionMake2D(0, 0, image.width, image.height), mipmapLevel: 0, withBytes: data,
            bytesPerRow: context.bytesPerRow)
        return texture
    }

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let pass = view.currentRenderPassDescriptor, view.bounds.width > 0 else { return }
        let scale = view.drawableSize.width / view.bounds.width
        draw(size: view.drawableSize, scale: scale, pass: pass, commands: commands, delta: delta)
    }

    func draw(size: CGSize, scale: CGFloat, pass: MTLRenderPassDescriptor, commands: MTLCommandBuffer, delta: Float) {
        guard let pipeline, let encoder = commands.makeRenderCommandEncoder(descriptor: pass) else { return }
        encoder.setRenderPipelineState(pipeline)
        for index in clouds.indices {
            clouds[index].advance(delta)
            let cloud = clouds[index]
            // One grain a pixel for small pictures; larger ones get coarser grains instead of more.
            let pixels = Double(cloud.texture.width * cloud.texture.height)
            let cell = max(1, Int((pixels / 250_000).squareRoot().rounded(.up)))
            var grains = Grains(
                stage: SIMD2(Float(size.width), Float(size.height)),
                origin: SIMD2(Float((cloud.frame.minX * scale).rounded()), Float((cloud.frame.minY * scale).rounded())),
                cells: SIMD2(
                    UInt32((cloud.texture.width + cell - 1) / cell), UInt32((cloud.texture.height + cell - 1) / cell)),
                cell: Float(cell), scale: Float(scale), time: cloud.time, wind: cloud.wind, sweep: DustCloud.sweep,
                seed: Float(cloud.id))
            encoder.setVertexBytes(&grains, length: MemoryLayout<Grains>.stride, index: 0)
            encoder.setFragmentBytes(&grains, length: MemoryLayout<Grains>.stride, index: 0)
            encoder.setVertexTexture(cloud.texture, index: 0)
            encoder.setFragmentTexture(cloud.texture, index: 0)
            encoder.drawPrimitives(type: .point, vertexStart: 0, vertexCount: Int(grains.cells.x * grains.cells.y))
        }
        encoder.endEncoding()

        let done = clouds.filter(\.isDone)
        guard !done.isEmpty else { return }
        clouds.removeAll(where: \.isDone)
        // Not during a view update: the page changes its state in response.
        Task { for cloud in done { onFinish(cloud.id, cloud.isReturning, clouds.isEmpty) } }
    }

    static let shaders = """
        struct Grains {
            float2 stage, origin;
            uint2 cells;
            float cell, scale, time, wind, sweep, seed;
        };
        struct Grain {
            float4 position [[position]];
            float size [[point_size]];
            float2 corner [[flat]];
            float alpha [[flat]];
            float flight [[flat]];
        };

        float chance(uint n) {
            n = (n ^ 61u) ^ (n >> 16); n *= 9u; n ^= n >> 4; n *= 0x27d4eb2du; n ^= n >> 15;
            return float(n) / 4294967296.0;
        }
        float knot(int2 p) { return chance(uint(p.x) * 73856093u ^ uint(p.y) * 19349663u); }
        float noise(float2 p) {
            int2 i = int2(floor(p));
            float2 f = fract(p);
            f = f * f * f * (f * (f * 6 - 15) + 10);
            return mix(mix(knot(i), knot(i + int2(1, 0)), f.x),
                       mix(knot(i + int2(0, 1)), knot(i + int2(1, 1)), f.x), f.y);
        }
        // The curl of a noise field: air that turns, but gathers nowhere.
        float2 breeze(float2 p) {
            const float e = 0.08;
            return float2(noise(p + float2(0, e)) - noise(p - float2(0, e)),
                          noise(p - float2(e, 0)) - noise(p + float2(e, 0))) / (2 * e);
        }

        vertex Grain grain(uint id [[vertex_id]], constant Grains& g [[buffer(0)]],
                           texture2d<float> picture [[texture(0)]]) {
            uint2 place = uint2(id % g.cells.x, id / g.cells.x);
            float2 corner = float2(place) * g.cell;
            // Everything about the flight is in points, so it looks the same on every display.
            float2 home = (corner + g.cell * 0.5) / g.scale;
            uint key = id * 7u + uint(g.seed) * 1013u;
            float a = chance(key), b = chance(key + 1u), c = chance(key + 2u);

            // The end that the wind blows towards goes first, along a ragged edge with strays ahead of it.
            float along = float(place.x) / float(g.cells.x);
            if (g.wind > 0) along = 1 - along;
            float ragged = 0.65 * noise(home / 26 + g.seed) + 0.35 * noise(home / 9 + g.seed);
            float leaves = g.sweep * saturate(0.58 * along + 0.27 * ragged + 0.15 * a * a);
            float life = 0.75 + 0.75 * noise(home / 17 + 40 + g.seed) + 0.6 * b * b;
            float age = g.time - leaves;
            float progress = saturate(age / life);

            // Walk the path in a few steps: the grain picks up the wind and is turned by the air it passes.
            float2 path = home;
            float t = max(age, 0.0);
            if (t > 0) {
                const int steps = 9;
                float dt = t / steps;
                for (int i = 0; i < steps; i++) {
                    float now = (i + 0.5) * dt;
                    float push = smoothstep(0.0, 0.9, now);
                    float2 air = breeze(path / 62 + float2(-g.wind * now * 0.5, now * 0.25) + g.seed) * 62
                               + breeze(path / 21 + now * 0.4) * 16;
                    path += (float2(g.wind * (30 + 105 * push * (0.6 + 0.8 * c)), -44 * push * (0.4 + c)) + air * (0.35 + 1.25 * push)) * dt;
                }
                float turn = a * 6.283;
                path += float2(cos(turn), sin(turn)) * 7 * c * min(t, 1.0);
            }

            Grain out;
            out.flight = smoothstep(0.0, 0.12, t);
            // At rest a grain is exactly its square of the picture. In the air it is round, has its own size and wears off.
            float flying = max(g.scale * (0.85 + 1.4 * b * b * b), 1.0) * (1 - 0.6 * progress);
            float size = mix(g.cell, flying, out.flight);
            float2 at = t > 0 ? path * g.scale : corner + g.cell * 0.5;
            at += g.origin;
            out.position = float4(at.x / g.stage.x * 2 - 1, 1 - at.y / g.stage.y * 2, 0, 1);
            // Below one pixel a grain gets fainter instead of smaller.
            out.size = max(size, 1.0);
            out.alpha = (1 - smoothstep(0.55, 1.0, progress)) * min(size * size, 1.0);
            out.corner = corner;
            uint2 middle = min(uint2(corner + g.cell * 0.5), uint2(picture.get_width(), picture.get_height()) - 1);
            if (out.alpha <= 0 || (g.cell < 2 && picture.read(middle).a <= 0)) out.position = float4(-3, -3, 0, 1);
            return out;
        }

        fragment float4 grainColor(Grain in [[stage_in]], float2 spot [[point_coord]],
                                   constant Grains& g [[buffer(0)]], texture2d<float> picture [[texture(0)]]) {
            uint2 last = uint2(picture.get_width(), picture.get_height()) - 1;
            float4 color = picture.read(min(uint2(in.corner + spot * g.cell), last));
            float round = 1 - smoothstep(0.35, 0.5, length(spot - 0.5));
            return color * in.alpha * mix(1.0, in.size > 1.5 ? round : 1.0, in.flight);
        }
        """
}

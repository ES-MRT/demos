import MetalKit
import Observation

/// 2D global illumination with radiance cascades, after Alexander Sannikov.
/// Coordinates of the drawing: (0, 0) is the middle, and a box of 1.6 by 1 always fits the view.
@Observable
final class LightTableScene: MetalScene {
    /// A thick line with round ends. Four vectors, laid out as in the shader.
    struct Stamp: Equatable {
        var ends: SIMD4<Float>
        /// Emitted light. A wall emits nothing.
        var light: SIMD4<Float> = .zero
        /// Radius, and 1 to erase.
        var shape: SIMD4<Float>

        init(from start: SIMD2<Float>, to end: SIMD2<Float>, radius: Float, light: SIMD3<Float> = .zero, erases: Bool = false) {
            ends = SIMD4(lowHalf: start, highHalf: end)
            self.light = SIMD4(light, 0)
            shape = SIMD4(radius, erases ? 1 : 0, 0, 0)
        }
        var erases: Bool { shape.y > 0 }
    }

    private(set) var stamps = LightTableScene.preset
    /// The two lights that wander through the preset.
    var hasWanderers = true { didSet { unsettle() } }
    private var history: [(stamps: [Stamp], hasWanderers: Bool)] = []
    var canUndo: Bool { !history.isEmpty }

    @ObservationIgnored var isMoving = true
    /// Light from outside the picture.
    @ObservationIgnored var sky = SIMD3<Float>.zero { didSet { if sky != oldValue { unsettle() } } }

    // MARK: Drawing

    func beginStroke() {
        history.append((stamps, hasWanderers))
        if history.count > 50 { history.removeFirst() }
    }

    func add(_ stamp: Stamp) {
        stamps.append(stamp)
        unsettle()
    }

    func undo() {
        guard let last = history.popLast() else { return }
        replace(with: last.stamps, wanderers: last.hasWanderers)
    }

    func clear() {
        beginStroke()
        replace(with: [], wanderers: false)
    }

    func reset() {
        beginStroke()
        replace(with: Self.preset, wanderers: true)
    }

    private func replace(with stamps: [Stamp], wanderers: Bool) {
        self.stamps = stamps
        hasWanderers = wanderers
        drawnStamps = nil
    }

    private func unsettle() { framesToSettle = 24 }

    /// Points of the view (from the top left corner) for one unit of the drawing.
    static func scale(for size: SIMD2<Float>) -> Float { max(min(size.x / 1.6, size.y), 1) }

    static func place(_ point: CGPoint, in size: CGSize) -> SIMD2<Float> {
        let size = SIMD2(Float(size.width), Float(size.height))
        return (SIMD2(Float(point.x), Float(point.y)) - size / 2) / scale(for: size)
    }

    // MARK: The preset

    private static func arc(
        around center: SIMD2<Float>, radius: Float, degrees: ClosedRange<Float>, width: Float, light: SIMD3<Float> = .zero
    ) -> [Stamp] {
        let count = 18
        let points = (0...count).map { index in
            let angle = (degrees.lowerBound + (degrees.upperBound - degrees.lowerBound) * Float(index) / Float(count)) * .pi / 180
            return center + radius * SIMD2(cos(angle), sin(angle))
        }
        return zip(points, points.dropFirst()).map { Stamp(from: $0, to: $1, radius: width, light: light) }
    }

    static let preset: [Stamp] = {
        // A lantern: slats around a lamp, turned a little like the blades of a shutter.
        var stamps = (0..<16).map { index in
            let angle = Float(index) / 16 * 2 * .pi
            return Stamp(
                from: 0.185 * SIMD2(cos(angle), sin(angle)), to: 0.265 * SIMD2(cos(angle + 0.16), sin(angle + 0.16)),
                radius: 0.0075)
        }
        // A blue neon crescent behind columns.
        stamps += arc(around: [-0.60, -0.10], radius: 0.13, degrees: 100...290, width: 0.008, light: [0.05, 0.45, 2.6])
        for (x, y) in [(-0.44, -0.24), (-0.40, -0.15), (-0.39, -0.05), (-0.41, 0.05)] as [(Float, Float)] {
            stamps.append(Stamp(from: [x, y], to: [x, y], radius: 0.015))
        }
        // A colonnade that a red lamp walks behind.
        for index in 0..<7 {
            let y = -0.33 + 0.11 * Float(index)
            stamps.append(Stamp(from: [0.50, y], to: [0.50, y + 0.035], radius: 0.011))
        }
        // Two shelters, and a green lamp under one of them.
        stamps += arc(around: [-0.34, 0.36], radius: 0.13, degrees: 195...345, width: 0.009)
        stamps.append(Stamp(from: [-0.36, 0.34], to: [-0.32, 0.34], radius: 0.010, light: [0.1, 3.6, 1.5]))
        stamps += arc(around: [0.22, -0.52], radius: 0.16, degrees: 35...145, width: 0.009)
        return stamps
    }()

    static func wanderers(at time: Float) -> [Stamp] {
        let lamp = 0.075 * SIMD2(cos(time * 0.37), sin(time * 0.53))
        let walker = SIMD2<Float>(0.66 + 0.03 * sin(time * 0.31), 0.02 + 0.27 * sin(time * 0.23))
        return [
            Stamp(from: lamp, to: lamp, radius: 0.026, light: [9, 3.6, 0.8]),
            Stamp(from: walker, to: walker, radius: 0.021, light: [8, 0.35, 1.7]),
        ]
    }

    // MARK: Metal

    private struct Pipelines {
        let paint, erase, composite: MTLRenderPipelineState
        let seed, flood, distance, cascade: MTLComputePipelineState
    }

    private struct Textures {
        let canvas, scene: MTLTexture
        var seeds: [MTLTexture]
        let distance: MTLTexture
        let cascades: [MTLTexture]
        var light: [MTLTexture]
        let drawable: SIMD2<Int>
        let probes: SIMD2<Int>
        /// Probes for one pixel of the drawable.
        let density: Float
        /// Pixels for one unit of the drawing.
        let scale: Float
    }

    private struct Uniforms {
        var view: SIMD4<Float>  // Size in pixels, pixels per unit, probes per pixel.
        var sky: SIMD4<Float>  // Light, points per pixel.
        var cascade: SIMD4<Int32>  // Index, count, size of the probe grid.
    }

    @ObservationIgnored private var gpu: GPU?
    @ObservationIgnored private var pipelines: Pipelines?
    @ObservationIgnored private var textures: Textures?
    /// How many stamps the canvas holds; nil if it has to be drawn anew.
    @ObservationIgnored private var drawnStamps: Int?
    @ObservationIgnored private var framesToSettle = 24
    @ObservationIgnored private var isOddFrame = false
    @ObservationIgnored private var time: Float = 2.2

    static let cascadeCount = 6  // 4^6 / 3 = 1365 probes: longer than any diagonal below.
    static let mostProbes: Float = 260_000

    /// The probe grid: a whole number of the widest probes, with a cap that keeps the cost even.
    static func probes(for pixels: SIMD2<Float>, backing: Float) -> (size: SIMD2<Int>, density: Float) {
        let density = min(1 / backing, (mostProbes / (pixels.x * pixels.y)).squareRoot())
        let block = Float(1 << (cascadeCount - 1))
        let blocks = (pixels * density / block).rounded(.up) * block
        return (SIMD2(Int(blocks.x), Int(blocks.y)), density)
    }

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shaders)
        let half = MTLPixelFormat.rgba16Float
        let erase = MTLRenderPipelineDescriptor()
        erase.vertexFunction = library.makeFunction(name: "stampVertex")
        erase.fragmentFunction = library.makeFunction(name: "stampFragment")
        guard let color = erase.colorAttachments[0] else { throw GPUError.missing("color attachment") }
        color.pixelFormat = half
        color.isBlendingEnabled = true
        color.sourceRGBBlendFactor = .zero
        color.sourceAlphaBlendFactor = .zero
        color.destinationRGBBlendFactor = .oneMinusSourceAlpha
        color.destinationAlphaBlendFactor = .oneMinusSourceAlpha
        pipelines = Pipelines(
            paint: try gpu.render(library, vertex: "stampVertex", fragment: "stampFragment", format: half, blending: true),
            erase: try gpu.device.makeRenderPipelineState(descriptor: erase),
            composite: try gpu.render(library, fragment: "composite"),
            seed: try gpu.compute(library, "seedFlood"), flood: try gpu.compute(library, "jumpFlood"),
            distance: try gpu.compute(library, "distanceField"), cascade: try gpu.compute(library, "gather"))
        self.gpu = gpu
        textures = nil
    }

    private func makeTextures(_ gpu: GPU, drawable: SIMD2<Int>, backing: Float) throws -> Textures {
        let pixels = SIMD2<Float>(Float(drawable.x), Float(drawable.y))
        let grid = Self.probes(for: pixels, backing: backing)
        func layer(_ format: MTLPixelFormat) throws -> MTLTexture { try gpu.texture(grid.size.x, grid.size.y, format) }
        return Textures(
            canvas: try gpu.texture(drawable.x, drawable.y, .rgba16Float),
            scene: try gpu.texture(drawable.x, drawable.y, .rgba16Float),
            seeds: [try layer(.rg16Uint), try layer(.rg16Uint)], distance: try layer(.r16Float),
            cascades: [try layer(.rgba16Float), try layer(.rgba16Float)],
            light: [try layer(.rgba16Float), try layer(.rgba16Float)],
            drawable: drawable, probes: grid.size, density: grid.density, scale: Self.scale(for: pixels))
    }

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let gpu, let pipelines else { return }
        let drawable = SIMD2(Int(view.drawableSize.width), Int(view.drawableSize.height))
        let backing = Float(view.drawableSize.width / max(view.bounds.width, 1))
        if textures?.drawable != drawable {
            textures = try? makeTextures(gpu, drawable: drawable, backing: backing)
            drawnStamps = nil
        }
        guard var textures else { return }
        if isMoving { time += delta }
        if drawnStamps == nil { framesToSettle = 24 }

        var uniforms = Uniforms(
            view: SIMD4(Float(drawable.x), Float(drawable.y), textures.scale, textures.density),
            sky: SIMD4(sky, 1 / backing),
            cascade: SIMD4(0, Int32(Self.cascadeCount), Int32(textures.probes.x), Int32(textures.probes.y)))

        // Light only has to be gathered again when something changed, plus some frames for its bounces.
        // The lamps wander so slowly that every other frame is enough for them.
        isOddFrame.toggle()
        if framesToSettle > 0 || (hasWanderers && isMoving && isOddFrame) {
            framesToSettle = max(framesToSettle - 1, 0)
            paint(stamps[(drawnStamps ?? 0)...], on: textures.canvas, clears: drawnStamps == nil, uniforms, commands)
            drawnStamps = stamps.count
            if let blit = commands.makeBlitCommandEncoder() {
                blit.copy(from: textures.canvas, to: textures.scene)
                blit.endEncoding()
            }
            if hasWanderers { paint(Self.wanderers(at: time)[...], on: textures.scene, clears: false, uniforms, commands) }
            illuminate(&textures, pipelines, &uniforms, commands)
            self.textures = textures
        }

        guard let pass = view.currentRenderPassDescriptor, let encoder = commands.makeRenderCommandEncoder(descriptor: pass)
        else { return }
        encoder.setRenderPipelineState(pipelines.composite)
        encoder.setFragmentBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 0)
        encoder.setFragmentTexture(textures.scene, index: 0)
        encoder.setFragmentTexture(textures.light[0], index: 1)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.endEncoding()
    }

    private func paint(
        _ stamps: ArraySlice<Stamp>, on target: MTLTexture, clears: Bool, _ uniforms: Uniforms, _ commands: MTLCommandBuffer
    ) {
        guard clears || !stamps.isEmpty, let pipelines else { return }
        let pass = MTLRenderPassDescriptor()
        pass.colorAttachments[0].texture = target
        pass.colorAttachments[0].loadAction = clears ? .clear : .load
        pass.colorAttachments[0].storeAction = .store
        pass.colorAttachments[0].clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
        guard let encoder = commands.makeRenderCommandEncoder(descriptor: pass) else { return }
        defer { encoder.endEncoding() }
        let list = Array(stamps)
        guard !list.isEmpty,
            let buffer = gpu?.device.makeBuffer(bytes: list, length: MemoryLayout<Stamp>.stride * list.count)
        else { return }
        var uniforms = uniforms
        encoder.setVertexBuffer(buffer, offset: 0, index: 0)
        encoder.setVertexBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 1)
        // Runs of paint and of eraser, in the order they were made.
        var start = 0
        while start < list.count {
            let end = list[start...].firstIndex { $0.erases != list[start].erases } ?? list.count
            encoder.setRenderPipelineState(list[start].erases ? pipelines.erase : pipelines.paint)
            encoder.drawPrimitives(
                type: .triangleStrip, vertexStart: 0, vertexCount: 4, instanceCount: end - start, baseInstance: start)
            start = end
        }
    }

    private func illuminate(
        _ textures: inout Textures, _ pipelines: Pipelines, _ uniforms: inout Uniforms, _ commands: MTLCommandBuffer
    ) {
        guard let encoder = commands.makeComputeCommandEncoder() else { return }
        let grid = MTLSize(width: textures.probes.x, height: textures.probes.y, depth: 1)
        func run(_ pipeline: MTLComputePipelineState, _ inputs: [MTLTexture]) {
            encoder.setComputePipelineState(pipeline)
            encoder.setTextures(inputs, range: 0..<inputs.count)
            encoder.dispatchThreads(grid, threadsPerThreadgroup: MTLSize(width: 8, height: 8, depth: 1))
        }
        encoder.setBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 0)
        run(pipelines.seed, [textures.scene, textures.seeds[0]])
        var jump = Int32(max(textures.probes.x, textures.probes.y).nextPowerOf2 / 2)
        while jump > 0 {
            encoder.setBytes(&jump, length: 4, index: 1)
            run(pipelines.flood, textures.seeds)
            textures.seeds.swapAt(0, 1)
            jump /= 2
        }
        run(pipelines.distance, [textures.seeds[0], textures.distance])
        // From the far light to the near one. The last pass writes the picture's light.
        for index in (0..<Self.cascadeCount).reversed() {
            uniforms.cascade.x = Int32(index)
            encoder.setBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 0)
            let output = index == 0 ? textures.light[1] : textures.cascades[index % 2]
            run(
                pipelines.cascade,
                [textures.scene, textures.distance, textures.cascades[(index + 1) % 2], textures.light[0], output])
        }
        encoder.endEncoding()
        textures.light.swapAt(0, 1)
    }

    static let shaders = """
        struct Uniforms { float4 view; float4 sky; int4 cascade; };
        struct Stamp { float4 ends; float4 light; float4 shape; };
        constant float tau = 6.28318530718;
        constexpr sampler smooth(filter::linear, address::clamp_to_edge);

        // MARK: The drawing: each stamp is a quad around a capsule.
        struct StampPixel { float4 position [[position]]; float2 place; uint id [[flat]]; float4 light [[flat]];
                            float4 ends [[flat]]; float radius [[flat]]; };

        vertex StampPixel stampVertex(uint corner [[vertex_id]], uint id [[instance_id]],
                                      constant Stamp *stamps [[buffer(0)]], constant Uniforms &u [[buffer(1)]]) {
            Stamp stamp = stamps[id];
            float4 ends = stamp.ends * u.view.z + u.view.xyxy / 2;
            float radius = max(stamp.shape.x * u.view.z, 2.0);
            float2 low = min(ends.xy, ends.zw) - radius - 1, high = max(ends.xy, ends.zw) + radius + 1;
            float2 place = mix(low, high, float2(corner & 1, corner >> 1));
            float2 uv = place / u.view.xy;
            return { float4(uv.x * 2 - 1, 1 - uv.y * 2, 0, 1), place, id, stamp.light, ends, radius };
        }

        fragment float4 stampFragment(StampPixel in [[stage_in]]) {
            float2 line = in.ends.zw - in.ends.xy, offset = in.place - in.ends.xy;
            float along = saturate(dot(offset, line) / max(dot(line, line), 1e-4));
            float depth = in.radius - length(offset - line * along);
            float cover = saturate(depth + 0.5);
            // Hotter in the middle, like a tube.
            return float4(in.light.rgb * mix(0.55, 1.35, saturate(depth / in.radius)), 1) * cover;
        }

        // MARK: Distance to the nearest thing, by jump flooding.
        constant uint nowhere = 65535;

        kernel void seedFlood(texture2d<float> scene [[texture(0)]], texture2d<uint, access::write> seeds [[texture(1)]],
                              constant Uniforms &u [[buffer(0)]], uint2 id [[thread_position_in_grid]]) {
            float2 pixel = (float2(id) + 0.5) / u.view.w;
            bool solid = all(pixel < u.view.xy) && scene.sample(smooth, pixel / u.view.xy, level(0)).a > 0.5;
            seeds.write(uint4(solid ? id : uint2(nowhere), 0, 0), id);
        }

        kernel void jumpFlood(texture2d<uint> from [[texture(0)]], texture2d<uint, access::write> to [[texture(1)]],
                              constant int &jump [[buffer(1)]], uint2 id [[thread_position_in_grid]]) {
            int2 size = int2(from.get_width(), from.get_height());
            uint2 best = uint2(nowhere);
            float nearest = INFINITY;
            for (int i = 0; i < 9; i++) {
                int2 place = int2(id) + int2(i % 3 - 1, i / 3 - 1) * jump;
                if (any(place < 0) || any(place >= size)) continue;
                uint2 seed = from.read(uint2(place)).xy;
                if (seed.x == nowhere) continue;
                float away = distance_squared(float2(seed), float2(id));
                if (away < nearest) { nearest = away; best = seed; }
            }
            to.write(uint4(best, 0, 0), id);
        }

        kernel void distanceField(texture2d<uint> seeds [[texture(0)]], texture2d<float, access::write> field [[texture(1)]],
                                  uint2 id [[thread_position_in_grid]]) {
            uint2 seed = seeds.read(id).xy;
            field.write(float4(seed.x == nowhere ? 4000.0 : distance(float2(seed), float2(id))), id);
        }

        // MARK: Radiance cascades.
        // Cascade n has a probe every 2^n cells, 4^(n + 1) directions, and looks from (4^n - 1) / 3 to
        // (4^(n + 1) - 1) / 3 cells away. The texture is split into 2^n by 2^n tiles. A tile holds all probes
        // for one direction of the cascade below, as the average of the 4 directions that split it.
        struct Ray { float3 light; bool passes; };

        Ray march(float2 start, float2 end, texture2d<float> scene, texture2d<float> field, texture2d<float> before,
                  constant Uniforms &u) {
            float2 grid = float2(u.cascade.zw);
            float length = distance(start, end);
            float2 step = (end - start) / max(length, 1e-4);
            float gone = 0;
            for (int i = 0; i < 40 && gone < length; i++) {
                float2 place = start + step * gone;
                if (any(place < 0) || any(place > grid)) return { u.sky.rgb, false };
                float space = field.sample(smooth, place / grid, level(0)).r;
                if (space < 0.6) {
                    float4 thing = scene.sample(smooth, place / (u.view.xy * u.view.w), level(0));
                    // What this spot received in the last frame, just in front of it, bounces off.
                    float3 received = before.sample(smooth, (place - step * 2.5) / grid, level(0)).rgb;
                    return { thing.rgb / max(thing.a, 0.05) + received * 0.5, false };
                }
                gone += max(space - 0.4, 0.5);
            }
            return { float3(0), true };
        }

        float2 heading(int index, int count) {
            float angle = (float(index) + 0.5) * tau / float(count);
            return float2(cos(angle), sin(angle));
        }

        kernel void gather(texture2d<float> scene [[texture(0)]], texture2d<float> field [[texture(1)]],
                           texture2d<float> above [[texture(2)]], texture2d<float> before [[texture(3)]],
                           texture2d<float, access::write> output [[texture(4)]],
                           constant Uniforms &u [[buffer(0)]], uint2 id [[thread_position_in_grid]]) {
            int n = u.cascade.x;
            int tiles = 1 << n;
            int2 probes = u.cascade.zw / tiles, probe = int2(id) % probes, tile = int2(id) / probes;
            int parent = tile.x + tile.y * tiles, parents = tiles * tiles;
            float spacing = float(tiles);
            float near = float(parents - 1) / 3, far = float(4 * parents - 1) / 3;
            // All four rays leave from where the ray of the cascade below ended: no gaps, no leaks.
            float2 start = (float2(probe) + 0.5) * spacing + (n == 0 ? float2(0) : heading(parent, parents) * near);

            // The four probes above that surround this one.
            float2 inside = (float2(probe) + 0.5) / 2 - 0.5;
            int2 corner = int2(floor(inside)), widest = probes / 2 - 1;
            float2 share = inside - float2(corner);

            float3 sum = float3(0);
            for (int i = 0; i < 4; i++) {
                int direction = parent * 4 + i;
                float2 ahead = heading(direction, parents * 4);
                int2 tileAbove = int2(direction % (tiles * 2), direction / (tiles * 2)) * (probes / 2);
                // The bilinear fix: do not blend the four probes and then guess. Aim one ray at where each of
                // them starts to look, ask that probe alone, and blend the four finished answers.
                for (int j = 0; j < 4; j++) {
                    int2 side = int2(j & 1, j >> 1);
                    int2 other = clamp(corner + side, int2(0), widest);
                    float2 weight = mix(1 - share, share, float2(side));
                    float2 end = (float2(other) + 0.5) * spacing * 2 + ahead * far;
                    Ray ray = march(start, end, scene, field, before, u);
                    if (ray.passes) {
                        ray.light = n + 1 < u.cascade.y ? above.read(uint2(tileAbove + other)).rgb : u.sky.rgb;
                    }
                    sum += ray.light * weight.x * weight.y;
                }
            }
            output.write(float4(sum / 4, 1), id);
        }

        // MARK: The picture.
        float hash(float2 p) {
            float3 q = fract(float3(p.xyx) * 0.1031);
            q += dot(q, q.yzx + 33.33);
            return fract((q.x + q.y) * q.z);
        }

        fragment float4 composite(Pixel in [[stage_in]], texture2d<float> scene [[texture(0)]],
                                  texture2d<float> light [[texture(1)]], constant Uniforms &u [[buffer(0)]]) {
            float2 perProbe = 1 / float2(u.cascade.zw), place = in.position.xy * u.view.w * perProbe;
            float4 thing = scene.sample(smooth, in.uv);
            float3 received = light.sample(smooth, place).rgb;

            // The table: fine paper with a lattice of pin holes.
            float2 point = (in.position.xy - u.view.xy / 2) * u.sky.w;
            float2 cell = abs(fract(point / 26) - 0.5) * 26;
            float hole = smoothstep(1.3, 0.7, length(cell - 13 + 0.0));
            float3 table = received * (0.92 + 0.08 * hash(floor(in.position.xy))) * (1 - 0.45 * hole);

            // Walls catch the light at their rim.
            float3 rim = float3(0);
            for (int i = 0; i < 12; i++) {
                float2 way = heading(i, 12) * (i % 2 ? 2.5 : 5.0);
                rim += light.sample(smooth, place + way * perProbe).rgb / 12;
            }
            float3 solid = thing.rgb + (0.55 * rim + 0.004) * thing.a;

            float3 color = (table * (1 - thing.a) + solid) * 1.7;
            color = mix(color, float3(dot(color, float3(0.21, 0.72, 0.07))), 0.06);
            // A toe, as film has: shadows go deep and mixed light keeps its colour.
            color *= color / (color + 0.10);
            color = 1 - exp(-color);
            color = mix(12.92 * color, 1.055 * pow(max(color, 0.0031), 1 / 2.4) - 0.055, step(0.0031308, color));
            return float4(color + (hash(in.position.xy + 7) - 0.5) / 255, 1);
        }
        """
}

private extension Int {
    var nextPowerOf2: Int { self <= 1 ? 1 : 1 << (Int.bitWidth - (self - 1).leadingZeroBitCount) }
}

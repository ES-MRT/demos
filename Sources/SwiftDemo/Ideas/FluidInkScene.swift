import MetalKit
import MetalPerformanceShaders

/// Ink in water: a velocity field that is kept free of sources and sinks, and a pigment field that it carries.
/// Lengths are in stage heights, so the flow looks the same at every size and resolution.
final class FluidInkScene: MetalScene {
    /// A brush mark along a line: it drags the water towards `velocity` and leaves pigment.
    struct Splat {
        var from: SIMD2<Float>
        var to: SIMD2<Float>
        var velocity: SIMD2<Float>
        var radius: Float
        /// How much of the water's own motion the mark replaces, 0 to 1.
        var grip: Float
        /// The colour times the amount, and the amount.
        var pigment: SIMD4<Float>
    }

    private struct Water {
        var aspect: Float
        var delta: Float
        var swirl: Float
        var splats: UInt32 = 0
    }

    private struct Look {
        var aspect: Float
        var dark: Float
        var time: Float
    }

    /// Two textures: one is read while the other is written.
    private struct Pair {
        var read: MTLTexture
        var write: MTLTexture
        mutating func swap() { Swift.swap(&read, &write) }
    }

    /// Linear RGB of the inks in use.
    var inks: [SIMD3<Float>] = [SIMD3(0, 0.4, 0.8)]
    /// 0 to 1.
    var swirl: Float = 0.5
    var isDark = false
    var drawsByItself = true

    private var gpu: GPU?
    private var kernels: [String: MTLComputePipelineState] = [:]
    private var display: MTLRenderPipelineState?
    private var velocity, pressure, pigment: Pair?
    private var curl, divergence, small, glow, halo: MTLTexture?
    private var pending: [Splat] = []
    private var time: Float = 0
    private var aspect: Float = 1
    private var isWarm = false

    private static let gridHeight = 192
    private static let pigmentHeight = 960
    private static let pressurePasses = 24

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shaders)
        for name in ["resize", "splat", "findCurl", "confine", "findDivergence", "relax", "project", "advect"] {
            kernels[name] = try gpu.compute(library, name)
        }
        display = try gpu.render(library, fragment: "ink")
        self.gpu = gpu
    }

    // MARK: Input

    /// Moves the brush. Points and velocities are in stage heights, from the top left corner.
    func stroke(from: SIMD2<Float>, to: SIMD2<Float>, seconds: Float, amount: Float) {
        let velocity = (to - from) / max(seconds, 1 / 240)
        let speed = simd_length(velocity)
        pending.append(
            Splat(
                from: from, to: to, velocity: speed > 4 ? velocity * (4 / speed) : velocity,
                radius: 0.035, grip: 0.5, pigment: pigment(ink(at: time * 0.35), amount)))
    }

    /// Three jets out of one point: each rolls up into a pair of whirls.
    func drop(at point: SIMD2<Float>? = nil) {
        let point = point ?? SIMD2(.random(in: 0.2...0.8) * aspect, .random(in: 0.25...0.75))
        let color = inks.randomElement() ?? SIMD3(repeating: 0.5)
        let start = Float.random(in: 0...(2 * .pi))
        for jet in 0..<3 {
            let angle = start + Float(jet) * 2 * .pi / 3 + .random(in: -0.35...0.35)
            let way = SIMD2(cos(angle), sin(angle))
            pending.append(
                Splat(
                    from: point + way * 0.02, to: point + way * 0.07, velocity: way * Float.random(in: 1...1.8),
                    radius: 0.032, grip: 1, pigment: pigment(color, 0.9)))
        }
    }

    func clear() {
        pending = []
        pigment = nil
        velocity = nil
        pressure = nil
    }

    private func pigment(_ color: SIMD3<Float>, _ amount: Float) -> SIMD4<Float> { SIMD4(color, 1) * amount }

    private func ink(at position: Float) -> SIMD3<Float> {
        guard !inks.isEmpty else { return SIMD3(repeating: 0.5) }
        return inks[Int(position) % inks.count]
    }

    /// Where brush `index` is at `time`: slow curves that never repeat in step.
    static func idlePoint(_ index: Int, time: Float, aspect: Float) -> SIMD2<Float> {
        let phase = Float(index) * 2.4
        return SIMD2(
            (0.5 + 0.30 * sin(time * 0.59 + phase) + 0.13 * sin(time * 1.51 + phase * 2)) * aspect,
            0.5 + 0.27 * sin(time * 0.73 + phase * 1.7) + 0.13 * cos(time * 1.37 + phase))
    }

    private func idleSplats(delta: Float) -> [Splat] {
        (0..<4).map { index in
            let from = Self.idlePoint(index, time: time - delta, aspect: aspect)
            let to = Self.idlePoint(index, time: time, aspect: aspect)
            // Each brush lifts now and then, so the marks begin and end.
            let press = max(0, sin(time * 0.83 + Float(index) * 2.1))
            return Splat(
                from: from, to: to, velocity: (to - from) / delta * 3, radius: 0.011 + 0.013 * press,
                grip: 0.5 * press, pigment: pigment(ink(at: time * 0.16 + Float(index)), 6 * press * delta))
        }
    }

    // MARK: Frames

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let pass = view.currentRenderPassDescriptor else { return }
        draw(size: view.drawableSize, pass: pass, commands: commands, delta: view.isPaused ? 0 : delta)
    }

    func draw(size: CGSize, pass: MTLRenderPassDescriptor, commands: MTLCommandBuffer, delta: Float) {
        guard let gpu, let display, size.height > 0 else { return }
        do {
            try makeTextures(gpu, aspect: Float(size.width / size.height), commands: commands)
        } catch { return }
        if !isWarm {
            // The first frame shows a stage that has been drawn on for some seconds.
            isWarm = true
            let wasDrawing = drawsByItself
            drawsByItself = true
            for step in 0..<260 {
                if step % 80 == 20 { drop() }
                advance(commands, delta: 1 / 45)
            }
            drawsByItself = wasDrawing
        } else if delta > 0 {
            advance(commands, delta: delta)
        }
        guard let pigment, let small, let glow, let halo else { return }
        if isDark {
            // Light that spills over: two blurs of a small copy, one tight and one wide.
            run(commands, "resize", on: small, textures: [pigment.read, small])
            MPSImageGaussianBlur(device: gpu.device, sigma: 3)
                .encode(commandBuffer: commands, sourceTexture: small, destinationTexture: glow)
            MPSImageGaussianBlur(device: gpu.device, sigma: 14)
                .encode(commandBuffer: commands, sourceTexture: small, destinationTexture: halo)
        }
        guard let encoder = commands.makeRenderCommandEncoder(descriptor: pass) else { return }
        var look = Look(aspect: aspect, dark: isDark ? 1 : 0, time: time)
        encoder.setRenderPipelineState(display)
        encoder.setFragmentTextures([pigment.read, glow, halo], range: 0..<3)
        encoder.setFragmentBytes(&look, length: MemoryLayout<Look>.stride, index: 0)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.endEncoding()
    }

    /// The fields get a new size only when the shape of the stage has changed by a noticeable amount.
    private func makeTextures(_ gpu: GPU, aspect newAspect: Float, commands: MTLCommandBuffer) throws {
        aspect = newAspect
        let columns = max(4, min(40, Int((newAspect * 12).rounded())))
        let gridWidth = columns * Self.gridHeight / 12
        let width = columns * Self.pigmentHeight / 12
        func pair(_ width: Int, _ height: Int, _ format: MTLPixelFormat, from old: Pair?) throws -> Pair {
            let new = Pair(
                read: try gpu.texture(width, height, format), write: try gpu.texture(width, height, format))
            if let old {
                run(commands, "resize", on: new.read, textures: [old.read, new.read])
            } else {
                // New private textures hold whatever was in memory.
                let clear = MTLRenderPassDescriptor()
                clear.colorAttachments[0].texture = new.read
                clear.colorAttachments[0].loadAction = .clear
                clear.colorAttachments[0].clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
                clear.colorAttachments[0].storeAction = .store
                commands.makeRenderCommandEncoder(descriptor: clear)?.endEncoding()
            }
            return new
        }
        if velocity?.read.width != gridWidth {
            velocity = try pair(gridWidth, Self.gridHeight, .rg16Float, from: velocity)
            pressure = try pair(gridWidth, Self.gridHeight, .r16Float, from: pressure)
            curl = try gpu.texture(gridWidth, Self.gridHeight, .r16Float)
            divergence = try gpu.texture(gridWidth, Self.gridHeight, .r16Float)
        }
        if pigment?.read.width != width {
            pigment = try pair(width, Self.pigmentHeight, .rgba16Float, from: pigment)
            small = try gpu.texture(width / 5, Self.pigmentHeight / 5, .rgba16Float)
            glow = try gpu.texture(width / 5, Self.pigmentHeight / 5, .rgba16Float)
            halo = try gpu.texture(width / 5, Self.pigmentHeight / 5, .rgba16Float)
        }
    }

    private func advance(_ commands: MTLCommandBuffer, delta: Float) {
        guard var velocity, var pressure, var pigment, let curl, let divergence else { return }
        time += delta
        // Bytes sent with a command may be 4 KB at most.
        var splats = Array((pending + (drawsByItself ? idleSplats(delta: delta) : [])).prefix(64))
        pending = []
        var water = Water(aspect: aspect, delta: delta, swirl: swirl * 24, splats: UInt32(splats.count))

        guard let encoder = commands.makeComputeCommandEncoder() else { return }
        encoder.setBytes(&water, length: MemoryLayout<Water>.stride, index: 0)
        func run(_ name: String, _ textures: [MTLTexture], fades: Float = 0) {
            guard let kernel = kernels[name], let target = textures.last else { return }
            var fades = fades
            encoder.setBytes(&fades, length: 4, index: 2)
            dispatch(encoder, kernel, textures, target)
        }
        if !splats.isEmpty {
            encoder.setBytes(&splats, length: MemoryLayout<Splat>.stride * splats.count, index: 1)
            run("splat", [velocity.read, velocity.write])
            velocity.swap()
            run("splat", [pigment.read, pigment.write], fades: 1)
            pigment.swap()
        }
        run("findCurl", [velocity.read, curl])
        run("confine", [velocity.read, curl, velocity.write])
        velocity.swap()
        run("findDivergence", [velocity.read, divergence])
        for _ in 0..<Self.pressurePasses {
            run("relax", [pressure.read, divergence, pressure.write])
            pressure.swap()
        }
        run("project", [velocity.read, pressure.read, velocity.write])
        velocity.swap()
        run("advect", [velocity.read, velocity.read, velocity.write], fades: 0.35)
        velocity.swap()
        run("advect", [velocity.read, pigment.read, pigment.write], fades: 0.16)
        pigment.swap()
        encoder.endEncoding()
        self.velocity = velocity
        self.pressure = pressure
        self.pigment = pigment
    }

    private func run(_ commands: MTLCommandBuffer, _ name: String, on target: MTLTexture, textures: [MTLTexture]) {
        guard let kernel = kernels[name], let encoder = commands.makeComputeCommandEncoder() else { return }
        dispatch(encoder, kernel, textures, target)
        encoder.endEncoding()
    }

    private func dispatch(
        _ encoder: MTLComputeCommandEncoder, _ kernel: MTLComputePipelineState, _ textures: [MTLTexture],
        _ target: MTLTexture
    ) {
        encoder.setComputePipelineState(kernel)
        encoder.setTextures(textures, range: 0..<textures.count)
        encoder.dispatchThreads(
            MTLSize(width: target.width, height: target.height, depth: 1),
            threadsPerThreadgroup: MTLSize(width: 16, height: 16, depth: 1))
    }

    static let shaders = """
        constexpr sampler smooth(filter::linear, address::clamp_to_edge);
        typedef texture2d<float, access::sample> Field;
        typedef texture2d<float, access::write> Target;
        struct Water { float aspect, delta, swirl; uint splats; };
        struct Splat { float2 from, to, velocity; float radius, grip; float4 pigment; };

        float2 middle(uint2 cell, Target target) {
            return (float2(cell) + 0.5) / float2(target.get_width(), target.get_height());
        }
        // A cell and its neighbours; off the edge the last cell counts again.
        float2 look(Field field, uint2 cell, int x, int y) {
            int2 last = int2(field.get_width(), field.get_height()) - 1;
            return field.read(uint2(clamp(int2(cell) + int2(x, y), int2(0), last))).xy;
        }

        kernel void resize(Field source [[texture(0)]], Target target [[texture(1)]],
                           uint2 cell [[thread_position_in_grid]]) {
            target.write(source.sample(smooth, middle(cell, target)), cell);
        }

        // Brush marks. The water inside one is dragged along; pigment is added.
        kernel void splat(Field source [[texture(0)]], Target target [[texture(1)]],
                          constant Water& water [[buffer(0)]], constant Splat* splats [[buffer(1)]],
                          constant float& isPigment [[buffer(2)]], uint2 cell [[thread_position_in_grid]]) {
            float2 here = middle(cell, target) * float2(water.aspect, 1);
            float4 value = source.read(cell);
            for (uint i = 0; i < water.splats; i++) {
                constant Splat& mark = splats[i];
                float2 along = mark.to - mark.from;
                float t = saturate(dot(here - mark.from, along) / max(dot(along, along), 1e-9));
                float2 away = (here - mark.from - along * t) / mark.radius;
                float weight = exp(-dot(away, away));
                if (isPigment > 0) value += mark.pigment * weight;
                else value.xy = mix(value.xy, mark.velocity, weight * mark.grip);
            }
            target.write(value, cell);
        }

        // How fast the water turns at each cell.
        kernel void findCurl(Field velocity [[texture(0)]], Target target [[texture(1)]],
                             uint2 cell [[thread_position_in_grid]]) {
            float turn = look(velocity, cell, 1, 0).y - look(velocity, cell, -1, 0).y
                       - look(velocity, cell, 0, 1).x + look(velocity, cell, 0, -1).x;
            target.write(float4(turn * 0.5 * target.get_height()), cell);
        }

        // The coarse grid damps small whirls. This finds their centres and spins them up again.
        kernel void confine(Field velocity [[texture(0)]], Field curl [[texture(1)]], Target target [[texture(2)]],
                            constant Water& water [[buffer(0)]], uint2 cell [[thread_position_in_grid]]) {
            float2 uphill = float2(abs(look(curl, cell, 1, 0).x) - abs(look(curl, cell, -1, 0).x),
                                   abs(look(curl, cell, 0, 1).x) - abs(look(curl, cell, 0, -1).x));
            uphill /= length(uphill) + 1e-3;
            float turn = curl.read(cell).x;
            float2 push = float2(uphill.y, -uphill.x) * turn * water.swirl / target.get_height();
            float2 result = velocity.read(cell).xy + push * water.delta;
            target.write(float4(clamp(result, -6.0, 6.0), 0, 0), cell);
        }

        // How much water each cell gains or loses. The walls push back what runs into them.
        kernel void findDivergence(Field velocity [[texture(0)]], Target target [[texture(1)]],
                                   uint2 cell [[thread_position_in_grid]]) {
            float2 own = velocity.read(cell).xy;
            float left = cell.x == 0 ? -own.x : look(velocity, cell, -1, 0).x;
            float right = cell.x + 1 == target.get_width() ? -own.x : look(velocity, cell, 1, 0).x;
            float up = cell.y == 0 ? -own.y : look(velocity, cell, 0, -1).y;
            float down = cell.y + 1 == target.get_height() ? -own.y : look(velocity, cell, 0, 1).y;
            target.write(float4((right - left + down - up) * 0.5), cell);
        }

        // One Jacobi pass: every cell moves to the pressure that its neighbours ask for.
        kernel void relax(Field pressure [[texture(0)]], Field divergence [[texture(1)]], Target target [[texture(2)]],
                          uint2 cell [[thread_position_in_grid]]) {
            float around = look(pressure, cell, -1, 0).x + look(pressure, cell, 1, 0).x
                         + look(pressure, cell, 0, -1).x + look(pressure, cell, 0, 1).x;
            target.write(float4((around - divergence.read(cell).x) * 0.25), cell);
        }

        // Water runs from high to low pressure; what is left neither piles up nor thins out.
        kernel void project(Field velocity [[texture(0)]], Field pressure [[texture(1)]], Target target [[texture(2)]],
                            uint2 cell [[thread_position_in_grid]]) {
            float2 slope = float2(look(pressure, cell, 1, 0).x - look(pressure, cell, -1, 0).x,
                                  look(pressure, cell, 0, 1).x - look(pressure, cell, 0, -1).x);
            target.write(float4(velocity.read(cell).xy - slope * 0.5, 0, 0), cell);
        }

        // Looks back along the flow and fetches what was there.
        kernel void advect(Field velocity [[texture(0)]], Field source [[texture(1)]], Target target [[texture(2)]],
                           constant Water& water [[buffer(0)]], constant float& fade [[buffer(2)]],
                           uint2 cell [[thread_position_in_grid]]) {
            float2 uv = middle(cell, target);
            float2 scale = water.delta / float2(water.aspect, 1);
            float2 half_way = uv - velocity.sample(smooth, uv).xy * scale * 0.5;
            float2 back = uv - velocity.sample(smooth, half_way).xy * scale;
            target.write(source.sample(smooth, back) * exp(-fade * water.delta), cell);
        }

        struct Look { float aspect, dark, time; };
        float grain(float2 p) { return fract(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453); }
        float cloud(float2 p) {
            float2 i = floor(p), f = fract(p);
            f = f * f * (3 - 2 * f);
            return mix(mix(grain(i), grain(i + float2(1, 0)), f.x),
                       mix(grain(i + float2(0, 1)), grain(i + float2(1, 1)), f.x), f.y);
        }

        fragment float4 ink(Pixel in [[stage_in]], constant Look& look [[buffer(0)]],
                            Field pigment [[texture(0)]], Field glow [[texture(1)]], Field halo [[texture(2)]]) {
            float2 texel = 1 / float2(pigment.get_width(), pigment.get_height());
            float4 here = pigment.sample(smooth, in.uv);
            float2 slope = float2(
                pigment.sample(smooth, in.uv + float2(texel.x, 0)).a - pigment.sample(smooth, in.uv - float2(texel.x, 0)).a,
                pigment.sample(smooth, in.uv + float2(0, texel.y)).a - pigment.sample(smooth, in.uv - float2(0, texel.y)).a);
            float2 centred = (in.uv - 0.5) * 2;
            float edge = dot(centred, centred);
            float noise = grain(in.position.xy) - 0.5;
            float3 color;
            if (look.dark > 0) {
                // Dye that gives off light: colours add up, and a lot of it burns towards white.
                float3 dye = here.rgb * here.rgb / max(here.a, 1e-3) * (0.5 + min(here.a, 2.0));
                dye *= 1 + clamp(dot(slope, float2(-0.6, -1.0)), -0.25, 0.4);
                float3 spill = glow.sample(smooth, in.uv).rgb * 0.18 + halo.sample(smooth, in.uv).rgb * 0.28;
                float3 base = mix(float3(0.006, 0.008, 0.022), float3(0.001, 0.001, 0.005), saturate(edge * 0.6));
                float3 light = base + dye * 1.15 + spill * spill * 2.2;
                float peak = max(light.r, max(light.g, light.b));
                light = mix(light, float3(peak), smoothstep(1.5, 7.0, peak) * 0.6);
                color = pow(1 - exp(-light * 1.35), 1 / 2.2);
            } else {
                // Pigment takes away the light that it does not have the colour of (Beer and Lambert).
                float2 paperPoint = in.uv * float2(look.aspect, 1);
                float fibre = cloud(paperPoint * 210) * 0.6 + cloud(paperPoint * float2(60, 420)) * 0.4;
                float3 paper = float3(0.972, 0.958, 0.925) - 0.022 * edge - 0.022 * fibre;
                float3 taken = max(here.a - here.rgb, 0.0);
                // Ink gathers where it ends, which draws a fine line round every shape.
                float rim = 1 + min(length(slope) * 3.0, 0.4);
                color = paper * exp(-taken * 1.15 * rim * (0.92 + 0.16 * fibre));
            }
            return float4(color + noise / 200, 1);
        }
        """
}

import MetalKit

/// Who likes whom. Row by row: how much a dot of that kind is drawn to each other kind, -1 to 1.
struct Attractions: Equatable {
    static let kinds = 6
    private(set) var values: [Float]

    subscript(of row: Int, to column: Int) -> Float {
        get { values[row * Self.kinds + column] }
        set { values[row * Self.kinds + column] = min(max(newValue, -1), 1) }
    }

    /// `rule` gets the row and how many kinds further round the circle the column is, 0 to 5.
    init(_ rule: (_ row: Int, _ ahead: Int) -> Float) {
        values = (0..<Self.kinds * Self.kinds).map { index in
            let row = index / Self.kinds, column = index % Self.kinds
            return min(max(rule(row, (column - row + Self.kinds) % Self.kinds), -1), 1)
        }
    }

    /// Steps of a quarter, so the editor can show and reach every value.
    static func random() -> Attractions { Attractions { _, _ in Float(Int.random(in: -4...4)) / 4 } }
}

/// Thousands of dots that push and pull each other by `attractions`.
/// Lengths are in reaches: 1 is as far as a dot can feel another. The world is a torus: what leaves on the right
/// comes back on the left.
final class ParticleLifeScene: MetalScene {
    private struct World {
        var size: SIMD2<Float>
        var stretch: SIMD2<Float> = .one
        var pointer: SIMD2<Float>
        /// Positive pulls, negative pushes, 0 is no pointer.
        var pull: Float
        var pulse: Float
        var delta: Float
        var count: UInt32
        var dark: Float
        var unit: Float
    }

    var attractions = Attractions { _, _ in 0 }
    var isDark = false
    /// From 0 to 1 across the stage.
    var pointer: SIMD2<Float>?
    var pull: Float = 1

    static let count = 7168
    /// The area is always the same, so the dots are as crowded in a small window as in a large one.
    private static let area: Float = 520
    private static let step: Float = 1 / 60

    private var move, scatter: MTLComputePipelineState?
    private var backdrop, dots: MTLRenderPipelineState?
    private var front, back: MTLBuffer?
    private var size: SIMD2<Float> = .zero
    private var pulse: Float = 0
    private var isWarm = false

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shaders)
        move = try gpu.compute(library, "move")
        scatter = try gpu.compute(library, "scatter")
        backdrop = try gpu.render(library, fragment: "backdrop")
        dots = try gpu.render(library, vertex: "dot", fragment: "dotColor", blending: true)
        let length = Self.count * MemoryLayout<SIMD4<Float>>.stride
        front = gpu.device.makeBuffer(length: length, options: .storageModePrivate)
        back = gpu.device.makeBuffer(length: length, options: .storageModePrivate)
        guard front != nil, back != nil else { throw GPUError.missing("memory for the dots") }
    }

    /// A push out of the middle that breaks up what has formed.
    func sendPulse() { pulse = 1 }

    /// New random places.
    func restart() { isWarm = false }

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let pass = view.currentRenderPassDescriptor else { return }
        draw(size: view.drawableSize, pass: pass, commands: commands, delta: view.isPaused ? 0 : delta)
    }

    func draw(size pixels: CGSize, pass: MTLRenderPassDescriptor, commands: MTLCommandBuffer, delta: Float) {
        guard let move, let scatter, let backdrop, let dots, pixels.height > 0 else { return }
        let aspect = Float(pixels.width / pixels.height)
        let newSize = SIMD2((Self.area * aspect).squareRoot(), (Self.area / aspect).squareRoot())
        var world = World(
            size: newSize, stretch: size == .zero ? .one : newSize / size, pointer: (pointer ?? .zero) * newSize,
            pull: pointer == nil ? 0 : pull, pulse: pulse, delta: min(delta, 1 / 30), count: UInt32(Self.count),
            dark: isDark ? 1 : 0, unit: Float(pixels.height) / newSize.y)
        size = newSize
        pulse = max(0, pulse - delta * 3)

        if let compute = commands.makeComputeCommandEncoder() {
            var values = attractions.values
            compute.setBytes(&values, length: values.count * 4, index: 3)
            func run(_ kernel: MTLComputePipelineState) {
                compute.setBytes(&world, length: MemoryLayout<World>.stride, index: 2)
                compute.setBuffer(front, offset: 0, index: 0)
                compute.setBuffer(back, offset: 0, index: 1)
                compute.setComputePipelineState(kernel)
                compute.dispatchThreads(
                    MTLSize(width: Self.count, height: 1, depth: 1),
                    threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
                swap(&front, &back)
            }
            if !isWarm {
                // Some seconds of life before the first frame, so there is something to see at once.
                isWarm = true
                run(scatter)
                world.stretch = .one
                world.delta = 1 / 40
                world.pull = 0
                for _ in 0..<Self.warmUp { run(move) }
            } else if delta > 0 || world.stretch != .one {
                run(move)
            }
            compute.endEncoding()
        }

        guard let encoder = commands.makeRenderCommandEncoder(descriptor: pass) else { return }
        encoder.setVertexBytes(&world, length: MemoryLayout<World>.stride, index: 1)
        encoder.setFragmentBytes(&world, length: MemoryLayout<World>.stride, index: 1)
        encoder.setRenderPipelineState(backdrop)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.setRenderPipelineState(dots)
        encoder.setVertexBuffer(front, offset: 0, index: 0)
        // First every halo, then every dot, so that no halo covers a dot.
        for isDot: Float in [0, 1] {
            var isDot = isDot
            encoder.setVertexBytes(&isDot, length: 4, index: 2)
            encoder.setFragmentBytes(&isDot, length: 4, index: 2)
            encoder.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4, instanceCount: Self.count)
        }
        encoder.endEncoding()
    }

    private static let warmUp = 260

    static let shaders = """
        #define KINDS 6
        struct World {
            float2 size, stretch, pointer;
            float pull, pulse, delta;
            uint count;
            float dark, unit;
        };
        // A dot is its position and velocity. Its number tells its kind.

        float chance(uint n) {
            n = (n ^ 61u) ^ (n >> 16); n *= 9u; n ^= n >> 4; n *= 0x27d4eb2du; n ^= n >> 15;
            return float(n) / 4294967296.0;
        }

        kernel void scatter(device float4* to [[buffer(1)]], constant World& world [[buffer(2)]],
                            uint id [[thread_position_in_grid]]) {
            to[id] = float4(float2(chance(id * 2u + 11u), chance(id * 2u + 90001u)) * world.size, 0, 0);
        }

        kernel void move(device const float4* from [[buffer(0)]], device float4* to [[buffer(1)]],
                         constant World& world [[buffer(2)]], constant float* attractions [[buffer(3)]],
                         uint id [[thread_position_in_grid]]) {
            float2 place = from[id].xy * world.stretch;
            float2 speed = from[id].zw;
            constant float* likes = attractions + (id % KINDS) * KINDS;
            const float core = 0.3;
            float2 force = 0;
            // shortcut: every dot looks at every other one, fine up to some 15 000; sort them into a grid beyond that.
            for (uint other = 0; other < world.count; other++) {
                float2 way = from[other].xy * world.stretch - place;
                way -= world.size * round(way / world.size);
                float square = dot(way, way);
                if (square >= 1 || square < 1e-8) continue;
                float distance = sqrt(square);
                // Too close: always apart. Further out: a tent, highest halfway, times the liking.
                float strength = distance < core
                    ? (distance / core - 1) * 5
                    : likes[other % KINDS] * (1 - abs(2 * distance - 1 - core) / (1 - core));
                force += way / distance * strength;
            }
            force *= 13;

            if (world.pull != 0) {
                float2 way = world.pointer - place;
                way -= world.size * round(way / world.size);
                float distance = length(way) + 1e-4;
                force += way / distance * world.pull * 26 * smoothstep(3.2, 0.4, distance) * smoothstep(0.0, 0.5, distance);
            }
            if (world.pulse > 0) {
                float2 way = place - world.size * 0.5;
                force += normalize(way + 1e-4) * world.pulse * 170 * exp(-dot(way, way) / 60);
            }

            // Friction halves the speed every 0.05 s, whatever the frame rate.
            speed = speed * exp2(-world.delta / 0.05) + force * world.delta;
            speed *= min(1.0, 14 / (length(speed) + 1e-4));
            place += speed * world.delta;
            to[id] = float4(place - world.size * floor(place / world.size), speed);
        }

        float3 tint(uint kind, float dark) {
            const float3 night[KINDS] = {
                float3(1.00, 0.27, 0.42), float3(1.00, 0.62, 0.18), float3(0.98, 0.90, 0.42),
                float3(0.22, 0.92, 0.62), float3(0.22, 0.68, 1.00), float3(0.68, 0.42, 1.00) };
            const float3 day[KINDS] = {
                float3(0.86, 0.13, 0.30), float3(0.93, 0.45, 0.05), float3(0.80, 0.62, 0.02),
                float3(0.03, 0.58, 0.40), float3(0.04, 0.42, 0.85), float3(0.46, 0.22, 0.82) };
            return dark > 0 ? night[kind] : day[kind];
        }

        fragment float4 backdrop(Pixel in [[stage_in]], constant World& world [[buffer(1)]]) {
            float edge = length((in.uv - 0.5) * float2(1.1, 1.3));
            float3 night = mix(float3(0.045, 0.050, 0.095), float3(0.012, 0.012, 0.030), smoothstep(0.0, 0.8, edge));
            float3 day = mix(float3(0.985, 0.985, 0.98), float3(0.925, 0.930, 0.945), smoothstep(0.1, 0.9, edge));
            float noise = fract(sin(dot(in.position.xy, float2(12.9898, 78.233))) * 43758.5453) - 0.5;
            return float4((world.dark > 0 ? night : day) + noise / 200, 1);
        }

        struct Dot { float4 position [[position]]; float2 spot; float3 color [[flat]]; float soft [[flat]]; };

        vertex Dot dot(uint corner [[vertex_id]], uint id [[instance_id]], device const float4* dots [[buffer(0)]],
                       constant World& world [[buffer(1)]], constant float& isDot [[buffer(2)]]) {
            float2 spot = float2(corner & 1, corner >> 1) * 2 - 1;
            float radius = isDot > 0 ? max(0.075, 1.6 / world.unit) : (world.dark > 0 ? 0.62 : 0.42);
            float2 at = (dots[id].xy + spot * radius) / world.size;
            return { float4(at.x * 2 - 1, 1 - at.y * 2, 0, 1), spot, tint(id % KINDS, world.dark), 1.5 / (radius * world.unit) };
        }

        fragment float4 dotColor(Dot in [[stage_in]], constant World& world [[buffer(1)]],
                                 constant float& isDot [[buffer(2)]]) {
            float distance = length(in.spot);
            if (isDot > 0) {
                float inside = 1 - smoothstep(1 - in.soft, 1.0, distance);
                float3 color = world.dark > 0 ? mix(in.color, float3(1), 0.35 * (1 - distance)) : in.color;
                return float4(color * inside, inside);
            }
            float glow = max(0.0, 1 - distance);
            glow *= glow;
            // Light adds up in the dark (alpha 0); on paper the halo is a thin wash of colour.
            return world.dark > 0 ? float4(in.color * glow * 0.05, 0) : float4(in.color, 1) * glow * 0.10;
        }
        """
}

extension ParticleLifeScene {
    /// Rules that reliably grow into something with a name.
    enum Preset: String, CaseIterable, Identifiable {
        case cells = "Cells", worms = "Worms", chasers = "Chasers", strands = "Strands", crystals = "Crystals"
        var id: Self { self }

        var attractions: Attractions {
            switch self {
            case .cells:
                // Three pairs of a core and a skin. The skin wants its core more than the core wants it.
                Attractions { row, ahead in
                    row.isMultiple(of: 2)
                        ? [1, 0.5, -1, -0.5, -1, -0.5][ahead] : [0.25, -0.5, -0.5, -0.75, -0.5, 0.75][ahead]
                }
            case .worms: Attractions { _, ahead in [1, 0.5, -1, -1, -1, 0.5][ahead] }
            case .chasers: Attractions { _, ahead in [0.5, 1, -0.5, -0.5, -0.5, -0.5][ahead] }
            case .strands: Attractions { _, ahead in [-0.5, 0.5, -0.25, 1, -0.25, 0.5][ahead] }
            case .crystals: Attractions { _, ahead in [-1, 1, -1, 1, -1, 1][ahead] }
            }
        }
    }
}

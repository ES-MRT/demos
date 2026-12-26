import MetalKit

/// Angle and tilt of the globe. A push fades into the idle turn.
struct GlobeSpin: Equatable {
    /// Around the globe's own axis and towards the viewer, in radians and radians a second.
    var angle: Float = 0.6
    var tilt: Float = 0.36
    var angleSpeed: Float = 0
    var tiltSpeed: Float = 0
    static let tilts: ClosedRange<Float> = -1.25...1.25

    /// Exact for any `delta`, so the frame rate does not matter.
    mutating func advance(by delta: Float, idle: Float) {
        let friction: Float = 1.3
        let kept = exp(-friction * delta)
        angle += idle * delta + (angleSpeed - idle) * (1 - kept) / friction
        angleSpeed = idle + (angleSpeed - idle) * kept
        turn(by: 0, tiltSpeed * (1 - kept) / friction)
        tiltSpeed *= kept
    }

    mutating func turn(by angle: Float, _ tilt: Float) {
        self.angle += angle
        self.tilt = min(max(self.tilt + tilt, Self.tilts.lowerBound), Self.tilts.upperBound)
    }
}

/// Thresholds spread as evenly as possible and without a visible order: Robert Ulichney's
/// void and cluster method on a tile that repeats without a seam.
nonisolated enum BlueNoise {
    static let side = 64
    static let tile = ranks(side: side)

    /// Every number below `side * side` once. The cells below any threshold are spread evenly.
    static func ranks(side: Int) -> [Int] {
        let count = side * side
        let reach = min(6, (side - 1) / 2)
        var bell: [(x: Int, y: Int, weight: Float)] = []
        for y in -reach...reach {
            for x in -reach...reach { bell.append((x, y, exp(-Float(x * x + y * y) / 4.5))) }
        }
        var isOn = [Bool](repeating: false, count: count)
        var energy = [Float](repeating: 0, count: count)
        func set(_ cell: Int, _ on: Bool) {
            isOn[cell] = on
            for (x, y, weight) in bell {
                let column = (cell % side + x + side) % side
                let row = (cell / side + y + side) % side
                energy[row * side + column] += on ? weight : -weight
            }
        }
        /// The tightest cluster of cells that are on, or the largest void among those that are off.
        func extreme(on: Bool) -> Int {
            var best = 0
            var bestEnergy: Float = on ? -.infinity : .infinity
            for cell in 0..<count where isOn[cell] == on && (on ? energy[cell] > bestEnergy : energy[cell] < bestEnergy) {
                best = cell
                bestEnergy = energy[cell]
            }
            return best
        }

        // A tenth of the cells, scattered by a small fixed random series, then evened out.
        var seed: UInt32 = 7
        let first = count / 10
        var placed = 0
        while placed < first {
            seed = seed &* 1_664_525 &+ 1_013_904_223
            let cell = Int(seed >> 8) % count
            if !isOn[cell] {
                set(cell, true)
                placed += 1
            }
        }
        for _ in 0..<count {
            let cluster = extreme(on: true)
            set(cluster, false)
            let void = extreme(on: false)
            set(void, true)
            if void == cluster { break }
        }

        var ranks = [Int](repeating: 0, count: count)
        let start = (isOn, energy)
        for rank in (0..<first).reversed() {
            let cluster = extreme(on: true)
            set(cluster, false)
            ranks[cluster] = rank
        }
        (isOn, energy) = start
        for rank in first..<count {
            let void = extreme(on: false)
            set(void, true)
            ranks[void] = rank
        }
        return ranks
    }
}

/// A small world with a ring and a moon, drawn in one bit.
final class DitheredGlobeScene: MetalScene {
    enum Pattern: Int32 { case bayer, blueNoise }

    var spin = GlobeSpin()
    var isHeld = false
    var isIdleMoving = true
    var pattern = Pattern.blueNoise
    var isPinned = true
    /// Side of a dither cell in points.
    var cell = 2.0
    var ink = SIMD3<Float>.zero
    var paper = SIMD3<Float>.one
    /// The sky is paper by day and ink by night.
    var isDay = false

    /// Radius of the globe: the ring and most of the moon's path fit the width.
    static func radius(in size: SIMD2<Float>) -> Float { min(size.x / 4.3, size.y * 0.36) }

    private struct Uniforms {
        var view: SIMD4<Float>  // Size and radius in fine pixels, drawable pixels for one of them.
        var turn: SIMD4<Float>  // Angle, tilt, moon.
        var ink: SIMD4<Float>
        var paper: SIMD4<Float>
        var options: SIMD4<Int32>  // Pattern, pinned, day.
    }

    private var gpu: GPU?
    private var draw: MTLRenderPipelineState?
    private var show: MTLRenderPipelineState?
    private var noise: MTLBuffer?
    private var bits: MTLTexture?
    private var moon: Float = 0.75

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shaders)
        draw = try gpu.render(library, fragment: "world", format: .r8Unorm)
        show = try gpu.render(library, fragment: "inks")
        let thresholds = BlueNoise.tile.map { (Float($0) + 0.5) / Float(BlueNoise.tile.count) }
        noise = gpu.device.makeBuffer(bytes: thresholds, length: thresholds.count * 4)
        self.gpu = gpu
    }

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        if !isHeld { spin.advance(by: delta, idle: isIdleMoving ? 0.11 : 0) }
        if isIdleMoving { moon += delta * 0.05 }

        // Two fine pixels make a cell, so that a pinned cell can stand at an angle and keep its shape.
        let backing = Float(view.drawableSize.width / max(view.bounds.width, 1))
        let fine = max((Float(cell) * backing / 2).rounded(), 1)
        let drawable = SIMD2(Float(view.drawableSize.width), Float(view.drawableSize.height))
        let size = (drawable / fine).rounded(.up)
        if bits?.width != Int(size.x) || bits?.height != Int(size.y) {
            bits = try? gpu?.texture(Int(size.x), Int(size.y), .r8Unorm)
        }
        guard let bits, let noise, let draw, let show, let last = view.currentRenderPassDescriptor else { return }
        var uniforms = Uniforms(
            view: SIMD4(size.x, size.y, Self.radius(in: size), fine), turn: SIMD4(spin.angle, spin.tilt, moon, 0),
            ink: SIMD4(ink, 1), paper: SIMD4(paper, 1),
            options: SIMD4(pattern.rawValue, isPinned ? 1 : 0, isDay ? 1 : 0, 0))

        let first = MTLRenderPassDescriptor()
        first.colorAttachments[0].texture = bits
        first.colorAttachments[0].loadAction = .dontCare
        first.colorAttachments[0].storeAction = .store
        for (pass, pipeline) in [(first, draw), (last, show)] {
            guard let encoder = commands.makeRenderCommandEncoder(descriptor: pass) else { return }
            encoder.setRenderPipelineState(pipeline)
            encoder.setFragmentBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 0)
            encoder.setFragmentBuffer(noise, offset: 0, index: 1)
            if pipeline === show { encoder.setFragmentTexture(bits, index: 0) }
            encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
            encoder.endEncoding()
        }
    }

    static let shaders = """
        struct Uniforms { float4 view; float4 turn; float4 ink; float4 paper; int4 options; };
        constant float3 sun = float3(-0.60, 0.42, 0.68);

        // MARK: Noise and ground
        float hash(float3 p) {
            p = fract(p * float3(0.1031, 0.1030, 0.0973));
            p += dot(p, p.yxz + 33.33);
            return fract((p.x + p.y) * p.z);
        }
        float noise(float3 p) {
            float3 i = floor(p), f = p - i, w = f * f * f * (f * (f * 6 - 15) + 10);
            float2 o = float2(0, 1);
            float4 low = float4(hash(i), hash(i + o.yxx), hash(i + o.xyx), hash(i + o.yyx));
            float4 high = float4(hash(i + o.xxy), hash(i + o.yxy), hash(i + o.xyy), hash(i + o.yyy));
            float4 z = mix(low, high, w.z);
            float2 y = mix(z.xy, z.zw, w.y);
            return mix(y.x, y.y, w.x);
        }
        /// Height of the ground: below 0 is sea.
        float ground(float3 d) {
            float3 bend = float3(noise(d * 2.1 + 5), noise(d * 2.1 + 17), noise(d * 2.1 + 31)) - 0.5;
            float3 p = d * 1.45 + bend * 0.9 + 11.3;
            float land = 0, share = 0.5;
            for (int i = 0; i < 5; i++) { land += share * noise(p); p = p * 2.03 + 7.1; share *= 0.42; }
            float ridge = 1 - abs(2 * noise(d * 5.5 + bend * 2 + 3) - 1);
            float over = land - 0.45;
            return over + max(over, 0.0) * ridge * ridge * 2.6;
        }
        /// Round holes with a rim, for the moon.
        float craters(float3 d) {
            float height = 0;
            for (int k = 0; k < 2; k++) {
                float3 p = d * (k ? 5.5 : 2.6) + 3.7, cell = floor(p);
                for (int i = 0; i < 27; i++) {
                    float3 c = cell + float3(i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1);
                    float3 center = c + 0.2 + 0.6 * float3(hash(c), hash(c + 9), hash(c + 23));
                    float r = distance(p, center) / (0.28 + 0.24 * hash(c + 41));
                    height += (smoothstep(0.65, 1.0, r) * smoothstep(1.35, 1.0, r) - 0.9 * smoothstep(1.0, 0.45, r)) / (k ? 2 : 1);
                }
            }
            return height;
        }

        // MARK: Thresholds
        /// The 8 by 8 Bayer matrix, from the bits of the place.
        float bayer(int2 p) {
            int x = p.x & 7, y = p.y & 7, m = x ^ y, value = 0;
            for (int bit = 0; bit < 3; bit++) {
                value |= ((y >> bit) & 1) << (4 - 2 * bit);
                value |= ((m >> bit) & 1) << (5 - 2 * bit);
            }
            return (float(value) + 0.5) / 64;
        }
        float threshold(int2 cell, constant float *blue, constant Uniforms &u) {
            return u.options.x == 0 ? bayer(cell) : blue[(cell.y & 63) * 64 + (cell.x & 63)];
        }
        /// Which cell of a cube drawn around a ball a direction falls in. The tangent keeps cells even.
        int2 cubeCell(float3 d, float radius, float facing) {
            float3 a = abs(d);
            float3 q = a.x > a.y && a.x > a.z ? float3(d.yz / d.x, d.x > 0 ? 0 : 1)
                     : a.y > a.z ? float3(d.zx / d.y, d.y > 0 ? 2 : 3) : float3(d.xy / d.z, d.z > 0 ? 4 : 5);
            float cells = max(round(radius * M_PI_F / 4 / 8), 1.0) * 8;  // Whole matrices on each side.
            float2 place = (atan(q.xy) * 4 / M_PI_F * 0.5 + 0.5) * cells;
            // Towards the limb cells shrink below a pixel and would flicker: use twice the size.
            float grow = exp2(clamp(floor(log2(1 / max(facing, 0.1)) + 0.35), 0.0, 1.0));
            return int2(floor(place / grow)) + int2(q.z) * int2(24, 40);
        }

        // MARK: Ring
        float ringDensity(float r) {
            if (r < 1.36 || r > 2.08) return 0;
            float bands = 0.62 + 0.55 * (noise(float3(r * 19, 0, 0)) - 0.5) + 0.35 * (noise(float3(r * 57, 4, 0)) - 0.5);
            float gap = smoothstep(0.018, 0.034, abs(r - 1.80)) * smoothstep(0.004, 0.012, abs(r - 1.99));
            float edge = smoothstep(1.36, 1.48, r) * smoothstep(2.08, 2.05, r);
            return saturate(bands * edge) * gap;
        }

        float3 aroundX(float3 p, float a) { float c = cos(a), s = sin(a); return float3(p.x, c * p.y - s * p.z, s * p.y + c * p.z); }
        float3 aroundY(float3 p, float a) { float c = cos(a), s = sin(a); return float3(c * p.x + s * p.z, p.y, c * p.z - s * p.x); }

        // MARK: One fine pixel: black or white
        fragment float4 world(Pixel in [[stage_in]], constant Uniforms &u [[buffer(0)]], constant float *blue [[buffer(1)]]) {
            float2 fine = in.position.xy, center = u.view.xy * float2(0.5, 0.49);
            float radius = u.view.z, angle = u.turn.x, tilt = u.turn.y;
            float2 q = (fine - center) * float2(1, -1) / radius;
            float r = length(q);
            bool pinned = u.options.y == 1, day = u.options.z == 1;
            float3 light = normalize(sun), up = aroundX(float3(0, 1, 0), tilt);
            int2 screenCell = int2(floor(fine / 2));

            // The sky: a glow on the sunny side, and stars that sink as the view tilts.
            float2 toSun = normalize(sun.xy);
            float glow = exp(-(r - 1) * 5.0) * smoothstep(-0.35, 1.0, dot(q / max(r, 1e-3), toSun)) * 0.75;
            float value = glow;
            int2 cell = screenCell;
            int2 starCell = screenCell + int2(0, int(floor(tilt * radius * 0.12)));
            float2 yard = floor(float2(starCell) / 15);
            float3 dice = float3(hash(float3(yard, 1)), hash(float3(yard, 2)), hash(float3(yard, 3)));
            int2 away = abs(starCell - int2(yard * 15 + 2 + floor(dice.xy * 11)));
            if (dice.z > 0.72 && all(away == 0)) value = 1;
            if (dice.z > 0.985 && away.x + away.y <= 1) value = 1;
            bool isSky = true;
            float depth = -1e3;
            float closest = r - 1;

            // The globe: walk down to the ground, whose mountains stand out a little.
            float highest = 0.045;
            if (r < 1 + highest + 2.2 / radius) {
                float z = sqrt(max((1 + highest) * (1 + highest) - r * r, 0.0));
                float3 p = float3(q, z), body = float3(0);
                bool hit = false;
                float height = 0;
                for (int i = 0; i < 32; i++) {
                    float away = length(p);
                    body = aroundY(aroundX(p / away, -tilt), -angle);
                    height = ground(body);
                    float space = away - 1 - clamp(height * 0.16, 0.0, highest);
                    closest = min(closest, space);
                    if (space < 0.0015) { hit = true; break; }
                    p.z -= max(space * 0.8, 0.0015);
                    if (p.z < -0.3) break;
                }
                if (hit) {
                    float3 ball = normalize(p);
                    bool sea = height < 0;
                    // Slope of the ground from two short steps sideways.
                    float3 side = normalize(cross(body, float3(0.31, 0.95, 0.12))), other = cross(body, side);
                    float step = 0.006;
                    float2 slope = sea ? float2(0) : float2(ground(normalize(body + side * step)) - height,
                                                            ground(normalize(body + other * step)) - height) / step;
                    float3 normal = normalize(body - (side * slope.x + other * slope.y) * 0.30);
                    normal = aroundX(aroundY(normal, angle), tilt);
                    float lit = dot(normal, light), day0 = dot(ball, light);
                    float shine = saturate(lit) * smoothstep(-0.12, 0.12, day0);
                    // Shadow of the ring.
                    float reach = -dot(p, up) / dot(light, up);
                    if (reach > 0) shine *= 1 - 0.85 * ringDensity(length(p + light * reach));
                    float white = sea ? 0.30 : mix(0.62, 0.98, smoothstep(0.02, 0.24, height));
                    white = max(white, smoothstep(0.80, 0.90, abs(body.y) + height * 0.25) * 1.05);
                    // Surf along the coasts.
                    white = max(white, 0.95 * smoothstep(0.010, 0.0, abs(height + 0.006)));
                    value = pow(saturate(white * shine * 1.25), 0.85);
                    if (sea) value += 0.85 * pow(saturate(dot(reflect(-light, ball), float3(0, 0, 1))), 26.0);
                    int2 own = cubeCell(body, radius, sqrt(saturate(1 - min(r, 1.0) * min(r, 1.0))));
                    // Towns at night.
                    if (!sea && height < 0.10 && day0 < -0.06) {
                        float busy = smoothstep(0.52, 0.66, noise(body * 7 + 2));
                        if (hash(float3(float2(own), 7)) < busy * 0.16) value = 1;
                    }
                    if (pinned) cell = own;
                    isSky = false;
                    depth = p.z;
                }
            }
            // A line around the globe, so that its dark side stands out from the night and its bright one from paper.
            if (isSky && closest < 2.2 / radius) value = 1;

            // The ring, a flat disc through the middle of the globe.
            if (abs(up.z) > 0.01) {
                float3 p = float3(q, -dot(q, up.xy) / up.z);
                float far = length(p), dense = ringDensity(far);
                if (p.z > depth && dense > 0.10) {
                    float along = dot(p, light);
                    float shadow = along < 0 ? smoothstep(0.985, 1.015, sqrt(max(far * far - along * along, 0.0))) : 1;
                    value = dense * dense * 1.15 * shadow + 0.02;
                    // On the screen only its height shrinks, so the cells are stretched by that much.
                    float3 across = cross(float3(1, 0, 0), up);
                    if (pinned) {
                        float grow = exp2(clamp(floor(log2(1 / max(abs(up.z), 0.05)) + 0.5), 0.0, 4.0));
                        cell = int2(floor(float2(p.x, dot(p, across) / grow) * radius / 2));
                    }
                    isSky = false;
                    depth = p.z;
                }
            }

            // The moon, with its same side always inwards.
            float3 orbit = aroundX(aroundY(float3(0, 0, 2.42), u.turn.z) , tilt * 0.6) + float3(0, 0.62 * sin(u.turn.z), 0);
            float size = 0.17;
            float2 m = (q - orbit.xy) / size;
            float rm = length(m);
            if (rm < 1 + 1.6 / (radius * size)) {
                float3 n = float3(m, sqrt(max(1 - rm * rm, 0.0)));
                if (orbit.z + n.z * size > depth) {
                    if (rm < 1) {
                        float3 body = aroundY(n, -u.turn.z);
                        float height = craters(body);
                        float3 side = normalize(cross(body, float3(0.2, 0.9, 0.3))), other = cross(body, side);
                        float2 slope = float2(craters(normalize(body + side * 0.03)), craters(normalize(body + other * 0.03))) - height;
                        float3 normal = aroundY(normalize(body - (side * slope.x + other * slope.y) * 2.2), u.turn.z);
                        value = pow(saturate(dot(normal, light) * smoothstep(-0.05, 0.2, dot(n, light))) * 0.95, 0.8);
                        if (pinned) cell = cubeCell(body, radius * size, n.z);
                        isSky = false;
                    } else { value = 1; isSky = true; }
                }
            }

            bool bright = value > threshold(cell, blue, u);
            return float4(bright != (isSky && day) ? 1 : 0);
        }

        fragment float4 inks(Pixel in [[stage_in]], constant Uniforms &u [[buffer(0)]], texture2d<float> bits [[texture(0)]]) {
            float bit = bits.read(uint2(in.position.xy / u.view.w)).r;
            return float4(mix(u.ink.rgb, u.paper.rgb, bit), 1);
        }
        """
}

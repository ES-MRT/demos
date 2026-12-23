import AVFoundation
import MetalKit
import SwiftUI

/// The flaps of one cell in the order they hang on its drum. A drum turns only one way.
enum Drum {
    static let paints: [Character] = ["🟥", "🟧", "🟨", "🟩", "🟦", "🟪", "⬜"]
    static let flaps: [Character] = Array(" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:;!?'\"-/&+()#") + paints
    static let count = flaps.count
    private static let places = Dictionary(uniqueKeysWithValues: flaps.enumerated().map { ($1, $0) })

    /// The flap for a character; accents are dropped and unknown ones are blank.
    static func place(of character: Character) -> Int {
        if let place = places[character] { return place }
        let plain = String(character).folding(options: .diacriticInsensitive, locale: nil).uppercased()
        return plain.first.flatMap { places[$0] } ?? 0
    }
}

struct Flap {
    /// The flap that is showing; the next one is on its way down while `phase` is above 0.
    private(set) var shown: Int
    private(set) var phase: Float = 0
    private(set) var remaining = 0
    private(set) var delay: Float = 0

    init(shown: Int) { self.shown = shown }

    var isTurning: Bool { phase > 0 }
    var next: Int { (shown + 1) % Drum.count }

    mutating func turn(to target: Int, after delay: Float) {
        remaining = (target - shown + Drum.count) % Drum.count
        // A flap that is already falling cannot go back up.
        if remaining == 0, phase > 0 { remaining = Drum.count }
        self.delay = delay
    }

    /// Once around, back to the same flap.
    mutating func spin() {
        if remaining == 0 { remaining = Drum.count }
    }

    mutating func jump(to target: Int) { self = Flap(shown: target) }

    /// Moves on by `delta` seconds and returns how many flaps have landed.
    mutating func step(_ delta: Float) -> Int {
        guard remaining > 0 else { return 0 }
        guard delay <= 0 else {
            delay -= delta
            return 0
        }
        var landed = 0
        // The drum brakes for the last flap.
        phase += delta * (remaining == 1 ? 7 : 25)
        while phase >= 1, remaining > 0 {
            phase -= 1
            shown = next
            remaining -= 1
            landed += 1
        }
        if remaining == 0 { phase = 0 }
        return landed
    }
}

/// How many cells fit, and where.
struct FlapGrid: Equatable {
    static let gap = CGSize(width: 3, height: 7)
    private(set) var columns = 1
    private(set) var rows = 1
    private(set) var cell = CGSize.zero
    private(set) var frame = CGRect.zero

    init(size: CGSize) {
        let room = CGSize(width: max(size.width - 64, 60), height: max(size.height - 64, 60))
        var width: CGFloat = 25
        repeat {
            width += 1
            columns = max(1, Int((room.width + Self.gap.width) / (width + Self.gap.width)))
            rows = max(1, Int((room.height + Self.gap.height) / (width * 1.55 + Self.gap.height)))
        } while columns * rows > 230
        // The cells grow into what is left over on both sides.
        width = min(
            (room.width + Self.gap.width) / CGFloat(columns) - Self.gap.width,
            ((room.height + Self.gap.height) / CGFloat(rows) - Self.gap.height) / 1.55)
        cell = CGSize(width: width, height: width * 1.55)
        let used = CGSize(
            width: CGFloat(columns) * pitch.width - Self.gap.width, height: CGFloat(rows) * pitch.height - Self.gap.height)
        frame = CGRect(
            x: (size.width - used.width) / 2, y: (size.height - used.height) / 2, width: used.width, height: used.height)
    }

    var pitch: CGSize { CGSize(width: cell.width + Self.gap.width, height: cell.height + Self.gap.height) }

    func index(at point: CGPoint) -> Int? {
        guard frame.contains(point) else { return nil }
        let column = min(Int((point.x - frame.minX) / pitch.width), columns - 1)
        return min(Int((point.y - frame.minY) / pitch.height), rows - 1) * columns + column
    }
}

/// What the board can say. Every message is written for the grid it gets.
enum FlapMessage: Equatable {
    case departures, sunset, words(String)

    static let program: [FlapMessage] = [
        .departures,
        .words("The next train is always the one you were early for"),
        .sunset,
        .words("Somewhere a door is closing. Another platform has just been swept"),
    ]

    var spoken: String {
        switch self {
        case .departures: "Departures: " + Self.trains.map { "\($0.town), platform \($0.platform)" }.joined(separator: "; ")
        case .sunset: "A sunset made of coloured flaps"
        case .words(let text): text
        }
    }

    private static let trains: [(town: String, platform: String, paint: Character, wait: Int)] = [
        ("Northhaven", "3", "🟦", 4), ("Marrow Bay", "11", "🟥", 9), ("Ostervale", "2", "🟩", 16),
        ("Port Alder", "7", "🟦", 21), ("Glasswick", "5", "🟧", 33), ("Tin Bridge", "9", "🟥", 38),
        ("Lower Fenn", "1", "🟩", 47), ("Saltmere", "12", "🟪", 52), ("Amberley", "4", "🟨", 64),
        ("Hollowpine", "6", "🟧", 71),
    ]

    /// One row of exactly `columns` characters for each of `rows`.
    func lines(columns: Int, rows: Int, now: Date = .now) -> [String] {
        let lines =
            switch self {
            case .departures: Self.timetable(columns: columns, rows: rows, now: now)
            case .sunset: Self.sunset(columns: columns, rows: rows)
            case .words(let text): Self.centered(text, columns: columns, rows: rows)
            }
        return (0..<rows).map { row in
            let line = row < lines.count ? String(lines[row].prefix(columns)) : ""
            return line + String(repeating: " ", count: columns - line.count)
        }
    }

    /// `right` ends at the last column, and `left` gives way to it.
    private static func spread(_ left: String, _ right: String, _ columns: Int) -> String {
        let left = String(left.prefix(max(columns - (right.isEmpty ? 0 : right.count + 1), 0)))
        return left + String(repeating: " ", count: max(columns - left.count - right.count, 0)) + right
    }

    private static func timetable(columns: Int, rows: Int, now: Date) -> [String] {
        func clock(_ minutes: Int) -> String {
            let parts = Calendar.current.dateComponents([.hour, .minute], from: now.addingTimeInterval(Double(minutes) * 60))
            return String(format: "%02d:%02d", parts.hour ?? 0, parts.minute ?? 0)
        }
        var lines = [spread("Departures", columns >= 18 ? clock(0) : "", columns)]
        if rows > 6 { lines.append("") }
        for train in trains {
            let time = "\(train.paint) \(clock(train.wait))"
            if columns >= 20 {
                let status = columns >= 30 ? (train.wait == 16 ? "LATE   " : "ON TIME") : ""
                lines.append(spread("\(time) \(train.town)", "\(status)\(train.platform.count == 1 ? "  " : " ")\(train.platform)", columns))
            } else {
                lines += [spread(time, train.platform, columns), train.town]
            }
        }
        // Half a train is no use to anybody.
        if columns < 20, rows < lines.count, (rows - (rows > 6 ? 2 : 1)) % 2 == 1 { return Array(lines.prefix(rows - 1)) }
        return lines
    }

    private static func sunset(columns: Int, rows: Int) -> [String] {
        let horizon = Double(rows) * 0.68
        return (0..<rows).map { row in
            String((0..<columns).map { column -> Character in
                let x = Double(column) + 0.5 - Double(columns) / 2
                let y = Double(row) + 0.5
                if y > horizon {
                    // The sun's road on the water.
                    return abs(x) < Double(columns) * 0.09 + (y - horizon) && (row + column) % 2 == 0 ? "🟧" : "🟦"
                }
                // A cell is about half as wide as it is high.
                let distance = hypot(x * 0.62, y - horizon) / max(Double(min(rows, columns)) * 0.68, 1)
                return switch distance {
                case ..<0.3: "🟨"
                case ..<0.5: "🟧"
                case ..<0.72: "🟥"
                case ..<0.95: "🟪"
                default: (row * 7 + column * 5) % 11 == 0 ? "⬜" : " "
                }
            })
        }
    }

    private static func centered(_ text: String, columns: Int, rows: Int) -> [String] {
        var lines: [String] = []
        // Shorter lines than the board allows look better on a wide one.
        let limit = max(1, columns > 22 ? columns * 3 / 4 : columns)
        for word in text.split(whereSeparator: \.isWhitespace) {
            if let last = lines.last, last.count + 1 + word.count <= limit {
                lines[lines.count - 1] += " " + word
            } else {
                var rest = word[...]
                while !rest.isEmpty {
                    lines.append(String(rest.prefix(columns)))
                    rest = rest.dropFirst(columns)
                }
            }
        }
        // Air between the lines when there is room for it.
        if lines.count * 2 - 1 <= rows - 2 { lines = Array(lines.map { [$0] }.joined(separator: [""])) }
        let above = max((rows - lines.count) / 2, 0)
        return Array(repeating: "", count: above)
            + lines.map { String(repeating: " ", count: (columns - $0.count) / 2) + $0 }
    }
}

/// Runs the drums and draws all of them with two draw calls.
@Observable final class FlapScene: MetalScene {
    private(set) var message = FlapMessage.departures
    @ObservationIgnored var isStill = false
    @ObservationIgnored let clatter = Clatter()
    @ObservationIgnored private var grid = FlapGrid(size: .zero)
    @ObservationIgnored private var flaps: [Flap] = []
    @ObservationIgnored private var shownFor: Float = 0
    /// A message somebody typed stays until they ask for the next one.
    @ObservationIgnored private var isHeld = false
    @ObservationIgnored private var place = 0
    @ObservationIgnored private var cells: MTLRenderPipelineState?
    @ObservationIgnored private var falling: MTLRenderPipelineState?
    @ObservationIgnored private var atlas: MTLTexture?
    @ObservationIgnored private var hasMipmaps = false

    func show(_ message: FlapMessage, held: Bool = false) {
        self.message = message
        isHeld = held
        shownFor = 0
        aim()
    }

    func showNext() {
        place = (place + 1) % FlapMessage.program.count
        show(FlapMessage.program[place])
    }

    /// Sends the drum under the pointer once around.
    func spin(at point: CGPoint) {
        guard !isStill, let index = grid.index(at: point), flaps.indices.contains(index) else { return }
        flaps[index].spin()
    }

    private func aim() {
        for (row, line) in message.lines(columns: grid.columns, rows: grid.rows).enumerated() {
            for (column, character) in line.enumerated() where row * grid.columns + column < flaps.count {
                let index = row * grid.columns + column
                let target = Drum.place(of: character)
                if isStill {
                    flaps[index].jump(to: target)
                } else {
                    // Row after row, as the wires of a real board are read out.
                    flaps[index].turn(to: target, after: Float(row) * 0.2 + Float(column) * 0.012)
                }
            }
        }
    }

    func setUp(_ gpu: GPU) throws {
        let library = try gpu.library(Self.shader)
        cells = try gpu.render(library, vertex: "cellVertex", fragment: "cellFragment", blending: true)
        falling = try gpu.render(library, vertex: "fallingVertex", fragment: "fallingFragment", blending: true)
        atlas = try Self.makeAtlas(gpu.device)
    }

    func draw(in view: MTKView, commands: MTLCommandBuffer, delta: Float) {
        guard let cells, let falling, let atlas else { return }
        if !hasMipmaps, let blit = commands.makeBlitCommandEncoder() {
            blit.generateMipmaps(for: atlas)
            blit.endEncoding()
            hasMipmaps = true
        }
        let size = view.bounds.size
        let grid = FlapGrid(size: size)
        if grid != self.grid {
            let isNew = grid.columns != self.grid.columns || grid.rows != self.grid.rows
            self.grid = grid
            if isNew {
                flaps = (0..<grid.columns * grid.rows).map { _ in Flap(shown: .random(in: 0..<Drum.count)) }
                aim()
            }
        }

        var landed = 0
        for index in flaps.indices { landed += flaps[index].step(delta) }
        if landed > 0 { clatter.play(landed) }
        shownFor += delta
        if shownFor > 12, !isHeld, !isStill { showNext() }

        guard let pass = view.currentRenderPassDescriptor,
            let encoder = commands.makeRenderCommandEncoder(descriptor: pass)
        else { return }
        var board = BoardUniforms(
            view: [Float(size.width), Float(size.height)], origin: [Float(grid.frame.minX), Float(grid.frame.minY)],
            pitch: [Float(grid.pitch.width), Float(grid.pitch.height)], cell: [Float(grid.cell.width), Float(grid.cell.height)],
            columns: UInt32(grid.columns), firstPaint: UInt32(Drum.count - Drum.paints.count))
        // Falls like a hinged plate: slow to let go, fast at the bottom.
        var states = flaps.enumerated().map { index, flap in
            SIMD4<Float>(Float(index), Float(flap.shown), Float(flap.next), .pi * pow(flap.phase, 1.7))
        }
        var moving = states.filter { $0.w > 0 }
        encoder.setVertexBytes(&board, length: MemoryLayout<BoardUniforms>.stride, index: 0)
        encoder.setFragmentBytes(&board, length: MemoryLayout<BoardUniforms>.stride, index: 0)
        encoder.setFragmentTexture(atlas, index: 0)
        for (pipeline, count) in [(cells, states.count), (falling, moving.count)] where count > 0 {
            encoder.setRenderPipelineState(pipeline)
            // 230 cells of 16 bytes stay under the 4 KB that setVertexBytes takes.
            if pipeline === cells {
                encoder.setVertexBytes(&states, length: count * 16, index: 1)
            } else {
                encoder.setVertexBytes(&moving, length: count * 16, index: 1)
            }
            encoder.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4, instanceCount: count)
        }
        encoder.endEncoding()
    }

    private struct BoardUniforms {
        var view, origin, pitch, cell: SIMD2<Float>
        var columns, firstPaint: UInt32
    }

    /// All letters of the drum in one picture, eight in a row.
    private static func makeAtlas(_ device: MTLDevice) throws -> MTLTexture {
        let cell = CGSize(width: 128, height: 200)
        let width = 8 * Int(cell.width)
        let height = 8 * Int(cell.height)
        guard
            let context = CGContext(
                data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width,
                space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue)
        else { throw GPUError.missing("bitmap") }
        let font = NSFont.systemFont(ofSize: 152, weight: .semibold, width: .condensed)
        for (index, character) in Drum.flaps.enumerated() where !Drum.paints.contains(character) {
            let line = CTLineCreateWithAttributedString(
                NSAttributedString(string: String(character), attributes: [.font: font, .foregroundColor: NSColor.white]))
            let letter = CTLineGetTypographicBounds(line, nil, nil, nil)
            // Wide letters are drawn narrower, as on the real flaps.
            let squeeze = min(1, cell.width * 0.86 / max(letter, 1))
            context.saveGState()
            context.translateBy(
                x: CGFloat(index % 8) * cell.width + (cell.width - letter * squeeze) / 2,
                y: CGFloat(height) - CGFloat(index / 8) * cell.height - (cell.height + font.capHeight) / 2)
            context.scaleBy(x: squeeze, y: 1)
            context.textPosition = .zero
            CTLineDraw(line, context)
            context.restoreGState()
        }
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .r8Unorm, width: width, height: height, mipmapped: true)
        descriptor.usage = .shaderRead
        guard let texture = device.makeTexture(descriptor: descriptor), let bytes = context.data else {
            throw GPUError.missing("letters")
        }
        texture.replace(region: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0, withBytes: bytes, bytesPerRow: width)
        return texture
    }

    static let shader = """
        struct Board {
            float2 view, origin, pitch, cell;
            uint columns, firstPaint;
        };
        struct Face {
            float4 position [[position]];
            float2 p;            // From the middle of the cell, in points.
            float4 state [[flat]];  // Cell, flap that shows, flap that comes, angle.
        };

        static float2 middle(constant Board &b, float index) {
            uint i = uint(index);
            return b.origin + b.cell / 2 + b.pitch * float2(i % b.columns, i / b.columns);
        }

        vertex Face cellVertex(uint id [[vertex_id]], uint n [[instance_id]],
                               constant Board &b [[buffer(0)]], constant float4 *states [[buffer(1)]]) {
            float2 corner = float2(id & 1, id >> 1) * 2 - 1;
            float2 p = corner * (b.cell / 2 + 1.5);
            float2 at = (middle(b, states[n].x) + p) / b.view * 2 - 1;
            return { float4(at.x, -at.y, 0, 1), p, states[n] };
        }

        // One half that swings around the middle line. The view divides by w, which gives the perspective.
        vertex Face fallingVertex(uint id [[vertex_id]], uint n [[instance_id]],
                                  constant Board &b [[buffer(0)]], constant float4 *states [[buffer(1)]]) {
            float angle = states[n].w;
            float x = (float(id & 1) * 2 - 1) * (b.cell.x / 2 + 1);
            float r = float(id >> 1) * (b.cell.y / 2 + 1);
            float w = 1 - r * sin(angle) / (b.cell.y * 2.6);
            float2 center = middle(b, states[n].x) / b.view * 2 - 1;
            float2 local = float2(x, -r * cos(angle)) / b.view * 2;
            float2 at = center * w + local;
            // The front of the plate is an upper half, its back a lower one.
            return { float4(at.x, -at.y, 0, w), float2(x, angle < M_PI_2_F ? -r : r), states[n] };
        }

        static float3 paint(int index) {
            const float3 paints[7] = {
                float3(0.86, 0.17, 0.14), float3(0.96, 0.47, 0.11), float3(0.98, 0.78, 0.18), float3(0.16, 0.62, 0.36),
                float3(0.13, 0.38, 0.78), float3(0.48, 0.25, 0.62), float3(0.93, 0.91, 0.86)
            };
            return paints[clamp(index, 0, 6)];
        }

        // The colour of a flap, with coverage in alpha.
        static float4 plate(float2 p, float index, constant Board &b, texture2d<float> letters) {
            constexpr sampler smooth(filter::linear, mip_filter::linear);
            float2 size = b.cell / 2;
            float corner = b.cell.x * 0.09;
            float2 q = abs(p) - size + corner;
            float edge = length(max(q, 0)) + min(max(q.x, q.y), 0.0) - corner;
            // The slit between the halves, and the notches where the axle goes in.
            edge = max(edge, 0.55 - abs(p.y));
            edge = max(edge, min(b.cell.x * 0.06 - (size.x - abs(p.x)), b.cell.y * 0.045 - abs(p.y)) * 1.0);
            float inside = saturate(0.5 - edge / max(fwidth(edge), 1e-4));

            float height = p.y / b.cell.y;  // -0.5 to 0.5
            uint flap = uint(index + 0.5);
            float3 color;
            if (flap >= b.firstPaint) {
                color = paint(int(flap - b.firstPaint));
            } else {
                color = float3(0.135, 0.135, 0.145);
                float2 uv = saturate(p / b.cell + 0.5);
                uv = (uv + float2(flap % 8, flap / 8)) / 8;
                color = mix(color, float3(0.97, 0.94, 0.86), letters.sample(smooth, uv).r);
            }
            // Light from above: each half is a little brighter at its top.
            color *= 1.1 - 0.32 * fract(height + 0.5 < 0.5 ? (height + 0.5) * 2 : height * 2);
            return float4(color, inside);
        }

        fragment float4 cellFragment(Face in [[stage_in]], constant Board &b [[buffer(0)]],
                                     texture2d<float> letters [[texture(0)]]) {
            bool upper = in.p.y < 0;
            float angle = in.state.w;
            // Behind a falling flap the next one shows above, and the old one stays below.
            float4 color = plate(in.p, upper && angle > 0 ? in.state.z : in.state.y, b, letters);
            if (angle > 0) {
                float open = saturate(angle / M_PI_2_F);
                float closing = saturate(angle / M_PI_2_F - 1);
                color.rgb *= upper ? mix(0.35, 1.0, open) : 1 - 0.55 * closing;
            }
            // The dark opening the flaps hang in.
            float2 q = abs(in.p) - b.cell / 2 - 1.5 + b.cell.x * 0.1;
            float hole = length(max(q, 0)) + min(max(q.x, q.y), 0.0) - b.cell.x * 0.1;
            float cover = saturate(0.5 - hole / max(fwidth(hole), 1e-4));
            return float4(mix(float3(0.02), color.rgb, color.a) * cover, cover);
        }

        fragment float4 fallingFragment(Face in [[stage_in]], constant Board &b [[buffer(0)]],
                                        texture2d<float> letters [[texture(0)]]) {
            float angle = in.state.w;
            bool front = angle < M_PI_2_F;
            float4 color = plate(in.p, front ? in.state.y : in.state.z, b, letters);
            // The front turns away from the light, the back turns into it.
            color.rgb *= front ? 1 - 0.6 * sin(angle) : 1 + 0.45 * sin(angle);
            return float4(color.rgb * color.a, color.a);
        }
        """
}

/// The noise of landing flaps, made from decaying noise. The engine exists only while sound is on.
final class Clatter {
    private var engine: AVAudioEngine?
    private var players: [AVAudioPlayerNode] = []
    private var clicks: [AVAudioPCMBuffer] = []
    private var turn = 0

    /// Returns whether sound is on now.
    func setOn(_ isOn: Bool) -> Bool {
        engine?.stop()
        engine = nil
        players = []
        guard isOn, let format = AVAudioFormat(standardFormatWithSampleRate: 44_100, channels: 1) else { return false }
        if clicks.isEmpty { clicks = (0..<6).compactMap { Self.click(pitch: 1500 + 420 * Double($0), format: format) } }
        let engine = AVAudioEngine()
        let players = (0..<10).map { _ in AVAudioPlayerNode() }
        for player in players {
            engine.attach(player)
            engine.connect(player, to: engine.mainMixerNode, format: format)
        }
        guard (try? engine.start()) != nil else { return false }
        for player in players { player.play() }
        self.engine = engine
        self.players = players
        return true
    }

    /// A few clicks stand for many flaps; more than three a frame blur into hiss.
    func play(_ landed: Int) {
        guard engine?.isRunning == true, let count = [landed, 3].min() else { return }
        for _ in 0..<count {
            guard let click = clicks.randomElement() else { return }
            let player = players[turn % players.count]
            turn += 1
            player.volume = .random(in: 0.05...0.16)
            player.scheduleBuffer(click, at: nil, options: .interrupts)
        }
    }

    private static func click(pitch: Double, format: AVAudioFormat) -> AVAudioPCMBuffer? {
        let frames = 1100
        guard let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(frames)),
            let samples = buffer.floatChannelData?[0]
        else { return nil }
        buffer.frameLength = AVAudioFrameCount(frames)
        for frame in 0..<frames {
            let time = Double(frame) / format.sampleRate
            // A sharp tap of noise, and the plate ringing after it.
            let tap = Double.random(in: -1...1) * exp(-time * 900)
            let ring = sin(2 * .pi * pitch * time) * exp(-time * 260) * 0.35
            samples[frame] = Float(tap + ring)
        }
        return buffer
    }
}

import SwiftUI

struct ParticleLifePage: View {
    private enum PointerForce: Float, CaseIterable {
        case attract = 1, push = -1
        var title: String { self == .attract ? "Attract" : "Push" }
    }

    @State private var scene = ParticleLifeScene()
    @State private var attractions = ParticleLifeScene.Preset.worms.attractions
    @State private var pointerForce = PointerForce.attract
    @State private var showsRules = true
    @State private var isPaused = false
    @State private var size = CGSize(width: 1, height: 1)
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    /// Nil once the user has changed a rule.
    private var preset: ParticleLifeScene.Preset? {
        ParticleLifeScene.Preset.allCases.first { $0.attractions == attractions }
    }

    var body: some View {
        IdeaPage(
            page: .particleLife,
            elements: "MTKView, Metal compute, instanced quads, Grid of buttons",
            steps: Self.steps, sources: Self.sources
        ) {
            MetalStage(scene: scene, isPaused: isPaused)
                .onGeometryChange(for: CGSize.self) { $0.size } action: { size = $0 }
                .onContinuousHover { phase in
                    if case .active(let point) = phase { follow(point) } else { scene.pointer = nil }
                }
                .gesture(DragGesture(minimumDistance: 0).onChanged { follow($0.location) })
                .accessibilityElement()
                .accessibilityLabel("Coloured dots that chase and avoid each other")
                .accessibilityAddTraits(.isImage)
                .overlay(alignment: .topTrailing) {
                    if showsRules {
                        AttractionEditor(attractions: $attractions)
                            .padding(12)
                            .transition(reduceMotion ? .opacity : .move(edge: .trailing).combined(with: .opacity))
                    }
                }
        } controls: {
            HStack {
                Picker("Preset", selection: Binding { preset } set: { if let new = $0?.attractions { attractions = new } }) {
                    if preset == nil { Text("Custom").tag(ParticleLifeScene.Preset?.none) }
                    ForEach(ParticleLifeScene.Preset.allCases) { Text($0.rawValue).tag(Optional($0)) }
                }
                .fixedSize()
                Button("Randomize", systemImage: "dice") { attractions = .random() }
            }
            Picker("Pointer", selection: $pointerForce) {
                ForEach(PointerForce.allCases, id: \.self) { Text($0.title).tag($0) }
            }
            .pickerStyle(.segmented)
            .fixedSize()
            HStack {
                Button("Pulse", systemImage: "burst") {
                    isPaused = false
                    scene.sendPulse()
                }
                .help("Push everything away from the middle")
                Toggle("Rules", systemImage: "square.grid.3x3.fill", isOn: $showsRules.animation(.snappy))
                    .toggleStyle(.button)
                Button(isPaused ? "Play" : "Pause", systemImage: isPaused ? "play.fill" : "pause.fill") {
                    isPaused.toggle()
                }
                .labelStyle(.iconOnly)
                .help(isPaused ? "Play" : "Pause")
            }
            .fixedSize()
        }
        .onChange(of: attractions, initial: true) { scene.attractions = attractions }
        .onChange(of: pointerForce, initial: true) { scene.pull = pointerForce.rawValue }
        .onChange(of: colorScheme, initial: true) { scene.isDark = colorScheme == .dark }
        // With Reduce Motion the page opens as a still picture; Play is the user's choice.
        .onChange(of: reduceMotion, initial: true) { if reduceMotion { isPaused = true } }
    }

    private func follow(_ point: CGPoint) {
        scene.pointer = SIMD2(Float(point.x / max(size.width, 1)), Float(point.y / max(size.height, 1)))
    }

    private static let steps = [
        "Every dot has one of six colours. A table says how much each colour is drawn to each other colour. The row is who feels it, the column is whom it feels it for.",
        "The table need not be fair. If red likes blue and blue flees from red, red hunts blue for ever. In real physics each push has an equal push back; here it does not, and that is where the life comes from.",
        "Each frame, every dot adds up the pulls of all dots within reach. Very close dots always push apart, so nothing falls into one point. Further out the pull grows, is strongest halfway, and fades to nothing.",
        "Friction eats half of the speed every twentieth of a second. Without it the unfair forces would heat everything up until it is only noise.",
        "The graphics processor compares each of 7,168 dots with all others, 51 million pairs a frame. One buffer is read while the other is written, so the order does not matter.",
        "A dot is a small square with a round picture on it. The glow is a second, larger and faint one: added up as light in dark mode, laid on like watercolour in light mode.",
    ]

    private static let sources = [
        IdeaSource(
            title: "Particle Life by Hunar Ahmad", detail: "The table of random rules, in a page of JavaScript and in C++.",
            url: "https://github.com/hunar4321/particle-life"),
        IdeaSource(
            title: "Clusters by Jeffrey Ventrella", detail: "The older system that inspired Particle Life.",
            url: "https://ventrella.com/Clusters/"),
        IdeaSource(
            title: "Particle Life Framework by Tom Mohr", detail: "Forces as a function of distance and rule, dots sorted into containers.",
            url: "https://github.com/tom-mohr/particle-life"),
        IdeaSource(
            title: "Particle Life in WebGPU by Nikita Lisitsa", detail: "Friction that does not depend on the frame rate, and a grid for far more dots.",
            url: "https://lisyarus.github.io/blog/posts/particle-life-simulation-in-browser-using-webgpu.html"),
    ]
}

/// The table of rules. A click makes a cell friendlier; from the top it starts again at the bottom.
private struct AttractionEditor: View {
    @Binding var attractions: Attractions

    static let kinds: [(name: String, color: Color)] = [
        ("red", .red), ("orange", .orange), ("yellow", .yellow), ("green", .green), ("blue", .blue), ("purple", .purple),
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Who Likes Whom").font(.headline).accessibilityAddTraits(.isHeader)
            Grid(horizontalSpacing: 3, verticalSpacing: 3) {
                GridRow {
                    Color.clear.frame(width: 12, height: 12)
                    ForEach(0..<Attractions.kinds, id: \.self) { dot($0) }
                }
                ForEach(0..<Attractions.kinds, id: \.self) { row in
                    GridRow {
                        dot(row)
                        ForEach(0..<Attractions.kinds, id: \.self) { column in
                            AttractionCell(
                                label: "\(Self.kinds[row].name) to \(Self.kinds[column].name)",
                                value: $attractions[of: row, to: column])
                        }
                    }
                }
            }
            HStack(spacing: 10) {
                Label("Drawn", systemImage: "plus").foregroundStyle(.blue)
                Label("Avoids", systemImage: "minus").foregroundStyle(.orange)
            }
            .font(.caption)
            .labelStyle(.titleAndIcon)
            .accessibilityHidden(true)
        }
        .padding(12)
        .glassEffect(.regular, in: .rect(cornerRadius: 18))
    }

    private func dot(_ kind: Int) -> some View {
        Circle().fill(Self.kinds[kind].color).frame(width: 10, height: 10).accessibilityHidden(true)
    }
}

private struct AttractionCell: View {
    let label: String
    @Binding var value: Float
    @FocusState private var isFocused: Bool

    private var text: String { Double(value).formatted(.percent.precision(.fractionLength(0)).sign(strategy: .always(includingZero: false))) }

    var body: some View {
        Button {
            value = value >= 1 ? -1 : value + 0.25
        } label: {
            RoundedRectangle(cornerRadius: 5)
                .fill(.quaternary)
                .overlay {
                    RoundedRectangle(cornerRadius: 5)
                        .fill(value > 0 ? Color.blue : .orange)
                        .opacity(Double(abs(value)) * 0.9)
                }
                .overlay {
                    if value != 0 {
                        Image(systemName: value > 0 ? "plus" : "minus")
                            .font(.system(size: 9, weight: .bold))
                            .foregroundStyle(abs(value) > 0.5 ? Color.white : .primary)
                    }
                }
                .frame(width: 24, height: 24)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .focusable()
        .focused($isFocused)
        .onMoveCommand { direction in
            switch direction {
            case .up: value += 0.25
            case .down: value -= 0.25
            default: break
            }
        }
        .contextMenu {
            ForEach([1, 0.5, 0, -0.5, -1] as [Float], id: \.self) { choice in
                Button(Double(choice).formatted(.percent)) { value = choice }
            }
        }
        .help("\(label.prefix(1).uppercased() + label.dropFirst()): \(text)")
        .accessibilityLabel(label)
        .accessibilityValue(text)
        .accessibilityAdjustableAction { value += $0 == .increment ? 0.25 : -0.25 }
    }
}

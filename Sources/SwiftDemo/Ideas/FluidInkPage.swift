import SwiftUI

struct FluidInkPage: View {
    enum Palette: String, CaseIterable, Identifiable {
        case lagoon = "Lagoon", ember = "Ember", orchard = "Orchard", dusk = "Dusk"
        var id: Self { self }

        var inks: [SIMD3<Float>] {
            switch self {
            case .lagoon: [SIMD3(0, 0.30, 0.75), SIMD3(0, 0.62, 0.60), SIMD3(0.85, 0.10, 0.35)]
            case .ember: [SIMD3(0.90, 0.16, 0.05), SIMD3(0.95, 0.52, 0.05), SIMD3(0.45, 0.05, 0.30)]
            case .orchard: [SIMD3(0.12, 0.58, 0.22), SIMD3(0.92, 0.62, 0.08), SIMD3(0.80, 0.14, 0.18)]
            case .dusk: [SIMD3(0.22, 0.24, 0.62), SIMD3(0.55, 0.20, 0.66), SIMD3(0.20, 0.42, 0.60)]
            }
        }
    }

    @State private var scene = FluidInkScene()
    @State private var palette = Palette.lagoon
    @State private var swirl = 0.5
    @State private var isPaused = false
    /// With Reduce Motion the water moves only while the user does something, and settles afterwards.
    @State private var isStirred = false
    @State private var stirs = 0
    @State private var height = 1.0
    @State private var last: (point: CGPoint, time: Date)?
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        IdeaPage(
            page: .fluidInk,
            elements: "MTKView, Metal compute kernels, MPSImageGaussianBlur, DragGesture",
            steps: Self.steps, sources: Self.sources
        ) {
            MetalStage(scene: scene, isPaused: isPaused || (reduceMotion && !isStirred))
                .onGeometryChange(for: Double.self) { $0.size.height } action: { height = max($0, 1) }
                .gesture(
                    DragGesture(minimumDistance: 0)
                        .onChanged { move(to: $0.location, at: $0.time, amount: 0.22) }
                        .onEnded { _ in last = nil })
                .onContinuousHover { phase in
                    // Without a press the pointer only stirs.
                    if case .active(let point) = phase, !reduceMotion {
                        move(to: point, at: .now, amount: 0)
                    } else {
                        last = nil
                    }
                }
                .accessibilityElement()
                .accessibilityLabel("Ink swirling in water")
                .accessibilityAddTraits(.isImage)
                .accessibilityAction(named: "Drop Ink", drop)
        } controls: {
            Picker("Palette", selection: $palette) {
                ForEach(Palette.allCases) { Text($0.rawValue).tag($0) }
            }
            .fixedSize()
            Slider(value: $swirl, in: 0...1) { Text("Swirl") }
                .frame(width: 170)
            HStack {
                Button("Drop Ink", systemImage: "drop.fill", action: drop)
                Button("Clear", systemImage: "trash") {
                    scene.clear()
                    stir()
                }
                Button(isPaused ? "Play" : "Pause", systemImage: isPaused ? "play.fill" : "pause.fill") {
                    isPaused.toggle()
                }
                .labelStyle(.iconOnly)
                .help(isPaused ? "Play" : "Pause")
            }
            .fixedSize()
        }
        .onChange(of: palette, initial: true) { scene.inks = palette.inks }
        .onChange(of: swirl, initial: true) { scene.swirl = Float(swirl) }
        .onChange(of: colorScheme, initial: true) { scene.isDark = colorScheme == .dark }
        .onChange(of: reduceMotion, initial: true) { scene.drawsByItself = !reduceMotion }
        .task(id: stirs) {
            guard stirs > 0, (try? await Task.sleep(for: .seconds(2.5))) != nil else { return }
            isStirred = false
        }
    }

    private func drop() {
        scene.drop()
        stir()
    }

    /// Lets the water move, also when it was paused or stands still for Reduce Motion.
    private func stir() {
        isPaused = false
        isStirred = true
        stirs += 1
    }

    private func move(to point: CGPoint, at time: Date, amount: Float) {
        defer { last = (point, time) }
        if amount > 0, last == nil || !isStirred || isPaused { stir() }
        guard let last else { return }
        let scale = 1 / height
        scene.stroke(
            from: SIMD2(Float(last.point.x * scale), Float(last.point.y * scale)),
            to: SIMD2(Float(point.x * scale), Float(point.y * scale)),
            seconds: Float(time.timeIntervalSince(last.time)), amount: amount)
    }

    private static let steps = [
        "Two grids cover the stage. A coarse one stores which way the water flows in every cell, a fine one stores how much ink of which colour is there.",
        "A stroke drags the water near it along and leaves ink. The mark fades out as a soft bell shape, and follows the whole line between two pointer positions, so quick strokes have no gaps.",
        "Water cannot be squeezed. The program measures where the flow piles up, solves for the pressure that would push it apart, 24 rounds of averaging with the neighbours, and subtracts that push. What stays is a flow that can only go round, and that makes the whirls.",
        "To move the ink, each cell looks backwards along the flow and fetches what was there a moment ago. This cannot blow up, however fast the water runs.",
        "The coarse grid blurs small whirls away. Vorticity confinement finds their centres and spins them up a little. The Swirl slider sets how much.",
        "On light paper ink takes light away, so two colours on top of each other get darker. In dark mode the same ink gives off light: colours add up, and two blurs of a small copy make the glow.",
    ]

    private static let sources = [
        IdeaSource(
            title: "WebGL Fluid Simulation by Pavel Dobryakov", detail: "The order of the passes, warm-started pressure and the bloom.",
            url: "https://github.com/PavelDoGreat/WebGL-Fluid-Simulation"),
        IdeaSource(
            title: "GPU Gems, Chapter 38 by Mark Harris", detail: "The equations as passes over textures.",
            url: "https://developer.nvidia.com/gpugems/gpugems/part-vi-beyond-triangles/chapter-38-fast-fluid-dynamics-simulation-gpu"),
        IdeaSource(
            title: "Real-Time Fluid Dynamics for Games by Jos Stam", detail: "Looking backwards, the step that keeps it stable.",
            url: "https://www.dgp.toronto.edu/public_user/stam/reality/Research/pdf/GDC03.pdf"),
    ]
}

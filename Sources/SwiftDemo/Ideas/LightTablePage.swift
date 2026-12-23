import SwiftUI

struct LightTablePage: View {
    private enum Tool: Hashable { case light, wall, eraser }

    private static let lights: [(name: String, light: SIMD3<Float>, swatch: Color)] = [
        ("Amber", [9, 4.2, 1.1], Color(red: 1, green: 0.72, blue: 0.3)),
        ("Rose", [9, 0.8, 2.8], Color(red: 1, green: 0.3, blue: 0.52)),
        ("Violet", [4.2, 1.1, 9.5], Color(red: 0.62, green: 0.36, blue: 1)),
        ("Azure", [0.5, 2.6, 9.5], Color(red: 0.25, green: 0.6, blue: 1)),
        ("Mint", [0.6, 7, 3.4], Color(red: 0.28, green: 0.9, blue: 0.66)),
        ("White", [6, 6, 6], .white),
    ]

    @State private var scene = LightTableScene()
    @State private var tool = Tool.light
    @State private var color = 3
    /// Diameter of the brush in points.
    @State private var brush = 14.0
    @State private var size = CGSize.zero
    @State private var cursor: CGPoint?
    @State private var last: CGPoint?
    @FocusState private var isFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        IdeaPage(
            page: .lightTable, elements: "MTKView, Metal compute kernels, DragGesture",
            steps: [
                "Everything you paint is a texture: lamps have a colour, walls are solid and dark. Jump flooding turns "
                    + "it into a map of distances, so a ray can leap over empty space.",
                "Near a wall, light changes from pixel to pixel but a few directions are enough. Far away it is the "
                    + "other way round. Radiance cascades build on this trade.",
                "The first cascade has a probe at every cell, 4 directions and very short rays. Each next one has a "
                    + "quarter of the probes, four times the directions and rays four times as long. So all six cost the same.",
                "They are merged from far to near. A ray that hits something keeps that light. A ray that passes asks "
                    + "the next cascade what lies further on.",
                "Blending the four probes around a point too early draws rings around lamps. Here every ray is aimed "
                    + "at each of the four in turn, and only the finished answers are blended.",
                "Walls also throw back a part of the light they received in the last frame, so light goes around "
                    + "corners. Nothing is random, so there is no noise to clean up.",
            ],
            sources: [
                IdeaSource(
                    title: "Radiance Cascades for GameMaker",
                    detail: "Yaazarai. Compact shaders with several cures for the rings, among them the bilinear fix.",
                    url: "https://github.com/Yaazarai/GMShaders-Radiance-Cascades"),
                IdeaSource(
                    title: "Shaders_RadianceCascades", detail: "SimonDev. The same idea step by step, each in its own pass.",
                    url: "https://github.com/simondevyoutube/Shaders_RadianceCascades"),
                IdeaSource(
                    title: "Building Real-Time Global Illumination", detail: "Jason McGhee. An article you can paint in.",
                    url: "https://jason.today/rc"),
                IdeaSource(
                    title: "Holographic Radiance Cascades",
                    detail: "Freeman, Sannikov and Margel, 2025. A sharper successor for small lamps and hard shadows.",
                    url: "https://arxiv.org/abs/2505.02041"),
            ]
        ) {
            stage
        } controls: {
            Picker("Tool", selection: $tool) {
                Label("Light", systemImage: "lightbulb").help("Light").tag(Tool.light)
                Label("Wall", systemImage: "square.fill").help("Wall").tag(Tool.wall)
                Label("Eraser", systemImage: "eraser").help("Eraser").tag(Tool.eraser)
            }
            .pickerStyle(.segmented)
            .labelStyle(.iconOnly)
            .labelsHidden()
            .fixedSize()
            SwatchPicker(
                title: "Light Color", names: Self.lights.map(\.name),
                styles: Self.lights.map { AnyShapeStyle($0.swatch) },
                // Choosing a colour means painting with it.
                selection: Binding { color } set: { color = $0; tool = .light })
            HStack {
                Text("Size")
                Slider(value: $brush, in: 6...60).frame(width: 80).accessibilityLabel("Brush Size")
            }
            HStack {
                Button("Undo", systemImage: "arrow.uturn.backward") { scene.undo() }
                    .labelStyle(.iconOnly).help("Undo").disabled(!scene.canUndo)
                Button("Clear") { scene.clear() }
                Button("Start Over") { scene.reset() }
            }
            .fixedSize()
        }
        .onChange(of: reduceMotion, initial: true) { scene.isMoving = !reduceMotion }
        // By day some light comes in from outside, and walls darken the table next to them.
        .onChange(of: colorScheme, initial: true) {
            scene.sky = colorScheme == .dark ? [0.004, 0.005, 0.009] : [0.06, 0.075, 0.11]
        }
    }

    private var stage: some View {
        MetalStage(scene: scene)
            .onGeometryChange(for: CGSize.self) { $0.size } action: { size = $0 }
            .contentShape(.rect)
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { value in
                        if last == nil { scene.beginStroke() }
                        cursor = value.location
                        paint(from: last ?? value.location, to: value.location)
                        last = value.location
                    }
                    .onEnded { _ in last = nil }
            )
            .onContinuousHover { phase in
                if case .active(let place) = phase { cursor = place } else if !isFocused { cursor = nil }
            }
            .overlay {
                if let cursor {
                    Circle().strokeBorder(.white.opacity(0.8), lineWidth: 1).background { Circle().strokeBorder(.black.opacity(0.4), lineWidth: 2) }
                        .frame(width: brush, height: brush).position(cursor)
                        .allowsHitTesting(false).accessibilityHidden(true)
                }
            }
            .focusable()
            .focused($isFocused)
            .focusEffectDisabled()
            .onChange(of: isFocused) { if isFocused, cursor == nil { cursor = middle } }
            .onKeyPress(keys: [.leftArrow, .rightArrow, .upArrow, .downArrow, .space]) { press in
                if press.key == .space { dab() } else { move(press.key) }
                return .handled
            }
            .accessibilityElement()
            .accessibilityLabel("Light table with lamps, walls and their shadows")
            .accessibilityHint("Arrow keys move the brush, Space paints")
            .accessibilityAction(named: "Paint at the Brush") { dab() }
    }

    private var middle: CGPoint { CGPoint(x: size.width / 2, y: size.height / 2) }

    private func move(_ key: KeyEquivalent) {
        var place = cursor ?? middle
        switch key {
        case .leftArrow: place.x -= 12
        case .rightArrow: place.x += 12
        case .upArrow: place.y -= 12
        default: place.y += 12
        }
        cursor = CGPoint(x: min(max(place.x, 0), size.width), y: min(max(place.y, 0), size.height))
    }

    private func dab() {
        let place = cursor ?? middle
        cursor = place
        scene.beginStroke()
        paint(from: place, to: place)
    }

    private func paint(from start: CGPoint, to end: CGPoint) {
        guard size.width > 0 else { return }
        let scale = LightTableScene.scale(for: SIMD2(Float(size.width), Float(size.height)))
        scene.add(
            .init(
                from: LightTableScene.place(start, in: size), to: LightTableScene.place(end, in: size),
                radius: Float(brush) / 2 / scale, light: tool == .light ? Self.lights[color].light : .zero,
                erases: tool == .eraser))
    }
}

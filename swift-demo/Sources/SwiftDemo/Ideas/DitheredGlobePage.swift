import SwiftUI

struct DitheredGlobePage: View {
    private struct Inks {
        let name: String
        let ink, paper: SIMD3<Float>

        var swatch: AnyShapeStyle {
            func color(_ value: SIMD3<Float>) -> Color {
                Color(red: Double(value.x), green: Double(value.y), blue: Double(value.z))
            }
            // Two halves with a hard edge.
            return AnyShapeStyle(
                LinearGradient(
                    stops: [.init(color: color(ink), location: 0.5), .init(color: color(paper), location: 0.5)],
                    startPoint: .topLeading, endPoint: .bottomTrailing))
        }
    }

    private static let inks = [
        Inks(name: "Bone", ink: [0.12, 0.11, 0.10], paper: [0.93, 0.90, 0.82]),
        Inks(name: "Ember", ink: [0.20, 0.05, 0.09], paper: [1.00, 0.75, 0.50]),
        Inks(name: "Harbor", ink: [0.05, 0.13, 0.27], paper: [0.80, 0.92, 0.95]),
        Inks(name: "Phosphor", ink: [0.03, 0.14, 0.11], paper: [0.70, 0.96, 0.68]),
    ]

    @State private var scene = DitheredGlobeScene()
    @State private var pattern = DitheredGlobeScene.Pattern.blueNoise
    @State private var isPinned = true
    @State private var cell = 2.0
    @State private var ink = 0
    @State private var size = CGSize.zero
    @State private var lastDrag: CGSize?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        IdeaPage(
            page: .ditheredGlobe, elements: "MTKView, Metal fragment shaders, DragGesture",
            steps: [
                "A shader works out how bright each point of the world is: land from layered noise, light from one sun, "
                    + "the shadows that globe and ring cast on each other.",
                "Then every pixel is compared with a threshold from a small tile that repeats. Brighter becomes paper, "
                    + "darker becomes ink. No greys are left.",
                "Bayer thresholds make a neat weave. Blue noise has no order and no clumps. This tile is made at launch "
                    + "by always filling the emptiest spot next.",
                "Pin the pattern to the screen and turn the globe: the land slides under a fixed sieve, and every dot "
                    + "boils. Lucas Pope met this in Return of the Obra Dinn.",
                "Pin it to the globe and each dot belongs to a place on the ground. The tile is wrapped around the ball "
                    + "on the six sides of a cube.",
                "Near the edge the cells look too narrow for the pixels, so they double in size there. The picture has "
                    + "twice the resolution of the cells, which lets them turn and keep their shape.",
            ],
            sources: [
                IdeaSource(
                    title: "Obra Dithering", detail: "Daniel Ilett. How to rebuild the look, and why the pattern must follow the camera.",
                    url: "https://danielilett.com/2020-02-26-tut3-9-obra-dithering/"),
                IdeaSource(
                    title: "Shader Showcase: Return of the Obra Dinn",
                    detail: "Alan Zucconi. Links to Lucas Pope's own forum posts on pinning the dots to a sphere.",
                    url: "https://www.alanzucconi.com/?p=10365"),
                IdeaSource(
                    title: "Surface-Stable Fractal Dithering",
                    detail: "Rune Skovbo Johansen. Dots that stay on a surface and also keep their size.",
                    url: "https://github.com/runevision/Dither3D"),
                IdeaSource(
                    title: "dithering-shader", detail: "Niccolò Fanton. Bayer dithering pinned to the screen, for Three.js.",
                    url: "https://github.com/niccolofanton/dithering-shader"),
            ]
        ) {
            stage
        } controls: {
            Picker("Pattern", selection: $pattern) {
                Text("Blue Noise").tag(DitheredGlobeScene.Pattern.blueNoise)
                Text("Bayer").tag(DitheredGlobeScene.Pattern.bayer)
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .fixedSize()
            Picker("Pinned to", selection: $isPinned) {
                Text("Globe").tag(true)
                Text("Screen").tag(false)
            }
            .pickerStyle(.segmented)
            .fixedSize()
            HStack {
                Text("Dots")
                Slider(value: $cell, in: 1...8, step: 1).frame(width: 80).accessibilityLabel("Dot Size")
            }
            SwatchPicker(
                title: "Inks", names: Self.inks.map(\.name), styles: Self.inks.map(\.swatch), selection: $ink)
        }
        .onChange(of: pattern) { scene.pattern = pattern }
        .onChange(of: isPinned) { scene.isPinned = isPinned }
        .onChange(of: cell) { scene.cell = cell }
        .onChange(of: ink, initial: true) {
            scene.ink = Self.inks[ink].ink
            scene.paper = Self.inks[ink].paper
        }
        .onChange(of: colorScheme, initial: true) { scene.isDay = colorScheme == .light }
        .onChange(of: reduceMotion, initial: true) { scene.isIdleMoving = !reduceMotion }
    }

    private var stage: some View {
        MetalStage(scene: scene)
            .onGeometryChange(for: CGSize.self) { $0.size } action: { size = $0 }
            .contentShape(.rect)
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { value in
                        scene.isHeld = true
                        let last = lastDrag ?? .zero
                        scene.spin.turn(
                            by: radians(value.translation.width - last.width),
                            radians(value.translation.height - last.height))
                        lastDrag = value.translation
                    }
                    .onEnded { value in
                        lastDrag = nil
                        scene.isHeld = false
                        scene.spin.angleSpeed = reduceMotion ? 0 : radians(value.velocity.width)
                        scene.spin.tiltSpeed = reduceMotion ? 0 : radians(value.velocity.height)
                    }
            )
            .focusable()
            .focusEffectDisabled()
            .onKeyPress(keys: [.leftArrow, .rightArrow, .upArrow, .downArrow]) { press in
                switch press.key {
                case .leftArrow: push(-1, 0)
                case .rightArrow: push(1, 0)
                case .upArrow: push(0, -1)
                default: push(0, 1)
                }
                return .handled
            }
            .accessibilityElement()
            .accessibilityLabel("Globe with a ring and a moon, in dots of two colors")
            .accessibilityAdjustableAction { push($0 == .increment ? 1 : -1, 0) }
    }

    /// A finger's width on the globe turns it by as much as the ground under it.
    private func radians(_ points: CGFloat) -> Float {
        Float(points) / max(DitheredGlobeScene.radius(in: SIMD2(Float(size.width), Float(size.height))), 1)
    }

    private func push(_ angle: Float, _ tilt: Float) {
        if reduceMotion {
            scene.spin.turn(by: angle * 0.2, tilt * 0.12)
        } else {
            scene.spin.angleSpeed += angle * 0.9
            scene.spin.tiltSpeed += tilt * 0.5
        }
    }
}

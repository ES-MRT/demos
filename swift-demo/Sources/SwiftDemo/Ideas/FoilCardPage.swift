import SwiftUI

struct FoilCardPage: View {
    @State private var scene = FoilCardScene()
    @State private var finish = FoilFinish.rainbow
    @State private var isFlipped = false
    @FocusState private var isFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        IdeaPage(
            page: .foilCard, elements: "MTKView, Metal, ImageRenderer, Spring, onContinuousHover",
            steps: [
                "The card is printed in layers: sky, sun, sea, border, bird and lettering. Each one is a SwiftUI view turned into a picture once, at launch.",
                "For every pixel, the graphics processor sends a line from your eye to a tilted rectangle. Where it hits gives the spot on the card, so the perspective is exact without any 3D model.",
                "A layer that lies deeper is read a little further along that same line. That small shift makes the sun sink behind the border and the bird float in front of it.",
                "Real foil has thousands of tiny grooves. Light from two neighboring grooves travels a different distance, and that difference decides which color survives. The shader adds up five such rainbows.",
                "Every finish uses that same rule. Only the direction of the grooves changes: straight, along contour lines, random for each flake, around the sun, or by shard.",
                "The pointer sets a target angle and a spring moves the card there. The light, the glare and the shadow on the wall all follow from the angle.",
            ],
            sources: [
                IdeaSource(
                    title: "ShaderKit", detail: "Foil effects for SwiftUI by James Rochabrun (MIT).",
                    url: "https://github.com/jamesrochabrun/ShaderKit"),
                IdeaSource(
                    title: "Holographic Foil Cards", detail: "Layers behind a window in Unity, by Daniel Ilett (MIT).",
                    url: "https://github.com/daniel-ilett/shaders-holo-card"),
                IdeaSource(
                    title: "Pokemon Cards CSS", detail: "The idea of pointer-driven gradients, by Simon Goellner.",
                    url: "https://github.com/simeydotme/pokemon-cards-css"),
                IdeaSource(
                    title: "CD-ROM Shader: Diffraction Grating", detail: "Why grooves make rainbows, by Alan Zucconi.",
                    url: "https://www.alanzucconi.com/2017/07/15/cd-rom-shader-1/"),
            ]
        ) {
            GeometryReader { proxy in
                MetalStage(scene: scene)
                    .contentShape(.rect)
                    .onContinuousHover { phase in
                        switch phase {
                        case .active(let point): scene.pointer = Self.unit(point, in: proxy.size)
                        case .ended: scene.pointer = nil
                        }
                    }
                    .gesture(
                        DragGesture(minimumDistance: 0)
                            .onChanged {
                                isFocused = true
                                scene.pointer = Self.unit($0.location, in: proxy.size)
                            }
                            .onEnded { if hypot($0.translation.width, $0.translation.height) < 4 { isFlipped.toggle() } })
            }
            .focusable()
            .focused($isFocused)
            .focusEffectDisabled()
            .onKeyPress(keys: [.leftArrow, .rightArrow, .upArrow, .downArrow], phases: [.down, .repeat]) { press in
                scene.nudge(press.key)
                return .handled
            }
            .onKeyPress(.space) {
                isFlipped.toggle()
                return .handled
            }
            .accessibilityElement()
            .accessibilityLabel("Foil card, Halcyon, Keeper of the Ninth Tide")
            .accessibilityValue("\(isFlipped ? "Back" : "Front"), \(finish.title) finish")
            .accessibilityAddTraits(.isButton)
            .accessibilityAction { isFlipped.toggle() }
        } controls: {
            ViewThatFits(in: .horizontal) {
                finishPicker.pickerStyle(.segmented).fixedSize()
                finishPicker.pickerStyle(.menu).fixedSize()
            }
            Button("Flip Card", systemImage: "arrow.trianglehead.2.clockwise.rotate.90") { isFlipped.toggle() }
        }
        .onChange(of: finish) { scene.show(finish) }
        .onChange(of: isFlipped) {
            scene.isFlipped = isFlipped
            isFocused = true
        }
        .onChange(of: reduceMotion, initial: true) { scene.reduceMotion = reduceMotion }
        .onChange(of: colorScheme, initial: true) { scene.isDark = colorScheme == .dark }
    }

    private var finishPicker: some View {
        Picker("Finish", selection: $finish) {
            ForEach(FoilFinish.allCases, id: \.self) { Text($0.title) }
        }
        .labelsHidden()
    }

    /// From -1 to 1 on both axes, y down.
    private static func unit(_ point: CGPoint, in size: CGSize) -> CGPoint {
        CGPoint(
            x: min(max(point.x / max(size.width, 1) * 2 - 1, -1), 1),
            y: min(max(point.y / max(size.height, 1) * 2 - 1, -1), 1))
    }
}

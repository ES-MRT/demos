import SwiftUI

struct StickerPeelPage: View {
    @State private var scene = StickerPeelScene()
    @State private var isOverSticker = false
    @FocusState private var isFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        IdeaPage(
            page: .stickerPeel, elements: "MTKView, Metal, ImageRenderer, Spring, DragGesture",
            steps: [
                "Each sticker is a SwiftUI drawing turned into a picture. Copies of its silhouette, moved a few points in every direction, make the white die-cut edge.",
                "The peel is a sheet wrapped around an invisible cylinder. Ahead of the cylinder the sticker is flat. On it, the sheet bends up and over. Past half a turn it runs back, upside down.",
                "The shader works backward. For each pixel it asks which points of the sheet can end up there: up to two, one above the other. It draws the lower one first, then the white back.",
                "Where you pull sets the cylinder: its axis is at a right angle to your pull, and it rolls half as far as your hand moves, like real paper folded over.",
                "The curl's shadow is the same bent shape, moved away from the light and blurred. That one detail makes it look lifted.",
                "The pointer is tested against the picture's own transparency, so empty corners do nothing. Past a certain point the glue lets go and springs carry the sticker to your hand.",
            ],
            sources: [
                IdeaSource(
                    title: "Sticker Peel Demo", detail: "A flat fold with layered shadows in React, by Elisha Coad (MIT).",
                    url: "https://github.com/elishacoad/sticker-peel-demo"),
                IdeaSource(
                    title: "CapWords", detail: "Apple on the Design Award winner that made peeling a way to collect words.",
                    url: "https://developer.apple.com/articles/capwords"),
                IdeaSource(
                    title: "Page Curl Tutorial", detail: "The cylinder and its four cases, from the Solar2D community.",
                    url: "https://ggcrunchy.github.io/projects/GeometryArticles/PageCurl.html"),
                IdeaSource(
                    title: "Page Curl Forum Thread", detail: "Where that tutorial began.",
                    url: "https://forums.solar2d.com/t/page-curl-effect-using-graphics-2-0-and-shaders/335388"),
            ]
        ) {
            MetalStage(scene: scene)
                .contentShape(.rect)
                .onContinuousHover { phase in
                    if case .active(let point) = phase {
                        scene.look(at: point)
                        isOverSticker = scene.hasSticker(at: point)
                    } else {
                        isOverSticker = false
                    }
                }
                .pointerStyle(isOverSticker ? .grabIdle : nil)
                .gesture(
                    DragGesture(minimumDistance: 0)
                        .onChanged {
                            isFocused = true
                            scene.drag(from: $0.startLocation, to: $0.location)
                        }
                        .onEnded { _ in scene.release() })
                .focusable()
                .focused($isFocused)
                .focusEffectDisabled()
                .onKeyPress(keys: [.leftArrow, .rightArrow, .upArrow, .downArrow], phases: [.down, .repeat]) { press in
                    guard scene.isHolding else { return .ignored }
                    switch press.key {
                    case .leftArrow: scene.moveHeld(x: -1, y: 0)
                    case .rightArrow: scene.moveHeld(x: 1, y: 0)
                    case .upArrow: scene.moveHeld(x: 0, y: -1)
                    default: scene.moveHeld(x: 0, y: 1)
                    }
                    return .handled
                }
                .onKeyPress(.space) {
                    scene.togglePeel()
                    return .handled
                }
                .accessibilityElement()
                .accessibilityLabel("Laptop lid with \(StickerArt.names.count) stickers")
                .accessibilityValue("\(StickerArt.names[scene.selection]), \(scene.isHolding ? "in hand" : "stuck down")")
                .accessibilityAction { scene.togglePeel() }
                .accessibilityAction(named: "Move Left") { scene.moveHeld(x: -2, y: 0) }
                .accessibilityAction(named: "Move Right") { scene.moveHeld(x: 2, y: 0) }
                .accessibilityAction(named: "Move Up") { scene.moveHeld(x: 0, y: -2) }
                .accessibilityAction(named: "Move Down") { scene.moveHeld(x: 0, y: 2) }
        } controls: {
            Picker("Sticker", selection: $scene.selection) {
                ForEach(StickerArt.names.indices, id: \.self) { Text(StickerArt.names[$0]) }
            }
            .labelsHidden()
            .fixedSize()
            .disabled(scene.isHolding)
            Button(scene.isHolding ? "Stick Down" : "Peel Off") {
                scene.togglePeel()
                isFocused = true
            }
            .help("Then move it with the arrow keys")
            Button("Tidy Up") { scene.tidyUp() }
        }
        .onChange(of: reduceMotion, initial: true) { scene.reduceMotion = reduceMotion }
        .onChange(of: colorScheme, initial: true) { scene.isDark = colorScheme == .dark }
    }
}

/// The artwork, in a square of 170 points with room for the white edge and the curl.
enum StickerArt {
    static let names = ["Planet", "Cassette", "Summit Patch", "Fried Egg", "Mushroom", "Speech Bubble", "Daisy"]
    static let side = 170.0

    static func view(_ index: Int) -> AnyView {
        switch index {
        case 0: dieCut(planet)
        case 1: dieCut(cassette)
        case 2: dieCut(patch)
        case 3: dieCut(egg)
        case 4: dieCut(mushroom)
        case 5: dieCut(bubble)
        default: dieCut(daisy)
        }
    }

    /// The picture on top of its own silhouette, thickened in white.
    private static func dieCut(_ art: some View) -> AnyView {
        let renderer = ImageRenderer(content: art.frame(width: side, height: side))
        renderer.scale = 3
        let image = renderer.cgImage.map { Image(decorative: $0, scale: 3) } ?? Image(systemName: "seal.fill")
        return AnyView(
            ZStack {
                ForEach(0..<32, id: \.self) { step in
                    let angle = Double(step) / 32 * 2 * .pi
                    image.renderingMode(.template).foregroundStyle(.white).offset(x: 6 * cos(angle), y: 6 * sin(angle))
                }
                image
            })
    }

    private static func rgb(_ red: Double, _ green: Double, _ blue: Double) -> Color { Color(red: red, green: green, blue: blue) }
    private static let ink = rgb(0.13, 0.10, 0.25)

    private static var planet: some View {
        let ring = Ellipse().stroke(
            LinearGradient(colors: [rgb(1, 0.84, 0.40), rgb(1, 0.52, 0.50)], startPoint: .leading, endPoint: .trailing),
            lineWidth: 9
        ).frame(width: 128, height: 36)
        return ZStack {
            ring
            Circle()
                .fill(LinearGradient(colors: [rgb(0.56, 0.42, 1), rgb(0.24, 0.16, 0.66)], startPoint: .topLeading, endPoint: .bottomTrailing))
                .overlay {
                    VStack(spacing: 9) {
                        Capsule().fill(rgb(0.76, 0.66, 1)).frame(height: 7).offset(x: -18)
                        Capsule().fill(rgb(0.40, 0.88, 0.88)).frame(height: 10).offset(x: 22)
                        Capsule().fill(rgb(0.76, 0.66, 1).opacity(0.6)).frame(height: 5).offset(x: -26)
                    }
                    .offset(y: -8)
                }
                .clipShape(.circle)
                .frame(width: 88)
            ring.mask { Rectangle().frame(width: 150, height: 40).offset(y: 20) }
        }
        .rotationEffect(.degrees(-20))
    }

    private static var cassette: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 11).fill(rgb(1, 0.42, 0.36)).frame(width: 138, height: 90)
            RoundedRectangle(cornerRadius: 6).fill(rgb(1, 0.95, 0.84)).frame(width: 120, height: 55).offset(y: -9)
            VStack(spacing: 0) {
                rgb(1, 0.76, 0.28)
                rgb(0.16, 0.70, 0.68)
                rgb(0.16, 0.36, 0.62)
            }
            .frame(width: 120, height: 19).offset(y: 5)
            Text("night drive").font(.system(size: 13, weight: .bold, design: .rounded).italic()).foregroundStyle(ink).offset(y: -25)
            Capsule().fill(ink).frame(width: 74, height: 26).offset(y: 3)
            HStack(spacing: 28) {
                ForEach(0..<2, id: \.self) { _ in
                    Circle().stroke(.white, style: StrokeStyle(lineWidth: 5, dash: [3.6, 3.25])).frame(width: 13)
                }
            }
            .offset(y: 3)
            UnevenRoundedRectangle(topLeadingRadius: 7, topTrailingRadius: 7).fill(rgb(0.80, 0.26, 0.27)).frame(width: 82, height: 17).offset(y: 36.5)
        }
    }

    private static var patch: some View {
        ZStack {
            Circle().fill(LinearGradient(colors: [rgb(0.10, 0.28, 0.46), rgb(0.95, 0.52, 0.42), rgb(1, 0.84, 0.52)], startPoint: .top, endPoint: .bottom))
            Circle().fill(rgb(1, 0.95, 0.78)).frame(width: 40).offset(x: 14, y: -14)
            Path { path in
                path.addLines([CGPoint(x: 0, y: 104), CGPoint(x: 42, y: 50), CGPoint(x: 62, y: 74), CGPoint(x: 80, y: 58), CGPoint(x: 130, y: 112), CGPoint(x: 130, y: 134), CGPoint(x: 0, y: 134)])
            }
            .fill(rgb(0.15, 0.36, 0.44))
            Path { path in
                path.addLines([CGPoint(x: 42, y: 50), CGPoint(x: 28, y: 68), CGPoint(x: 37, y: 65), CGPoint(x: 43, y: 73), CGPoint(x: 49, y: 65), CGPoint(x: 55, y: 66)])
            }
            .fill(.white)
            Path { path in
                path.move(to: CGPoint(x: 0, y: 100))
                path.addQuadCurve(to: CGPoint(x: 130, y: 94), control: CGPoint(x: 62, y: 74))
                path.addLine(to: CGPoint(x: 130, y: 134))
                path.addLine(to: CGPoint(x: 0, y: 134))
            }
            .fill(rgb(0.07, 0.20, 0.28))
            Text("GO SLOWLY").font(.system(size: 13, weight: .heavy, design: .rounded)).tracking(1.5).foregroundStyle(rgb(1, 0.90, 0.70)).offset(y: 40)
        }
        .frame(width: 130, height: 130)
        .clipShape(.circle)
        .overlay { Circle().stroke(rgb(0.07, 0.20, 0.28), lineWidth: 5) }
        .overlay { Circle().stroke(rgb(1, 0.84, 0.52), style: StrokeStyle(lineWidth: 1.4, dash: [4, 3])).padding(6) }
    }

    private static var egg: some View {
        ZStack {
            Path { path in
                path.move(to: CGPoint(x: 30, y: 88))
                path.addCurve(to: CGPoint(x: 72, y: 26), control1: CGPoint(x: 14, y: 50), control2: CGPoint(x: 46, y: 40))
                path.addCurve(to: CGPoint(x: 142, y: 58), control1: CGPoint(x: 102, y: 10), control2: CGPoint(x: 134, y: 24))
                path.addCurve(to: CGPoint(x: 122, y: 122), control1: CGPoint(x: 152, y: 90), control2: CGPoint(x: 142, y: 104))
                path.addCurve(to: CGPoint(x: 30, y: 88), control1: CGPoint(x: 92, y: 154), control2: CGPoint(x: 42, y: 140))
            }
            .fill(LinearGradient(colors: [rgb(0.99, 0.97, 0.93), rgb(0.90, 0.87, 0.86)], startPoint: .top, endPoint: .bottom))
            .overlay {
                Circle().fill(RadialGradient(colors: [rgb(1, 0.82, 0.25), rgb(1, 0.60, 0.10)], center: .topLeading, startRadius: 6, endRadius: 58)).frame(width: 58)
                    .shadow(color: rgb(0.75, 0.55, 0.35).opacity(0.45), radius: 3, y: 3)
                Capsule().fill(.white.opacity(0.9)).frame(width: 17, height: 7).rotationEffect(.degrees(-35)).offset(x: -13, y: -15)
                HStack(spacing: 14) { ForEach(0..<2, id: \.self) { _ in Circle().fill(ink).frame(width: 5) } }.offset(y: 1)
                Path { $0.addArc(center: CGPoint(x: 85, y: 88), radius: 5, startAngle: .degrees(10), endAngle: .degrees(170), clockwise: false) }
                    .stroke(ink, style: StrokeStyle(lineWidth: 2.2, lineCap: .round))
            }
        }
    }

    private static var mushroom: some View {
        ZStack {
            UnevenRoundedRectangle(topLeadingRadius: 12, bottomLeadingRadius: 24, bottomTrailingRadius: 24, topTrailingRadius: 12)
                .fill(LinearGradient(colors: [rgb(0.90, 0.78, 0.66), rgb(1, 0.95, 0.87)], startPoint: .top, endPoint: .bottom))
                .frame(width: 48, height: 66).offset(y: 27)
            UnevenRoundedRectangle(topLeadingRadius: 62, bottomLeadingRadius: 20, bottomTrailingRadius: 20, topTrailingRadius: 62)
                .fill(LinearGradient(colors: [rgb(1, 0.40, 0.42), rgb(0.78, 0.12, 0.30)], startPoint: .top, endPoint: .bottom))
                .overlay {
                    Circle().fill(rgb(1, 0.95, 0.90)).frame(width: 25).offset(x: -10, y: -9)
                    Circle().fill(rgb(1, 0.95, 0.90)).frame(width: 17).offset(x: 31, y: 3)
                    Circle().fill(rgb(1, 0.95, 0.90)).frame(width: 14).offset(x: -43, y: 13)
                    Circle().fill(rgb(1, 0.95, 0.90)).frame(width: 9).offset(x: 14, y: -27)
                }
                .frame(width: 128, height: 74).offset(y: -22)
        }
    }

    private static var bubble: some View {
        ZStack {
            Path { path in
                path.move(to: CGPoint(x: 48, y: 104))
                path.addLine(to: CGPoint(x: 40, y: 142))
                path.addLine(to: CGPoint(x: 84, y: 108))
            }
            .fill(rgb(0.10, 0.72, 0.62))
            RoundedRectangle(cornerRadius: 28)
                .fill(LinearGradient(colors: [rgb(0.30, 0.88, 0.70), rgb(0.08, 0.68, 0.62)], startPoint: .top, endPoint: .bottom))
                .frame(width: 144, height: 86).offset(y: -15)
            VStack(spacing: -5) {
                Text("it works on").font(.system(size: 15, weight: .bold, design: .rounded))
                Text("mine").font(.system(size: 39, weight: .black, design: .rounded))
            }
            .foregroundStyle(ink).rotationEffect(.degrees(-4)).offset(y: -16)
        }
    }

    private static var daisy: some View {
        ZStack {
            ForEach(0..<9, id: \.self) { index in
                Capsule()
                    .fill(LinearGradient(colors: [rgb(1, 0.60, 0.80), rgb(1, 0.86, 0.92)], startPoint: .bottom, endPoint: .top))
                    .frame(width: 33, height: 58).offset(y: -38)
                    .rotationEffect(.degrees(Double(index) * 40))
            }
            Circle().fill(rgb(1, 0.78, 0.22)).frame(width: 46)
            HStack(spacing: 12) { ForEach(0..<2, id: \.self) { _ in Capsule().fill(ink).frame(width: 4.5, height: 8) } }.offset(y: -3)
            Path { $0.addArc(center: CGPoint(x: 85, y: 89), radius: 7, startAngle: .degrees(15), endAngle: .degrees(165), clockwise: false) }
                .stroke(ink, style: StrokeStyle(lineWidth: 2.4, lineCap: .round))
        }
    }
}

import SwiftUI

struct FlapBoardPage: View {
    @State private var board = FlapScene()
    @State private var text = ""
    @State private var hasSound = false
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        IdeaPage(
            page: .flapBoard,
            elements: "Metal, Core Text, AVAudioEngine, TextField, Toggle",
            steps: [
                "Every cell has a drum with \(Drum.count) flaps: a blank, the letters, digits, signs and seven colours. It turns one way only, so B to A is nearly a full turn.",
                "That is why the cells finish at different times. Nobody drew that rhythm, it comes from the distances on the drum.",
                "A flap shows the upper half of one letter on its front and the lower half of the next letter on its back. Halfway down the picture changes.",
                "The falling half is one rectangle that turns around the middle line. Dividing by its depth makes the near edge wider, which gives the perspective.",
                "Light does the rest: the front darkens as it tips forward, the back flashes, and its shadow closes over the half below.",
                "All cells share one picture of the letters and take two draw calls together. The app only counts flaps and angles.",
            ],
            sources: [
                IdeaSource(
                    title: "FlipOff",
                    detail: "A split-flap wall for the browser, with staggered cells and colours while they turn.",
                    url: "https://github.com/magnum6actual/flipoff"),
                IdeaSource(
                    title: "Splitflap by Yannick Loriot",
                    detail: "A UIKit view with four half tiles per cell and tokens in drum order.",
                    url: "https://github.com/yannickl/Splitflap"),
                IdeaSource(
                    title: "Split-Flap Display by Scott Bezek",
                    detail: "Plans and firmware for a real one, driven by stepper motors.",
                    url: "https://github.com/scottbez1/splitflap"),
                IdeaSource(
                    title: "Split-Flap Display on Wikipedia",
                    detail: "Where the boards were used, and why people miss the sound.",
                    url: "https://en.wikipedia.org/wiki/Split-flap_display"),
            ], isFullBleed: false
        ) {
            stage
        } controls: {
            TextField("Message", text: $text, prompt: Text("Your message"))
                .textFieldStyle(.roundedBorder)
                .frame(minWidth: 130, idealWidth: 220, maxWidth: 240)
                .onSubmit(show)
            Button("Show", action: show).disabled(text.allSatisfy(\.isWhitespace))
            Button("Next Message", systemImage: "forward.end") { board.showNext() }
            Toggle("Sound", systemImage: hasSound ? "speaker.wave.2" : "speaker.slash", isOn: $hasSound)
                .toggleStyle(.button)
                .labelStyle(.iconOnly)
                .help("Clatter")
        }
        .onChange(of: hasSound) { hasSound = board.clatter.setOn(hasSound) }
        .onChange(of: reduceMotion, initial: true) { board.isStill = reduceMotion }
        .onDisappear { _ = board.clatter.setOn(false) }
    }

    private func show() {
        guard !text.allSatisfy(\.isWhitespace) else { return }
        board.show(.words(text), held: true)
    }

    private var stage: some View {
        GeometryReader { geometry in
            let frame = FlapGrid(size: geometry.size).frame.insetBy(dx: -14, dy: -14)
            ZStack {
                RoundedRectangle(cornerRadius: 14)
                    .fill(LinearGradient(colors: housing, startPoint: .top, endPoint: .bottom))
                    .strokeBorder(
                        LinearGradient(colors: [.white.opacity(0.35), .white.opacity(0.04)], startPoint: .top, endPoint: .bottom))
                    .shadow(color: .black.opacity(isDark ? 0.7 : 0.35), radius: 22, y: 14)
                    .frame(width: frame.width, height: frame.height)
                    .position(x: frame.midX, y: frame.midY)
                MetalStage(scene: board)
            }
        }
        .background {
            LinearGradient(colors: wall, startPoint: .top, endPoint: .bottom).ignoresSafeArea()
        }
        .contentShape(.rect)
        .gesture(DragGesture(minimumDistance: 0).onChanged { board.spin(at: $0.location) })
        .accessibilityElement()
        .accessibilityLabel("Split-flap board")
        .accessibilityValue(board.message.spoken)
        .accessibilityAction(named: "Next Message") { board.showNext() }
    }

    private var isDark: Bool { scheme == .dark }
    private var housing: [Color] { isDark ? [Color(white: 0.13), Color(white: 0.07)] : [Color(white: 0.3), Color(white: 0.2)] }
    private var wall: [Color] {
        isDark
            ? [Color(red: 0.09, green: 0.08, blue: 0.08), Color(red: 0.03, green: 0.03, blue: 0.04)]
            : [Color(red: 0.95, green: 0.91, blue: 0.82), Color(red: 0.84, green: 0.77, blue: 0.65)]
    }
}

import SwiftUI

struct AnimationsPage: View {
    private enum Mode: String, CaseIterable, Identifiable {
        case timed, spring
        var id: Self { self }
    }

    /// Restarts the wait for the end when a setting changes the length of a running animation.
    private struct Run: Equatable {
        let phase: AnimationPlayer.Phase
        let started: Date
        let duration: TimeInterval
    }

    @State private var mode = Mode.timed
    @State private var timed = TimedSettings()
    @State private var spring = SpringSettings()
    @State private var player = AnimationPlayer()
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        FormPage(
            page: .animations, elements: "UnitCurve, Spring, TimelineView",
            note: """
                SwiftUI animations cannot be paused or skipped, so a TimelineView asks the curve or the spring for its \
                value on every frame. UnitCurve has no quartic, quintic, sine, exponential, elastic or bounce curve; \
                those are short formulas. The sample also plays with Reduce Motion on, because only you can start it.
                """
        ) {
            Section {
                VStack(spacing: 24) {
                    sample
                    playbackButtons
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 16)
                // Playback always runs from left to right, as in media players.
                .environment(\.layoutDirection, .leftToRight)
            }
            Section {
                Picker("Animation", selection: $mode.animation(reduceMotion ? nil : .default)) {
                    ForEach(Mode.allCases) { Text($0.rawValue.capitalized) }
                }
                .pickerStyle(.segmented)
                .labelsHidden()
                .buttonSizing(.flexible)
                .frame(width: 250)
                .frame(maxWidth: .infinity)
                .onChange(of: mode) { player.reset() }
            }
            switch mode {
            case .timed: timedSettings
            case .spring: springSettings
            }
        }
    }

    private var sample: some View {
        let duration = mode == .timed ? timed.totalDuration : spring.totalDuration
        return TimelineView(.animation(paused: player.phase != .playing)) { context in
            let value = value(at: context.date, duration: duration)
            Color.clear
                .frame(maxWidth: 400)
                .frame(height: 30)
                .overlay {
                    GeometryReader { lane in
                        Circle()
                            .fill(Color.green.gradient)
                            .frame(width: 30, height: 30)
                            .offset(x: value * (lane.size.width - 30))
                    }
                }
        }
        .accessibilityElement()
        .accessibilityLabel("Sample")
        .accessibilityValue(player.phase.rawValue.capitalized)
        .task(id: Run(phase: player.phase, started: player.started, duration: duration)) {
            guard player.phase == .playing, duration.isFinite else { return }
            try? await Task.sleep(for: .seconds(max(0, duration - player.elapsed(at: .now))))
            if !Task.isCancelled { player.finish() }
        }
    }

    private func value(at date: Date, duration: TimeInterval) -> Double {
        if player.phase == .idle { return 0 }
        let elapsed = player.elapsed(at: date)
        let ended = player.phase == .finished || elapsed >= duration
        return switch mode {
        case .timed: ended ? timed.endValue : timed.value(at: elapsed)
        case .spring: ended ? 1 : spring.value(at: elapsed)
        }
    }

    private var playbackButtons: some View {
        HStack(spacing: 18) {
            Button("Reset", systemImage: "backward.end.fill") { player.reset() }
                .disabled(player.phase == .idle)
            // One button for both, so it keeps the keyboard focus.
            let isPlaying = player.phase == .playing
            Button(isPlaying ? "Pause" : "Play", systemImage: isPlaying ? "pause.fill" : "play.fill") {
                if isPlaying { player.pause() } else { player.play() }
            }
            .buttonStyle(.borderedProminent)
            .controlSize(.extraLarge)
            Button("Skip to End", systemImage: "forward.end.fill") { player.finish() }
                .disabled(player.phase == .finished)
        }
        .labelStyle(.iconOnly)
        .buttonBorderShape(.circle)
        .controlSize(.large)
    }

    private var timedSettings: some View {
        Section {
            Picker("Easing", selection: $timed.easing) {
                Text(Easing.linear.title).tag(Easing.linear)
                ForEach(Easing.Family.allCases, id: \.self) { family in
                    Divider()
                    ForEach(Easing.Direction.allCases, id: \.self) { direction in
                        let easing = Easing.shaped(family, direction)
                        Text(easing.title).tag(easing)
                    }
                }
                Divider()
                ForEach(Easing.cssCurves, id: \.self) { Text($0.title) }
            }
            NumberRow(title: "Duration (ms)", value: $timed.milliseconds, range: 100...4000, step: 50, pageStep: 100)
            NumberRow(title: "Repeat Count", value: Binding { timed.repeatCount } set: { timed.repeatCount = $0.rounded() }, range: 0...10)
            Toggle("Reverse", isOn: $timed.reverse)
            Toggle("Alternate", isOn: $timed.alternate)
        } footer: {
            Text("A repeat count of 0 repeats forever.")
        }
    }

    private var springSettings: some View {
        Section {
            NumberRow(title: "Initial Velocity", value: $spring.velocity, range: -1000...1000, pageStep: 10)
            NumberRow(title: "Damping", value: $spring.damping, range: 0...1000, pageStep: 10)
            NumberRow(title: "Mass", value: $spring.mass, range: 0...100, pageStep: 10)
            NumberRow(title: "Stiffness", value: $spring.stiffness, range: 0...1000, pageStep: 10)
            NumberRow(
                title: "Epsilon", value: $spring.epsilon, range: 0.0001...0.01, step: 0.001, pageStep: 0.001,
                fractionDigits: 5)
            Toggle("Clamp", isOn: $spring.clamp)
        } footer: {
            Text("Epsilon is how close to the end the spring counts as settled. Without damping it never settles.")
        }
    }
}

/// A number you can type or step. The arrow keys take one step, Page Up and Page Down a larger one.
struct NumberRow: View {
    let title: String
    @Binding var value: Double
    let range: ClosedRange<Double>
    var step = 1.0
    var pageStep = 1.0
    var fractionDigits = 0

    var body: some View {
        Stepper(
            title, value: Binding { value } set: { set($0) }, in: range, step: step,
            format: .number.precision(.fractionLength(0...fractionDigits)).grouping(.never)
        )
        .onKeyPress(keys: [.upArrow, .downArrow, .pageUp, .pageDown]) { press in
            switch press.key {
            case .upArrow: set(value + step)
            case .downArrow: set(value - step)
            case .pageUp: set(value + pageStep)
            default: set(value - pageStep)
            }
            return .handled
        }
    }

    // Typed numbers are not limited by the stepper's range.
    private func set(_ new: Double) { value = min(max(new, range.lowerBound), range.upperBound) }
}

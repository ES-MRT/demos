import SwiftUI

struct ClampPage: View {
    private enum Unit: String, CaseIterable, Identifiable {
        case points = "Points", pixels = "Pixels", scaled = "Scaled Points"
        var id: Self { self }
    }

    @State private var maximum = 400.0
    @State private var threshold = 300.0
    @State private var unit = Unit.scaled
    @Environment(\.displayScale) private var displayScale
    @ScaledMetric private var textScale = 1.0

    private var pointsPerUnit: Double {
        switch unit {
        case .points: 1
        case .pixels: 1 / displayScale
        case .scaled: textScale
        }
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 20) {
                PageHeader(page: .clamp)
                ClampLayout(maximum: maximum * pointsPerUnit, threshold: threshold * pointsPerUnit) {
                    Form {
                        NumberRow(title: "Maximum Width", value: $maximum, range: 0...10_000, step: 10, pageStep: 100)
                        NumberRow(title: "Tightening Threshold", value: $threshold, range: 0...10_000, step: 10, pageStep: 100)
                        Picker("Unit", selection: $unit) {
                            ForEach(Unit.allCases) { Text($0.rawValue) }
                        }
                    }
                    .formStyle(.grouped)
                    .scrollDisabled(true)
                    .fixedSize(horizontal: false, vertical: true)
                    // A grouped form insets its rows by 20 points; without them the visible list has the clamped width.
                    .padding(.horizontal, -20)
                    // Keeps the controls usable when the maximum is tiny.
                    .frame(minWidth: 280)
                }
                GroupBox {
                    PageNote(
                        elements: "Layout, Form, Stepper",
                        note: "A SwiftUI frame stops at its maximum width at once. This custom layout slows down after the threshold. macOS does not scale text in apps, so scaled points are the same as points."
                    )
                    .padding(6)
                }
                .frame(maxWidth: 560)
            }
            .padding(20)
        }
    }
}

/// Gives its content the full width up to a threshold, then ever less of it, up to the maximum.
nonisolated struct ClampLayout: Layout {
    var maximum: Double
    var threshold: Double

    /// A cubic ease-out over three times the remaining distance starts at slope 1, so there is no jump at the threshold.
    static func width(available: Double, maximum: Double, threshold: Double) -> Double {
        guard threshold < maximum else { return min(available, maximum) }
        guard available > threshold else { return available }
        let distance = maximum - threshold
        let rest = 1 - min(1, (available - threshold) / (3 * distance))
        return threshold + distance * (1 - rest * rest * rest)
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let available = proposal.width ?? .infinity
        let sizes = subviews.map { $0.sizeThatFits(contentProposal(available: available, height: proposal.height)) }
        let width = sizes.map(\.width).max() ?? 0
        return CGSize(
            width: available.isFinite ? max(available, width) : width, height: sizes.map(\.height).max() ?? 0)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for subview in subviews {
            subview.place(
                at: CGPoint(x: bounds.midX, y: bounds.minY), anchor: .top,
                proposal: contentProposal(available: bounds.width, height: proposal.height))
        }
    }

    private func contentProposal(available: Double, height: CGFloat?) -> ProposedViewSize {
        ProposedViewSize(
            width: Self.width(available: available, maximum: maximum, threshold: threshold), height: height)
    }
}

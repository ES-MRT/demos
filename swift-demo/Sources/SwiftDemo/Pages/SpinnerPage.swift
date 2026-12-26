import SwiftUI

struct SpinnerPage: View {
    var body: some View {
        VStack(spacing: 24) {
            Spacer()
            VStack(spacing: 8) {
                ProgressView()
                    // The largest system spinner is 32 points.
                    .scaleEffect(2)
                    .frame(height: 64)
                    .accessibilityLabel("Loading")
                Text(DemoPage.spinner.title).font(.largeTitle.bold()).accessibilityAddTraits(.isHeader)
                Text(DemoPage.spinner.summary).foregroundStyle(.secondary)
            }
            Spacer()
            GroupBox {
                PageNote(
                    elements: "ProgressView",
                    note: "macOS has spinners up to 32 points, so this one is scaled up. The system keeps it turning when Reduce Motion is on."
                )
                .padding(6)
            }
        }
        .frame(maxWidth: 560)
        .padding(20)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

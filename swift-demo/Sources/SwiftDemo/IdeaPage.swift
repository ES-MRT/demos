import SwiftUI

/// Where an idea comes from: work by other people that the page was built after studying.
struct IdeaSource {
    let title: String
    let detail: String
    let url: String
}

/// A page that shows one unusual design: a stage that fills the window, controls that float over it,
/// and a "How It Works" popover with the technique and its origin.
struct IdeaPage<Stage: View, Controls: View>: View {
    let page: DemoPage
    let elements: String
    /// The technique in order, one short paragraph a step.
    let steps: [String]
    let sources: [IdeaSource]
    /// Whether the stage runs on behind the controls. One with text to read stops above them.
    var isFullBleed = true
    @ViewBuilder let stage: Stage
    @ViewBuilder let controls: Controls
    // `-study YES` opens the popover at launch.
    @State private var isExplaining = UserDefaults.standard.bool(forKey: "study")

    var body: some View {
        stage
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .ignoresSafeArea(edges: isFullBleed ? .bottom : [])
            .safeAreaInset(edge: .bottom) {
                // Controls that do not fit side by side go under each other.
                ViewThatFits(in: .horizontal) {
                    HStack(spacing: 16) { controls }
                    VStack(spacing: 10) { controls }
                }
                .padding(.horizontal, 18)
                .padding(.vertical, 10)
                .glassEffect(.regular, in: .rect(cornerRadius: 22))
                .padding(12)
            }
            .clipped()
            .toolbar {
                Button("How It Works", systemImage: "book") { isExplaining.toggle() }
                    .labelStyle(.titleAndIcon)
                    .popover(isPresented: $isExplaining, arrowEdge: .bottom) { explanation }
            }
    }

    private var explanation: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Text(page.title).font(.title2.bold()).accessibilityAddTraits(.isHeader)
                Text(page.summary).foregroundStyle(.secondary)
                ForEach(Array(steps.enumerated()), id: \.offset) { index, step in
                    HStack(alignment: .firstTextBaseline, spacing: 10) {
                        Image(systemName: "\(index + 1).circle.fill").foregroundStyle(.tint)
                            .accessibilityLabel("Step \(index + 1)")
                        Text(step)
                    }
                }
                Divider()
                Text("Studied From").font(.headline).accessibilityAddTraits(.isHeader)
                ForEach(sources, id: \.url) { source in
                    VStack(alignment: .leading, spacing: 2) {
                        if let url = URL(string: source.url) { Link(source.title, destination: url) }
                        Text(source.detail).font(.callout).foregroundStyle(.secondary)
                    }
                }
                Divider()
                PageNote(elements: elements, note: nil)
            }
            .fixedSize(horizontal: false, vertical: true)
            .padding(20)
        }
        .frame(width: 340, height: 480)
        // These links are real, unlike those of the other pages.
        .environment(\.openURL, OpenURLAction { _ in .systemAction })
    }
}

import SwiftUI

/// The centred symbol, title and summary at the top of a page, as in System Settings.
struct PageHeader: View {
    let page: DemoPage

    var body: some View {
        VStack(spacing: 8) {
            Image(systemName: page.symbol)
                .font(.system(size: 52, weight: .light))
                .foregroundStyle(.tint)
                .frame(height: 64)
                .accessibilityHidden(true)
            Text(page.title).font(.largeTitle.bold()).accessibilityAddTraits(.isHeader)
            Text(page.summary).foregroundStyle(.secondary).multilineTextAlignment(.center)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 12)
    }
}

/// Says which native elements a page is made of, and what macOS does not have.
struct PageNote: View {
    let elements: String
    let note: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Label { Text(elements).monospaced() } icon: { Image(systemName: "swift") }
            if let note { Text(note).foregroundStyle(.secondary) }
        }
        .font(.callout)
        .textSelection(.enabled)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// A page whose content is a grouped form: pass `Section`s.
struct FormPage<Content: View>: View {
    let page: DemoPage
    let elements: String
    var note: String?
    @ViewBuilder let content: Content

    var body: some View {
        Form {
            Section { PageHeader(page: page) }
            content
            Section("Made With") { PageNote(elements: elements, note: note) }
        }
        .formStyle(.grouped)
        .clampedScrollContent()
    }
}

/// A page with a header and little else, such as a button that opens a demo window.
struct StatusPage<Content: View>: View {
    let page: DemoPage
    let elements: String
    var note: String?
    @ViewBuilder let content: Content

    var body: some View {
        VStack(spacing: 24) {
            Spacer()
            PageHeader(page: page)
            content
            Spacer()
            GroupBox { PageNote(elements: elements, note: note).padding(6) }
        }
        .frame(maxWidth: 560)
        .padding(20)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// The large button that starts a demo.
struct RunDemoButton: View {
    var title = "Run the Demo"
    let action: () -> Void

    var body: some View {
        Button(title, action: action)
            .buttonStyle(.borderedProminent)
            .buttonBorderShape(.capsule)
            .controlSize(.extraLarge)
    }
}

extension View {
    /// Limits scrolled content to a readable width but keeps the scroller at the window's edge.
    func clampedScrollContent(maxWidth: CGFloat = 640) -> some View {
        modifier(ClampedScrollContent(maxWidth: maxWidth))
    }
}

private struct ClampedScrollContent: ViewModifier {
    let maxWidth: CGFloat
    @State private var width: CGFloat = 0

    func body(content: Content) -> some View {
        content
            .contentMargins(.horizontal, max(0, (width - maxWidth) / 2), for: .scrollContent)
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
    }
}

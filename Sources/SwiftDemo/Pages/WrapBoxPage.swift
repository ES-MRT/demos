import SwiftUI

struct WrapBoxPage: View {
    private static let words = """
        Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut labore et dolore \
        magna aliqua ut enim ad minim veniam quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo \
        consequat duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla \
        pariatur excepteur sint occaecat cupidatat non proident sunt in culpa qui officia deserunt mollit anim id \
        est laborum sed ut perspiciatis unde omnis iste natus error sit voluptatem
        """.capitalized.split(separator: " ").map(String.init)

    /// A tag is its place in the endless repetition of the words.
    @State private var tags = Array(0..<10)
    @State private var next = 10
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        FormPage(
            page: .wrapBox, elements: "Layout, Text, Button",
            note: "macOS has no view that wraps its items into lines. This is a small custom layout."
        ) {
            Section {
                FlowLayout(spacing: 6, lineSpacing: 6) {
                    ForEach(tags, id: \.self) { tag in
                        TagView(title: Self.words[tag % Self.words.count]) { tags.removeAll { $0 == tag } }
                            .transition(.opacity)
                    }
                    Button("Add Tag", systemImage: "plus") {
                        tags.append(next)
                        next += 1
                    }
                    .labelStyle(.iconOnly)
                    .buttonBorderShape(.circle)
                    .help("Add Tag")
                }
                .padding(.vertical, 4)
                .animation(reduceMotion ? nil : .snappy, value: tags)
            }
        }
    }
}

private struct TagView: View {
    let title: String
    let remove: () -> Void

    var body: some View {
        HStack(spacing: 0) {
            Text(title).lineLimit(1)
            Button(action: remove) {
                Label("Remove \(title)", systemImage: "xmark")
                    .labelStyle(.iconOnly)
                    .imageScale(.small)
                    .frame(width: 20, height: 20)
                    .contentShape(.rect)
            }
            .buttonStyle(.borderless)
            .help("Remove \(title)")
        }
        .padding(.leading, 12)
        .padding(.trailing, 4)
        .padding(.vertical, 2)
        .background(.quaternary, in: .capsule)
    }
}

/// Places views side by side from the leading edge and goes on in a new line when one does not fit.
nonisolated struct FlowLayout: Layout {
    var spacing: CGFloat
    var lineSpacing: CGFloat

    /// The items of each line. An item wider than the line gets a line of its own.
    static func lines(widths: [CGFloat], spacing: CGFloat, available: CGFloat) -> [Range<Int>] {
        var lines: [Range<Int>] = []
        var start = 0
        var used: CGFloat = 0
        for (index, width) in widths.enumerated() {
            if index > start, used + spacing + width > available {
                lines.append(start..<index)
                start = index
            }
            used = index == start ? width : used + spacing + width
        }
        if start < widths.count { lines.append(start..<widths.count) }
        return lines
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        arrange(subviews, available: proposal.width ?? .infinity).size
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (subview, frame) in zip(subviews, arrange(subviews, available: bounds.width).frames) {
            subview.place(
                at: CGPoint(x: bounds.minX + frame.minX, y: bounds.minY + frame.midY), anchor: .leading,
                proposal: ProposedViewSize(frame.size))
        }
    }

    private func arrange(_ subviews: Subviews, available: CGFloat) -> (frames: [CGRect], size: CGSize) {
        let sizes = subviews.map { subview -> CGSize in
            let ideal = subview.sizeThatFits(.unspecified)
            return ideal.width > available ? subview.sizeThatFits(ProposedViewSize(width: available, height: nil)) : ideal
        }
        var frames: [CGRect] = []
        var y: CGFloat = 0
        let lines = Self.lines(widths: sizes.map(\.width), spacing: spacing, available: available)
        for line in lines {
            let height = sizes[line].map(\.height).max() ?? 0
            var x: CGFloat = 0
            for size in sizes[line] {
                frames.append(CGRect(x: x, y: y, width: size.width, height: height))
                x += size.width + spacing
            }
            y += height + lineSpacing
        }
        return (frames, CGSize(width: frames.map(\.maxX).max() ?? 0, height: max(0, y - lineSpacing)))
    }
}

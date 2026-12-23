import SwiftUI

struct BottomSheetPage: View {
    @State private var isOpen = false
    @GestureState(resetTransaction: Transaction(animation: .snappy)) private var drag: CGFloat = 0
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        GeometryReader { proxy in
            let motion = SheetMotion(available: proxy.size.height)
            let height = motion.height(isOpen: isOpen, drag: drag)
            let progress = motion.progress(height)
            ZStack(alignment: .bottom) {
                StatusPage(
                    page: .bottomSheet, elements: "DragGesture, GestureState, UnevenRoundedRectangle",
                    note: """
                        A sheet on macOS drops from the top of a window and cannot be dragged, so this one is built from \
                        a bar, a panel and a drag gesture. Click the bar or drag it up. Escape, a click outside, the \
                        Close button or a drag down closes it.
                        """
                ) {}
                .padding(.bottom, SheetMotion.bar)
                .disabled(isOpen)
                .accessibilityHidden(isOpen)

                Color.black.opacity(0.35 * progress)
                    .onTapGesture { show(false) }
                    .allowsHitTesting(isOpen)
                    .accessibilityHidden(true)

                panel(progress: progress)
                    .frame(maxWidth: .infinity)
                    .frame(height: height, alignment: .top)
                    .background(.windowBackground)
                    .clipShape(shape(progress))
                    .overlay { shape(progress).stroke(.separator) }
                    // Global, because the panel moves under the pointer. High priority, so a drag is not also a click.
                    .highPriorityGesture(
                        DragGesture(minimumDistance: 5, coordinateSpace: .global)
                            .updating($drag) { value, drag, _ in drag = value.translation.height }
                            .onEnded { show(motion.opens(isOpen: isOpen, drag: $0.predictedEndTranslation.height)) }
                    )
            }
            .transaction { if reduceMotion { $0.animation = nil } }
        }
    }

    private func shape(_ progress: CGFloat) -> UnevenRoundedRectangle {
        UnevenRoundedRectangle(topLeadingRadius: 18 * progress, topTrailingRadius: 18 * progress)
    }

    private func panel(progress: CGFloat) -> some View {
        ZStack(alignment: .top) {
            Button { show(true) } label: {
                Text("Pull Up Here")
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, minHeight: SheetMotion.bar)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .opacity(1 - min(1, progress * 3))
            .disabled(isOpen)
            .accessibilityHidden(isOpen)
            .accessibilityHint("Opens the bottom sheet")

            sheet
                .opacity(progress)
                .disabled(!isOpen)
                .allowsHitTesting(isOpen)
                .accessibilityHidden(!isOpen)
        }
    }

    private var sheet: some View {
        Image(systemName: "arrow.down")
            .font(.system(size: 64, weight: .light))
            .foregroundStyle(.secondary)
            .accessibilityLabel("Pull down to close")
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .contentShape(.rect)
            .overlay(alignment: .top) {
                Capsule().fill(.tertiary).frame(width: 36, height: 5).padding(8).accessibilityHidden(true)
            }
            .overlay(alignment: .topTrailing) {
                Button("Close", systemImage: "xmark") { show(false) }
                    .labelStyle(.iconOnly)
                    .buttonStyle(.glass)
                    .buttonBorderShape(.circle)
                    .controlSize(.large)
                    .keyboardShortcut(.cancelAction)
                    .help("Close")
                    .padding(12)
            }
            .accessibilityElement(children: .contain)
            .accessibilityLabel("Bottom Sheet")
            .accessibilityAddTraits(.isModal)
    }

    private func show(_ open: Bool) {
        withAnimation(.snappy) { isOpen = open }
    }
}

/// The height of the panel, from the bar at rest to the open sheet. A drag down is positive.
struct SheetMotion {
    static let bar: CGFloat = 46
    let available: CGFloat

    var full: CGFloat { max(Self.bar + 1, available - 60) }

    func height(isOpen: Bool, drag: CGFloat) -> CGFloat {
        min(full, max(Self.bar, (isOpen ? full : Self.bar) - drag))
    }

    func progress(_ height: CGFloat) -> CGFloat { (height - Self.bar) / (full - Self.bar) }

    /// Whether the sheet ends open when a drag is heading for this distance.
    func opens(isOpen: Bool, drag: CGFloat) -> Bool {
        progress(height(isOpen: isOpen, drag: drag)) > 0.5
    }
}

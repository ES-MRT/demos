import AppKit
import SwiftUI

struct CarouselPage: View {
    private static let pageCount = 3

    @State private var position = ScrollPosition(id: 0)
    /// The scroll offset in pages: 0.5 is halfway between the first and the second.
    @State private var progress = 0.0
    @State private var dragStart: Double?
    @State private var vertical = false
    @State private var showsLines = false
    @State private var scrollWheel = true
    @State private var longSwipes = false
    @State private var hovered = false
    @State private var wheelMonitor: Any?
    @State private var lastWheelTurn = Date.distantPast
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var page: Int { Int(progress.rounded()) }

    var body: some View {
        let layout = vertical ? AnyLayout(HStackLayout(spacing: 0)) : AnyLayout(VStackLayout(spacing: 0))
        layout {
            // Keeps the pages centred.
            indicators.hidden()
            GeometryReader { pages(size: $0.size) }
                // A scroll view that touches the sidebar or the toolbar would continue under it.
                .padding(vertical ? .vertical : .horizontal, 1)
            indicators
                .accessibilityElement()
                .accessibilityLabel("Page")
                .accessibilityValue("\(page + 1) of \(Self.pageCount)")
                .accessibilityAdjustableAction { go(to: page + ($0 == .increment ? 1 : -1)) }
                .focusable()
                .onMoveCommand { go(to: page + ($0 == .right || $0 == .down ? 1 : -1)) }
        }
        // Only the second page can change the axis, so that page stays in view.
        .onChange(of: vertical) { position = ScrollPosition(id: 1) }
        .onHover { hovered = $0 }
        .onAppear(perform: watchWheel)
        .onDisappear {
            if let wheelMonitor { NSEvent.removeMonitor(wheelMonitor) }
            wheelMonitor = nil
        }
    }

    private func pages(size: CGSize) -> some View {
        let stack = vertical ? AnyLayout(VStackLayout(spacing: 0)) : AnyLayout(HStackLayout(spacing: 0))
        return ScrollView(vertical ? .vertical : .horizontal) {
            stack {
                introduction.frame(width: size.width, height: size.height).id(0)
                settings.frame(width: size.width, height: size.height).id(1)
                lastPage.frame(width: size.width, height: size.height).id(2)
            }
            .scrollTargetLayout()
        }
        .scrollIndicators(.never)
        .scrollTargetBehavior(PageSnapping(longSwipes: longSwipes, isActive: dragStart == nil))
        .scrollPosition($position)
        .onScrollGeometryChange(for: Double.self) {
            let (offset, length) = vertical ? ($0.contentOffset.y, size.height) : ($0.contentOffset.x, size.width)
            return length > 0 ? min(max(offset / length, 0), Double(Self.pageCount - 1)) : 0
        } action: {
            progress = $1
        }
        .gesture(drag(length: vertical ? size.height : size.width))
        // A scroll view keeps its old offset when its axis changes, so it starts anew.
        .id(vertical)
    }

    /// Scroll views on the Mac do not follow a mouse drag.
    private func drag(length: Double) -> some Gesture {
        DragGesture(minimumDistance: 8)
            .onChanged {
                let start = dragStart ?? progress
                dragStart = start
                let moved = vertical ? $0.translation.height : $0.translation.width
                let offset = min(max(start * length - moved, 0), length * Double(Self.pageCount - 1))
                if vertical { position.scrollTo(y: offset) } else { position.scrollTo(x: offset) }
            }
            .onEnded {
                guard let start = dragStart, length > 0 else { return }
                dragStart = nil
                let thrown = (vertical ? $0.predictedEndTranslation.height : $0.predictedEndTranslation.width) / length
                go(to: Int((start - (longSwipes ? thrown : min(max(thrown, -1), 1))).rounded()))
            }
    }

    private func go(to page: Int) {
        withAnimation(reduceMotion ? nil : .smooth) {
            position.scrollTo(id: min(max(page, 0), Self.pageCount - 1))
        }
    }

    /// SwiftUI cannot tell a wheel from a trackpad, and a wheel does not move a horizontal scroll view.
    private func watchWheel() {
        guard wheelMonitor == nil else { return }
        wheelMonitor = NSEvent.addLocalMonitorForEvents(matching: .scrollWheel) { event in
            guard hovered, !event.hasPreciseScrollingDeltas else { return event }
            let delta = event.scrollingDeltaY == 0 ? event.scrollingDeltaX : event.scrollingDeltaY
            // One turn of the wheel sends several events.
            if scrollWheel, delta != 0, lastWheelTurn.timeIntervalSinceNow < -0.3 {
                lastWheelTurn = .now
                go(to: page + (delta < 0 ? 1 : -1))
            }
            return nil
        }
    }

    private var indicators: some View {
        let layout = vertical ? AnyLayout(VStackLayout(spacing: 8)) : AnyLayout(HStackLayout(spacing: 8))
        let long = showsLines ? 28.0 : 8.0
        let short = showsLines ? 4.0 : 8.0
        return layout {
            ForEach(0..<Self.pageCount, id: \.self) { index in
                Capsule()
                    .fill(.primary)
                    .opacity(0.25 + 0.65 * max(0, 1 - abs(progress - Double(index))))
                    .frame(width: vertical ? short : long, height: vertical ? long : short)
            }
        }
        .padding(6)
        .frame(minWidth: 20, minHeight: 20)
        .padding(6)
    }

    private var introduction: some View {
        StatusPage(
            page: .carousel, elements: "ScrollView, scrollTargetBehavior, scrollPosition",
            note: """
                macOS has no paged view and no page dots. The pages are a scroll view that stops at each page; \
                the indicators are drawn here. Turning pages with a mouse drag or a wheel is added here too.
                """
        ) {
            EmptyView()
        }
    }

    private var settings: some View {
        Form {
            Picker("Orientation", selection: $vertical) {
                Text("Horizontal").tag(false)
                Text("Vertical").tag(true)
            }
            Picker("Page Indicators", selection: $showsLines) {
                Text("Dots").tag(false)
                Text("Lines").tag(true)
            }
            Toggle("Scroll Wheel", isOn: $scrollWheel)
            Toggle("Long Swipes", isOn: $longSwipes)
        }
        .formStyle(.grouped)
        // The form would take the swipes that should turn the page.
        .scrollDisabled(true)
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: 440)
    }

    private var lastPage: some View {
        ContentUnavailableView {
            Label("Another Page", systemImage: "book.pages")
        } description: {
            Text("This is the last one.")
        } actions: {
            RunDemoButton(title: "Return to First Page") { go(to: 0) }
        }
    }
}

/// Stops at a page, except during a mouse drag: view alignment also moves offsets set in code.
private struct PageSnapping: ScrollTargetBehavior {
    let longSwipes: Bool
    let isActive: Bool

    func updateTarget(_ target: inout ScrollTarget, context: TargetContext) {
        guard isActive else { return }
        ViewAlignedScrollTargetBehavior(limitBehavior: longSwipes ? .never : .alwaysByOne)
            .updateTarget(&target, context: context)
    }
}

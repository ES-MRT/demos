import AppKit
import SwiftUI

struct ViewSwitcherPage: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        StatusPage(
            page: .viewSwitcher, elements: "NSSegmentedControl, ToolbarItem, safeAreaBar",
            note: """
                SwiftUI's segmented picker shows no icon next to a label, so the switcher is the AppKit control with a badge \
                on top. macOS has no tab bar at the bottom of a window, so the one for narrow windows is made of buttons. \
                Command-1 to Command-4 pick a view.
                """
        ) {
            RunDemoButton { openWindow(value: DemoWindow.viewSwitcher) }
        }
    }
}

private enum ClockView: String, CaseIterable, Identifiable {
    case world, alarm, stopwatch, timer

    var id: Self { self }
    var title: String { rawValue.capitalized }
    var badge: Int { self == .stopwatch ? 3 : 0 }

    var symbol: String {
        switch self {
        case .world: "globe"
        case .alarm: "alarm"
        case .stopwatch: "stopwatch"
        case .timer: "timer"
        }
    }

    var summary: String {
        switch self {
        case .world: "See what time it is in other cities."
        case .alarm: "Get a sound at a time you set."
        case .stopwatch: "Measure how long something takes. Three laps are new."
        case .timer: "Count down to zero from a length you choose."
        }
    }

    var key: KeyEquivalent {
        switch self {
        case .world: "1"
        case .alarm: "2"
        case .stopwatch: "3"
        case .timer: "4"
        }
    }
}

struct ViewSwitcherDemo: View {
    @State private var selection = ClockView.world
    @State private var isCompact = false

    var body: some View {
        ContentUnavailableView(
            selection.title, systemImage: selection.symbol, description: Text(selection.summary)
        )
        .frame(minWidth: 360, maxWidth: .infinity, minHeight: 200, maxHeight: .infinity)
        .safeAreaBar(edge: .bottom) {
            if isCompact { bottomBar }
        }
        .background { shortcuts }
        .onGeometryChange(for: Bool.self) { $0.size.width <= 550 } action: { isCompact = $0 }
        .navigationTitle("View Switcher Demo")
        .toolbar(removing: isCompact ? nil : .title)
        .toolbar {
            if !isCompact {
                ToolbarItem(placement: .principal) {
                    ClockSegments(selection: $selection).overlay { segmentBadges }
                }
            }
        }
    }

    /// Segments have no badge of their own. They are equally wide, so four equal cells line up with them.
    private var segmentBadges: some View {
        HStack(spacing: 0) {
            ForEach(ClockView.allCases) { view in
                Color.clear.overlay(alignment: .topTrailing) {
                    if view.badge > 0 { CountBadge(count: view.badge).offset(x: 6, y: 1) }
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private var bottomBar: some View {
        HStack(spacing: 0) {
            ForEach(ClockView.allCases) { view in
                Button { selection = view } label: {
                    VStack(spacing: 3) {
                        Image(systemName: view.symbol)
                            .font(.title2)
                            .overlay(alignment: .topTrailing) {
                                if view.badge > 0 { CountBadge(count: view.badge).offset(x: 12, y: -5) }
                            }
                        Text(view.title).font(.caption)
                    }
                    .foregroundStyle(selection == view ? AnyShapeStyle(.tint) : AnyShapeStyle(.secondary))
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 8)
                    .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(view.title)
                .accessibilityValue(view.badge > 0 ? "\(view.badge) new" : "")
                .accessibilityAddTraits(selection == view ? .isSelected : [])
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("View")
    }

    private var shortcuts: some View {
        ForEach(ClockView.allCases) { view in
            Button(view.title) { selection = view }
                .keyboardShortcut(view.key)
        }
        .opacity(0)
        .focusable(false)
        .accessibilityHidden(true)
    }
}

/// AppKit, because a segmented `Picker` drops the icon of a label.
private struct ClockSegments: NSViewRepresentable {
    @Binding var selection: ClockView

    func makeNSView(context: Context) -> NSSegmentedControl {
        let views = ClockView.allCases
        let control = NSSegmentedControl(
            labels: views.map(\.title), trackingMode: .selectOne,
            target: context.coordinator, action: #selector(Coordinator.select))
        for (index, view) in views.enumerated() {
            let description = view.badge > 0 ? "\(view.badge) new" : nil
            control.setImage(NSImage(systemSymbolName: view.symbol, accessibilityDescription: description), forSegment: index)
        }
        control.segmentDistribution = .fillEqually
        control.controlSize = .large
        if #available(macOS 27, *) { control.role = .tabs }
        control.setAccessibilityLabel("View")
        return control
    }

    func updateNSView(_ control: NSSegmentedControl, context: Context) {
        context.coordinator.selection = $selection
        control.selectedSegment = ClockView.allCases.firstIndex(of: selection) ?? 0
    }

    func makeCoordinator() -> Coordinator { Coordinator(selection: $selection) }

    final class Coordinator: NSObject {
        var selection: Binding<ClockView>

        init(selection: Binding<ClockView>) { self.selection = selection }

        @objc func select(_ sender: NSSegmentedControl) {
            selection.wrappedValue = ClockView.allCases[sender.selectedSegment]
        }
    }
}

private struct CountBadge: View {
    let count: Int

    var body: some View {
        Text(count, format: .number)
            .font(.caption2.bold())
            .foregroundStyle(.white)
            .padding(.horizontal, 5)
            .background(.tint, in: .capsule)
    }
}

import SwiftUI

struct NavigationViewPage: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        StatusPage(
            page: .navigationView, elements: "NavigationStack, navigationDestination, Menu",
            note: """
                The stack, its slide and its Back button come from macOS. The Earlier Pages menu and the Escape key are \
                added here: Escape goes back, and closes the window on the first page.
                """
        ) {
            RunDemoButton { openWindow(value: DemoWindow.navigationView) }
        }
    }
}

struct NavigationViewDemo: View {
    @State private var path: [Int] = []
    @Environment(\.dismissWindow) private var dismissWindow

    var body: some View {
        NavigationStack(path: $path) {
            page(1).navigationDestination(for: Int.self) { page($0) }
        }
        .frame(minWidth: 360, minHeight: 360)
        .onEscape { if path.isEmpty { dismissWindow() } else { path.removeLast() } }
    }

    private func page(_ number: Int) -> some View {
        VStack(spacing: 18) {
            switch number {
            case 1:
                RunDemoButton(title: "Open Page 2") { path.append(2) }
                RunDemoButton(title: "Open Page 3") { path.append(3) }
            case 2: RunDemoButton(title: "Open Page 4") { path.append(4) }
            case 4: RunDemoButton(title: "Open Page 3") { path.append(3) }
            default: Text("Page \(number)").font(.largeTitle)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Page \(number)")
        .navigationSubtitle("Navigation View Demo")
        .toolbar {
            if !path.isEmpty {
                ToolbarItem {
                    Menu("Earlier Pages", systemImage: "clock.arrow.circlepath") {
                        let pages = [1] + path.dropLast()
                        ForEach(pages.indices.reversed(), id: \.self) { index in
                            Button("Page \(pages[index])") { path.removeLast(path.count - index) }
                        }
                    }
                    .help("Earlier Pages")
                }
            }
        }
    }
}

extension View {
    /// Runs the action on Escape wherever the focus is, which `onExitCommand` does not.
    func onEscape(isEnabled: Bool = true, _ action: @escaping () -> Void) -> some View {
        background {
            Button("Close", action: action)
                .keyboardShortcut(.cancelAction)
                .disabled(!isEnabled)
                .opacity(0)
                .focusable(false)
                .accessibilityHidden(true)
        }
    }
}

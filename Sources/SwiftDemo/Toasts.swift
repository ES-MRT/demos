import SwiftUI

struct Toast: Identifiable {
    let id = UUID()
    var title: String
    var buttonTitle: String?
    /// Shown at once; the toast it interrupts comes back afterwards.
    var isUrgent = false
    var action: () -> Void = {}
}

/// macOS has no toast. This shows one message at a time and queues the rest.
@Observable
final class ToastQueue {
    private(set) var toasts: [Toast] = []
    var current: Toast? { toasts.first }

    func show(_ title: String, button: String? = nil, action: @escaping () -> Void = {}) {
        show(Toast(title: title, buttonTitle: button, action: action))
    }

    /// Showing a toast that is already queued updates it in place.
    func show(_ toast: Toast) {
        if let index = toasts.firstIndex(where: { $0.id == toast.id }) {
            toasts[index] = toast
        } else if toast.isUrgent {
            toasts.insert(toast, at: 0)
        } else {
            toasts.append(toast)
        }
    }

    func dismiss(_ id: Toast.ID) { toasts.removeAll { $0.id == id } }
    func dismissAll() { toasts.removeAll() }
}

extension View {
    /// Shows the queue's toasts over this view and hands the queue to its children.
    func toasts(_ queue: ToastQueue) -> some View {
        overlay(alignment: .bottom) { ToastOverlay(queue: queue) }.environment(queue)
    }
}

private struct ToastOverlay: View {
    let queue: ToastQueue
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hovered = false

    var body: some View {
        ZStack {
            if let toast = queue.current {
                ToastView(toast: toast) { queue.dismiss(toast.id) }
                    .onHover { hovered = $0 }
                    .transition(reduceMotion ? .opacity : .move(edge: .bottom).combined(with: .opacity))
                    .id(toast.id)
                    // Restarts with the title, so an updated toast gets its full time again.
                    .task(id: [toast.title, "\(hovered)"]) {
                        guard !hovered else { return }
                        try? await Task.sleep(for: .seconds(5))
                        if !Task.isCancelled { queue.dismiss(toast.id) }
                    }
            }
        }
        .padding(20)
        .animation(.snappy, value: queue.current?.id)
        .onChange(of: queue.current?.id) { hovered = false }
        .onChange(of: queue.current.map { [$0.id.uuidString, $0.title] }) { _, toast in
            if let toast { AccessibilityNotification.Announcement(toast[1]).post() }
        }
    }
}

private struct ToastView: View {
    let toast: Toast
    let dismiss: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Text(toast.title).monospacedDigit().lineLimit(2)
            if let title = toast.buttonTitle {
                Button(title) {
                    toast.action()
                    dismiss()
                }
                .buttonBorderShape(.capsule)
            }
            Button(action: dismiss) {
                Label("Dismiss", systemImage: "xmark")
                    .labelStyle(.iconOnly)
                    .frame(width: 24, height: 24)
                    .contentShape(.rect)
            }
            .buttonStyle(.borderless)
        }
        .padding(.leading, 16)
        .padding(.trailing, 10)
        .padding(.vertical, 8)
        .glassEffect(.regular, in: .capsule)
        .frame(maxWidth: 480)
        .onExitCommand(perform: dismiss)
    }
}

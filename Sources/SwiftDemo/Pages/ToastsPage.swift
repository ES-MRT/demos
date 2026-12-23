import SwiftUI

/// Lives outside the page, because its toast stays when the page is left.
@Observable
private final class DeletedItems {
    static let shared = DeletedItems()
    private var toast = Toast(title: "")
    private var count = 0

    func isShown(in queue: ToastQueue) -> Bool { queue.toasts.contains { $0.id == toast.id } }

    func deleteOne(in queue: ToastQueue) {
        if !isShown(in: queue) {
            toast = Toast(title: "", buttonTitle: "Undo", isUrgent: true)
            count = 0
        }
        count += 1
        let count = count
        toast.title = count == 1 ? "“Holiday Photo” deleted" : "\(count) items deleted"
        toast.action = {
            queue.show(Toast(title: "Restoring \(count) \(count == 1 ? "item" : "items")", isUrgent: true))
        }
        queue.show(toast)
    }

    func dismiss(from queue: ToastQueue) { queue.dismiss(toast.id) }
}

struct ToastsPage: View {
    @Environment(ToastQueue.self) private var toasts
    private let deleted = DeletedItems.shared

    var body: some View {
        FormPage(
            page: .toasts, elements: "glassEffect, overlay, transition",
            note: "macOS has no toast. This one is a glass capsule over the window that shows one message at a time. The pointer over it keeps it open."
        ) {
            Section {
                LabeledContent("Simple Toast") {
                    Button("Show") { toasts.show("This is a toast") }
                }
                LabeledContent("Toast With an Action") {
                    HStack {
                        Button("Dismiss This Toast", systemImage: "trash") { deleted.dismiss(from: toasts) }
                            .labelStyle(.iconOnly)
                            .buttonStyle(.borderless)
                            .help("Dismiss This Toast")
                            .disabled(!deleted.isShown(in: toasts))
                        Button("Show") { deleted.deleteOne(in: toasts) }
                    }
                }
                LabeledContent("Toast With a Long Title") {
                    Button("Show") {
                        toasts.show(
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua")
                    }
                }
                LabeledContent("Dismiss All Toasts") {
                    Button("Dismiss") { toasts.dismissAll() }
                }
            }
        }
    }
}

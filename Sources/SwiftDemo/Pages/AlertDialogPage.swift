import SwiftUI

struct AlertDialogPage: View {
    @Environment(ToastQueue.self) private var toasts
    @State private var isPresented = false
    @State private var lastToast: Toast?

    var body: some View {
        StatusPage(
            page: .alertDialog, elements: "alert, ButtonRole, keyboardShortcut",
            note: "macOS places the buttons itself, side by side or stacked. Return saves, Escape cancels and Command-D discards."
        ) {
            RunDemoButton(title: "Show Alert") { isPresented = true }
        }
        .alert("Save your changes?", isPresented: $isPresented) {
            Button("Save") { respond("save") }.keyboardShortcut(.defaultAction)
            Button("Discard", role: .destructive) { respond("discard") }.keyboardShortcut("d")
            Button("Cancel", role: .cancel) { respond("cancel") }
        } message: {
            Text("The open document has changes that are not saved. If you discard them, they are lost.")
        }
    }

    private func respond(_ response: String) {
        if let lastToast { toasts.dismiss(lastToast.id) }
        let toast = Toast(title: "Response: \(response)")
        toasts.show(toast)
        lastToast = toast
    }
}

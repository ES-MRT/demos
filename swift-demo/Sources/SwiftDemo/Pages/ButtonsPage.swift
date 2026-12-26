import SwiftUI

struct ButtonsPage: View {
    var body: some View {
        FormPage(
            page: .buttons, elements: "Menu(primaryAction:), .buttonStyle(.bordered, .borderless)",
            note: "A click on the button runs its action, and a click on the arrow opens its menu."
        ) {
            Section("Regular") { SplitButtonRow().buttonStyle(.bordered) }
            Section("Flat") { SplitButtonRow().buttonStyle(.borderless) }
        }
    }
}

private struct SplitButtonRow: View {
    @Environment(ToastQueue.self) private var toasts

    var body: some View {
        HStack(spacing: 12) {
            splitButton { Label("Open", systemImage: "folder").labelStyle(.iconOnly) }.help("Open")
            splitButton { Text("Open") }
            splitButton { Label("Open", systemImage: "folder").labelStyle(.titleAndIcon) }
        }
        .menuStyle(.button)
        .controlSize(.large)
        .fixedSize()
        .frame(maxWidth: .infinity)
        .padding(.vertical, 6)
    }

    private func splitButton(@ViewBuilder label: () -> some View) -> some View {
        Menu {
            ForEach(1...3, id: \.self) { item in
                Button("Item \(item)") { toasts.show("Item \(item) chosen") }
            }
        } label: {
            label()
        } primaryAction: {
            toasts.show("Open pressed")
        }
    }
}

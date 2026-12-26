import SwiftUI

struct BannerPage: View {
    @Environment(ToastQueue.self) private var toasts
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isShown = true
    @State private var title = "Metered connection: updates are paused"
    @State private var buttonTitle = "Network Settings"
    @State private var hasButton = true
    @State private var isProminent = false

    var body: some View {
        FormPage(
            page: .banner, elements: "safeAreaBar, Label, Button",
            note: "macOS has no banner control. This one is a bar with a label and a button, held at the top of the page."
        ) {
            Section {
                Toggle("Show Banner", isOn: $isShown)
                TextField("Title", text: $title)
                HStack {
                    TextField("Button", text: $buttonTitle).disabled(!hasButton)
                    Toggle("Show Button", isOn: $hasButton).labelsHidden()
                }
                Toggle("Prominent Button", isOn: $isProminent).disabled(!hasButton)
            }
        }
        .safeAreaBar(edge: .top, spacing: 0) {
            VStack(spacing: 0) {
                if isShown {
                    BannerView(title: title, buttonTitle: hasButton ? buttonTitle : "", isProminent: isProminent) {
                        toasts.show("Banner button clicked")
                    }
                    .transition(reduceMotion ? .opacity : .move(edge: .top).combined(with: .opacity))
                }
            }
            .frame(maxWidth: .infinity)
            .clipped()
        }
        .animation(.smooth, value: isShown)
        .onChange(of: isShown) {
            if isShown { AccessibilityNotification.Announcement(title).post() }
        }
    }
}

private struct BannerView: View {
    let title: String
    let buttonTitle: String
    let isProminent: Bool
    let action: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 12) {
                Label(title, systemImage: "info.circle").frame(maxWidth: .infinity, alignment: .leading)
                if !buttonTitle.trimmingCharacters(in: .whitespaces).isEmpty {
                    if isProminent {
                        Button(buttonTitle, action: action).buttonStyle(.borderedProminent)
                    } else {
                        Button(buttonTitle, action: action)
                    }
                }
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 8)
            .frame(minHeight: 40)
            Divider()
        }
        .background(.bar)
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Banner")
    }
}

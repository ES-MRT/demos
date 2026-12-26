import SwiftUI

struct MessagesPage: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        StatusPage(
            page: .messages, elements: "KeyframeAnimator, PhaseAnimator, TextRenderer, matchedGeometryEffect, Canvas",
            note: """
                Send a text, pick an effect with the sparkles, double-click a bubble to react and click a picture to open it. \
                The people are made up: their answers are written in the app and nothing leaves the window.
                """
        ) {
            RunDemoButton(title: "Open Messages") { openWindow(value: DemoWindow.messages) }
        }
    }
}

import SwiftUI

struct StyleClassesPage: View {
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        StatusPage(
            page: .styleClasses, elements: "ButtonStyle, Font, Material, ToggleStyle, Glass, Form",
            note: """
                macOS has no class names for styles. Views take modifiers instead, and each sample shows its modifier when \
                you point at it. Coloured text fields, joined fields, round check marks and cards you can click are not \
                system styles, so they are built here from system parts.
                """
        ) {
            RunDemoButton { openWindow(value: DemoWindow.styleClasses) }
        }
    }
}

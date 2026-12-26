import SwiftUI

struct TabViewPage: View {
    var body: some View {
        StatusPage(
            page: .tabView, elements: "NSWindow tabs, NSWindowTab, NSWindowTabGroup",
            note: """
                Every tab is a window, so dragging, detaching and the tab overview come from macOS. The native tab bar \
                has no pinned tabs, its context menu is closed to apps, and it cannot take dropped text. Pinning is built \
                here, the actions are in the Tab menu, the toolbar and the page's context menu, and text is dropped on the page.
                """
        ) {
            RunDemoButton { TabWindows.shared.newWindow() }
        }
    }
}

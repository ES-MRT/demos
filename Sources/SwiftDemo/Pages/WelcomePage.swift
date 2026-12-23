import SwiftUI

struct WelcomePage: View {
    var body: some View {
        StatusPage(
            page: .welcome, elements: "NavigationSplitView, List, searchable",
            note: "Pick a page in the sidebar. Each one names the elements it is made of and says what macOS does not have."
        ) {}
    }
}

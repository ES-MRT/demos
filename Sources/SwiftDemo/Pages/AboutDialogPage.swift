import SwiftUI
import UniformTypeIdentifiers

struct AboutDialogPage: View {
    @Environment(\.openWindow) private var openWindow
    @State private var showsSample = false

    var body: some View {
        StatusPage(
            page: .aboutDialog, elements: "NavigationStack, Form, Link, fileExporter",
            note: "The standard About panel of macOS shows an icon, a version and one text. This one adds pages for news, credits and legal notes. The demo describes an app that does not exist."
        ) {
            RunDemoButton { showsSample = true }
            Button("About Swift Demo") { openWindow(id: "about") }
        }
        .sheet(isPresented: $showsSample) { AboutView(info: .sample, isSheet: true) }
    }
}

/// The content of the app's own About window.
struct AboutWindow: View {
    var body: some View { AboutView(info: .app) }
}

struct AboutInfo {
    struct Block: Identifiable {
        let title: String
        /// Markdown, so that a line can carry a link.
        let lines: [LocalizedStringKey]
        var id: String { title }
    }

    struct WebLink: Identifiable {
        let title: String
        let symbol: String
        let address: String
        var id: String { title }
    }

    let name: String
    let maker: String
    let version: String
    let icon: Image
    let newsVersion: String
    let newsIntro: LocalizedStringKey
    let news: [LocalizedStringKey]
    let details: LocalizedStringKey
    let detailLinks: [WebLink]
    let supportLinks: [WebLink]
    let credits: [Block]
    let legal: [Block]
    var hasDebugInfo = false
    var showsOtherApps = false

    static var appVersion: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "unknown"
    }

    static var app: AboutInfo {
        AboutInfo(
            name: "Swift Demo", maker: "Made with SwiftUI", version: appVersion,
            icon: Image(nsImage: NSApplication.shared.applicationIconImage),
            newsVersion: appVersion, newsIntro: "The first version.",
            news: ["One page for each of 21 topics", "A search field for the pages", "Light and dark looks"],
            details: "A tour of the native elements macOS gives to a Swift app.",
            detailLinks: [
                WebLink(title: "Website", symbol: "globe", address: "https://example.org"),
                WebLink(title: "Documentation", symbol: "book", address: "https://developer.apple.com/documentation/swiftui"),
                WebLink(title: "Forums", symbol: "bubble.left.and.bubble.right", address: "https://developer.apple.com/forums"),
            ],
            supportLinks: supportLinks,
            credits: [Block(title: "Code", lines: ["Made with SwiftUI"])],
            legal: [
                Block(title: "Software", lines: ["This app uses only the frameworks that come with macOS. It has no third-party code."]),
                Block(title: "Trademarks", lines: ["Swift, SwiftUI and macOS are trademarks of Apple Inc."]),
            ],
            hasDebugInfo: true)
    }

    static let sample = AboutInfo(
        name: "Typeset", maker: "Example Type Studio", version: "1.2.3",
        icon: Image(systemName: "textformat"),
        newsVersion: "1.2.0", newsIntro: "This version makes it easier to compare fonts.",
        news: [
            "Fonts can be exported", "Better support for `monospaced` fonts", "A preview in *italics*",
            "Fewer bugs and faster lists", "New translations",
        ],
        details: "Typeset does not exist. It is here to fill this window.",
        detailLinks: [
            WebLink(title: "Website", symbol: "globe", address: "https://example.org"),
            WebLink(title: "Documentation", symbol: "book", address: "https://developer.apple.com/documentation/swiftui/navigationstack"),
        ],
        supportLinks: supportLinks,
        credits: [
            Block(title: "Code", lines: ["[Example Type Studio](mailto:studio@example.org)"]),
            Block(title: "Design", lines: ["The Example Design Team"]),
            Block(title: "Thanks To", lines: ["The studio cat"]),
        ],
        legal: [
            Block(title: "Typeset", lines: [
                "© 2022 Example Type Studio",
                "Licensed under the [GNU LGPL 2.1](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html).",
            ]),
            Block(title: "Fonts", lines: ["The fonts have a license of their own. [Read it here](https://example.org)."]),
        ],
        showsOtherApps: true)

    private static let supportLinks = [
        WebLink(title: "Support Questions", symbol: "questionmark.circle", address: "https://example.org"),
        WebLink(title: "Report an Issue", symbol: "ladybug", address: "https://example.org"),
    ]
}

private struct AboutView: View {
    let info: AboutInfo
    var isSheet = false
    @State private var toasts = ToastQueue()
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Section { header }
                Section {
                    NavigationLink("What’s New") { news }
                    NavigationLink("Details") { details }
                    NavigationLink("Credits") { AboutBlocks(title: "Credits", blocks: info.credits) }
                    NavigationLink("Legal") { AboutBlocks(title: "Legal", blocks: info.legal) }
                    if info.hasDebugInfo {
                        NavigationLink("Troubleshooting") { TroubleshootingView() }
                    }
                }
                Section { AboutLinks(links: info.supportLinks) }
                if info.showsOtherApps {
                    Section("Other Apps") { otherApp }
                }
            }
            .formStyle(.grouped)
            .navigationTitle("About \(info.name)")
        }
        .frame(width: 420, height: 560)
        .toolbar {
            if isSheet {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
        }
        .toasts(toasts)
        // The links stay inside the demo, as in the main window.
        .environment(\.openURL, OpenURLAction { url in
            toasts.show("This would open \(url.absoluteString)")
            return .handled
        })
    }

    private var header: some View {
        VStack(spacing: 8) {
            info.icon
                .resizable()
                .scaledToFit()
                .foregroundStyle(.tint)
                .frame(width: 80, height: 80)
                .accessibilityHidden(true)
            Text(info.name).font(.title.bold()).accessibilityAddTraits(.isHeader)
            Text(info.maker).foregroundStyle(.secondary)
            Button(info.version) {
                copy(info.version)
                toasts.show("Version copied")
            }
            .buttonBorderShape(.capsule)
            .help("Copy Version")
            .accessibilityLabel("Version \(info.version)")
            .accessibilityHint("Copies the version")
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 8)
    }

    private var news: some View {
        Form {
            Section("Version \(info.newsVersion)") {
                Text(info.newsIntro)
                ForEach(info.news.indices, id: \.self) { index in
                    Label { Text(info.news[index]) } icon: { Image(systemName: "sparkle") }
                }
            }
        }
        .formStyle(.grouped)
        .navigationTitle("What’s New")
    }

    private var details: some View {
        Form {
            Section { Text(info.details) }
            Section { AboutLinks(links: info.detailLinks) }
        }
        .formStyle(.grouped)
        .navigationTitle("Details")
    }

    private var otherApp: some View {
        HStack(spacing: 12) {
            Image(nsImage: NSApplication.shared.applicationIconImage)
                .resizable()
                .frame(width: 32, height: 32)
                .accessibilityHidden(true)
            VStack(alignment: .leading) {
                Text("Swift Demo")
                Text(DemoPage.welcome.summary).font(.callout).foregroundStyle(.secondary)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

private struct AboutLinks: View {
    let links: [AboutInfo.WebLink]

    var body: some View {
        ForEach(links) { link in
            if let url = URL(string: link.address) {
                Link(destination: url) { Label(link.title, systemImage: link.symbol) }
            }
        }
    }
}

private struct AboutBlocks: View {
    let title: String
    let blocks: [AboutInfo.Block]

    var body: some View {
        Form {
            ForEach(blocks) { block in
                Section(block.title) {
                    ForEach(block.lines.indices, id: \.self) { Text(block.lines[$0]) }
                }
            }
        }
        .formStyle(.grouped)
        .navigationTitle(title)
    }
}

private struct TroubleshootingView: View {
    @Environment(ToastQueue.self) private var toasts
    @State private var text = DebugInfo.text
    @State private var isSaving = false

    var body: some View {
        Form {
            Section {
                Text(text)
                    .font(.callout.monospaced())
                    .textSelection(.enabled)
                    .frame(maxWidth: .infinity, alignment: .leading)
            } header: {
                Text("Debug Info")
            } footer: {
                HStack {
                    Button("Copy") {
                        copy(text)
                        toasts.show("Debug info copied")
                    }
                    Button("Save…") { isSaving = true }
                }
            }
        }
        .formStyle(.grouped)
        .navigationTitle("Troubleshooting")
        .fileExporter(
            isPresented: $isSaving, document: TextFile(text: text), contentType: .plainText,
            defaultFilename: "swift-demo-debug-info.txt"
        ) { result in
            switch result {
            case .success: toasts.show("Debug info saved")
            case .failure(let error): toasts.show(error.localizedDescription)
            }
        }
    }
}

private func copy(_ text: String) {
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(text, forType: .string)
}

private nonisolated struct TextFile: FileDocument {
    static let readableContentTypes = [UTType.plainText]
    let text: String

    init(text: String) { self.text = text }

    init(configuration: ReadConfiguration) throws {
        text = String(decoding: configuration.file.regularFileContents ?? Data(), as: UTF8.self)
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: Data(text.utf8))
    }
}

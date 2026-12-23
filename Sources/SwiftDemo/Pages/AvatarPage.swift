import AppKit
import CoreTransferable
import SwiftUI
import UniformTypeIdentifiers

struct AvatarPage: View {
    private struct Contact: Identifiable {
        let id = UUID()
        let name = AvatarPage.randomName()
    }

    @State private var name = AvatarPage.randomName()
    @State private var showsInitials = true
    @State private var image: NSImage?
    @State private var fileName: String?
    @State private var size = 128.0
    @State private var choosesFile = false
    @State private var exportsFile = false
    @State private var export: AvatarPNG?
    @State private var contacts = (0..<30).map { _ in Contact() }
    @Environment(ToastQueue.self) private var toasts
    @Environment(\.displayScale) private var displayScale
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        Form {
            Section {
                VStack(spacing: 8) {
                    avatar.padding(.bottom, 12)
                    Text(DemoPage.avatar.title).font(.largeTitle.bold()).accessibilityAddTraits(.isHeader)
                    Text(DemoPage.avatar.summary).foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 12)
            }
            Section {
                TextField("Text", text: $name)
                    .textContentType(.name)
                    .autocorrectionDisabled()
                Toggle("Show Initials", isOn: $showsInitials)
                fileRow
                NumberRow(title: "Size", value: $size, range: 24...320, step: 8, pageStep: 8)
                exportRow
            }
            Section("Contacts") {
                ForEach(contacts) { contact in
                    HStack(spacing: 12) {
                        AvatarView(name: contact.name, size: 40).accessibilityHidden(true)
                        Text(contact.name)
                    }
                    .padding(.vertical, 4)
                }
            }
            Section("Made With") {
                PageNote(
                    elements: "Circle, Color.gradient, ImageRenderer, fileImporter, fileExporter",
                    note: """
                        macOS has no avatar view. This one is a circle with a picture, initials or a person symbol. \
                        The colour is worked out from the name, so a name always gets the same one.
                        """)
            }
        }
        .formStyle(.grouped)
        .clampedScrollContent()
    }

    private var avatar: AvatarView {
        AvatarView(name: name, showsInitials: showsInitials, image: image, size: size)
    }

    private var fileRow: some View {
        LabeledContent("File") {
            Button {
                choosesFile = true
            } label: {
                Label(fileName ?? "None", systemImage: "folder").lineLimit(1).truncationMode(.middle)
            }
            .accessibilityLabel("Choose Picture")
            .accessibilityValue(fileName ?? "None")
            .fileImporter(isPresented: $choosesFile, allowedContentTypes: [.item]) { open($0) }
            .fileDialogMessage("Select an Avatar")
            Button("Remove Picture", systemImage: "trash") {
                image = nil
                fileName = nil
            }
            .labelStyle(.iconOnly)
            .buttonStyle(.borderless)
            .disabled(fileName == nil)
        }
    }

    private var exportRow: some View {
        LabeledContent("Export to File") {
            Button("Export to File", systemImage: "square.and.arrow.down") {
                export = renderPNG()
                exportsFile = export != nil
                if export == nil { toasts.show("The avatar could not be drawn") }
            }
            .labelStyle(.iconOnly)
            .buttonStyle(.borderless)
            .fileExporter(
                isPresented: $exportsFile, item: export, contentTypes: [.png], defaultFilename: "Avatar"
            ) { result in
                switch result {
                case .success(let url): toasts.show("Saved as \(url.lastPathComponent)")
                case .failure(let error): toasts.show(error.localizedDescription)
                }
            }
            .fileDialogMessage("Save the Avatar")
        }
    }

    private func open(_ result: Result<URL, any Error>) {
        switch result {
        case .success(let url):
            fileName = FileManager.default.displayName(atPath: url.path)
            image = NSImage(contentsOf: url)
            if image == nil { toasts.show("This file is not a picture") }
        case .failure(let error):
            toasts.show(error.localizedDescription)
        }
    }

    private func renderPNG() -> AvatarPNG? {
        let renderer = ImageRenderer(content: avatar.environment(\.colorScheme, colorScheme))
        renderer.scale = displayScale
        guard let image = renderer.cgImage,
            let data = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])
        else { return nil }
        return AvatarPNG(data: data)
    }

    private static func randomName() -> String {
        let first = [
            "Ada", "Bruno", "Carla", "Dario", "Elena", "Felix", "Greta", "Hugo", "Ines", "Jonas", "Kira",
            "Leo", "Mara", "Nils", "Olga", "Pablo", "Quinn", "Rosa", "Stefan", "Tara", "Uma", "Viktor",
        ]
        let last = [
            "Almeida", "Berg", "Castillo", "Dahl", "Eriksen", "Fontaine", "Garcia", "Hoffmann",
            "Ivanov", "Jensen", "Keller", "Lindgren", "Moreau", "Novak", "Okafor",
        ]
        return "\(first.randomElement() ?? "") \(last.randomElement() ?? "")"
    }
}

nonisolated struct AvatarPNG: Transferable {
    let data: Data

    static var transferRepresentation: some TransferRepresentation {
        DataRepresentation(exportedContentType: .png) { $0.data }
    }
}

struct AvatarView: View {
    let name: String
    var showsInitials = true
    var image: NSImage?
    let size: Double

    var body: some View {
        let initials = showsInitials ? Self.initials(of: name) : ""
        ZStack {
            if let image {
                Image(nsImage: image).resizable().scaledToFill()
            } else {
                Circle().fill(Self.colors[Self.colorIndex(for: name)].gradient)
                Group {
                    if initials.isEmpty { Image(systemName: "person.fill") } else { Text(initials) }
                }
                .font(.system(size: size * 0.4, weight: .semibold, design: .rounded))
                .foregroundStyle(.white)
            }
        }
        .frame(width: size, height: size)
        .clipShape(.circle)
        .accessibilityElement()
        .accessibilityLabel(name.isEmpty ? "Avatar" : "Avatar of \(name)")
        .accessibilityAddTraits(.isImage)
    }

    static func initials(of name: String) -> String {
        let words = name.split(whereSeparator: \.isWhitespace)
        return [words.first, words.dropFirst().last].compactMap { $0?.first }.map(String.init).joined().uppercased()
    }

    /// Slightly darkened, so white initials stay readable on yellow and mint.
    private static let colors = [
        Color.red, .orange, .yellow, .green, .mint, .teal, .cyan, .blue, .indigo, .purple, .pink, .brown,
    ].map { $0.mix(with: .black, by: 0.25) }

    /// Swift's own hash changes with every launch, this one does not.
    static func colorIndex(for name: String) -> Int {
        Int(name.utf8.reduce(5381 as UInt32) { $0 &* 33 ^ UInt32($1) }) % colors.count
    }
}

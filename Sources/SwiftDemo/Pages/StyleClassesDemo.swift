import AppKit
import SwiftUI

struct StyleClassesDemo: View {
    @State private var isNarrow = false
    @State private var showsProgress = false
    @State private var isDevelopment = DevelopmentStripe.isShown

    var body: some View {
        Form {
            Section {
                Text("Point at a sample to see the code that gives it its look.")
                    .foregroundStyle(.secondary)
            }
            ButtonSamples(isNarrow: isNarrow)
            FieldSamples(isNarrow: isNarrow)
            ToggleGroupSamples(isNarrow: isNarrow)
            LinkedSamples()
            LabelSamples(isNarrow: isNarrow)
            CardSamples()
            IconSamples()
            CheckSamples()
            ToolbarSamples()
            BackgroundSamples()
            misc
        }
        .formStyle(.grouped)
        .clampedScrollContent(maxWidth: 720)
        .onGeometryChange(for: Bool.self) { $0.size.width <= 550 } action: { isNarrow = $0 }
        .overlay(alignment: .top) {
            if showsProgress {
                ProgressView(value: 0.5)
                    .progressViewStyle(.linear)
                    .controlSize(.small)
                    .accessibilityLabel("Sample progress")
                    .help(".overlay(alignment: .top) { ProgressView(value: 0.5) }")
            }
        }
        .frame(minWidth: 360, minHeight: 150)
        .navigationTitle("Style Classes")
    }

    private var misc: some View {
        Section("Miscellaneous") {
            WindowRow(title: "Status Pages") {
                StyleClassesWindow.open(StatusPagesDemo(), size: NSSize(width: 640, height: 480))
            }
            WindowRow(title: "Sidebar") {
                StyleClassesWindow.open(SidebarStyleDemo(), size: NSSize(width: 720, height: 480))
            }
            Toggle(isOn: $isDevelopment) {
                Text("Development Window")
                Text("Puts a striped bar under the main window's toolbar, with NSTitlebarAccessoryViewController.")
            }
            .onChange(of: isDevelopment) { DevelopmentStripe.isShown = isDevelopment }
            Toggle(isOn: $showsProgress) {
                Text("Progress Bar Over Content")
                Text("Floats a ProgressView over the top edge of this window.")
            }
        }
    }
}

private struct WindowRow: View {
    let title: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack {
                Text(title)
                Spacer()
                Image(systemName: "chevron.forward").foregroundStyle(.tertiary).accessibilityHidden(true)
            }
        }
        .buttonStyle(HighlightStyle(cornerRadius: 6, outset: 6))
    }
}

/// A section with a title and a line about it.
private struct SampleSection<Content: View>: View {
    let title: String
    let summary: String
    @ViewBuilder let content: Content

    var body: some View {
        Section {
            content.listRowSeparator(.hidden)
        } header: {
            Text(title)
            Text(summary)
        }
    }
}

/// Stands in for the picture or video under floating controls.
private struct MediaBackdrop: ViewModifier {
    func body(content: Content) -> some View {
        content
            .padding(10)
            .background(LinearGradient(colors: [.indigo, .teal], startPoint: .leading, endPoint: .trailing), in: .rect(cornerRadius: 12))
            .environment(\.colorScheme, .dark)
    }
}

/// Side by side, or below each other in a narrow window.
private struct AdaptiveStack<Content: View>: View {
    let isNarrow: Bool
    var spacing: CGFloat = 12
    @ViewBuilder let content: Content

    var body: some View {
        let layout = isNarrow
            ? AnyLayout(VStackLayout(alignment: .leading, spacing: 12))
            : AnyLayout(HStackLayout(alignment: .top, spacing: spacing))
        layout { content }
    }
}

// MARK: Buttons

private struct ButtonSamples: View {
    let isNarrow: Bool

    var body: some View {
        SampleSection(
            title: "Buttons",
            summary: "Style, shape, size and role combine freely. Add a tint for a colour of your own."
        ) {
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: isNarrow ? 2 : 4), spacing: 6) {
                Button("Regular") {}
                Button("Flat") {}
                    .buttonStyle(.borderless)
                    .help(".buttonStyle(.borderless)")
                Button("Suggested") {}
                    .buttonStyle(.borderedProminent)
                    .help(".buttonStyle(.borderedProminent)")
                Button("Destructive", role: .destructive) {}
                    .buttonStyle(.borderedProminent)
                    .tint(.red)
                    .help("Button(role: .destructive), .tint(.red)")
            }
            .buttonSizing(.flexible)

            HStack(spacing: 24) {
                HStack(spacing: 6) {
                    Button {} label: { Label("Add", systemImage: "plus").labelStyle(.iconOnly).frame(width: 16, height: 16) }
                    Button {} label: { Text("A").frame(width: 16, height: 16) }
                }
                .buttonBorderShape(.circle)
                .help(".buttonBorderShape(.circle)")
                Button("Pill Button") {}
                    .buttonBorderShape(.capsule)
                    .help(".buttonBorderShape(.capsule)")
                HStack(spacing: 6) {
                    Button("Previous", systemImage: "chevron.backward") {}
                    Button("Next", systemImage: "chevron.forward") {}
                }
                .labelStyle(.iconOnly)
                .buttonStyle(.glass)
                .buttonBorderShape(.circle)
                .help(".buttonStyle(.glass)")
                .modifier(MediaBackdrop())
            }
            .controlSize(.large)
            .frame(maxWidth: .infinity)
        }
    }
}

// MARK: Text fields

private struct FieldSamples: View {
    let isNarrow: Bool

    var body: some View {
        SampleSection(title: "Text Fields", summary: "Colour the text and the border to show the state of a value.") {
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 12), count: isNarrow ? 1 : 2), spacing: 12) {
                SampleField(name: "Regular", color: nil, code: ".textFieldStyle(.roundedBorder)")
                SampleField(name: "Success", color: .green, code: ".foregroundStyle(.green)")
                SampleField(name: "Warning", color: .orange, code: ".foregroundStyle(.orange)")
                SampleField(name: "Error", color: .red, code: ".foregroundStyle(.red)")
            }
        }
    }
}

private struct SampleField: View {
    let name: String
    let color: Color?
    let code: String
    @State private var text: String

    init(name: String, color: Color?, code: String) {
        self.name = name
        self.color = color
        self.code = code
        _text = State(initialValue: name)
    }

    var body: some View {
        HStack(spacing: 6) {
            TextField(name, text: $text, prompt: Text(name))
                .labelsHidden()
                .textFieldStyle(.roundedBorder)
                .overlay {
                    if let color { RoundedRectangle(cornerRadius: 6).strokeBorder(color).allowsHitTesting(false) }
                }
            Image(systemName: "doc.on.doc").accessibilityHidden(true)
        }
        .foregroundStyle(color ?? .primary)
        .help(code)
    }
}

// MARK: Toggle groups

private struct ToggleGroupSamples: View {
    let isNarrow: Bool
    @State private var flat = 0
    @State private var round = 0
    @State private var floating = 0

    var body: some View {
        SampleSection(title: "Toggle Groups", summary: "A segmented picker, or toggles that look like buttons.") {
            AdaptiveStack(isNarrow: isNarrow) {
                sample("Flat") {
                    HStack(spacing: 4) {
                        Toggle("List", isOn: choice($flat, 0))
                        Toggle("Grid", isOn: choice($flat, 1))
                    }
                    .toggleStyle(.button)
                    .buttonStyle(.accessoryBar)
                    .help(".toggleStyle(.button), .buttonStyle(.accessoryBar)")
                }
                sample("Round") {
                    picker("Round", $round)
                        .buttonBorderShape(.capsule)
                        .help(".pickerStyle(.segmented), .buttonBorderShape(.capsule)")
                }
                sample("Floating") {
                    picker("Floating", $floating)
                        .glassEffect()
                        .help(".pickerStyle(.segmented), .glassEffect()")
                        .modifier(MediaBackdrop())
                }
            }
            .controlSize(.large)
        }
    }

    private func sample(_ title: String, @ViewBuilder content: () -> some View) -> some View {
        VStack(spacing: 6) {
            content().frame(maxWidth: .infinity, minHeight: 48)
            Text(title).font(.caption).foregroundStyle(.secondary)
        }
    }

    private func picker(_ title: String, _ selection: Binding<Int>) -> some View {
        Picker(title, selection: selection) {
            Text("List").tag(0)
            Text("Grid").tag(1)
        }
        .pickerStyle(.segmented)
        .buttonSizing(.flexible)
        .labelsHidden()
    }

    /// One of the group is always on, so turning the active one off does nothing.
    private func choice(_ selection: Binding<Int>, _ value: Int) -> Binding<Bool> {
        Binding { selection.wrappedValue == value } set: { if $0 { selection.wrappedValue = value } }
    }
}

// MARK: Linked controls

private struct LinkedSamples: View {
    @State private var layout = 0
    @State private var first = ""
    @State private var second = ""
    @State private var street = ""
    @State private var city = ""
    @State private var province = ""

    var body: some View {
        SampleSection(
            title: "Linked Controls",
            summary: "Controls that belong together share one shape. Fields do so with the plain style and a background."
        ) {
            HStack(spacing: 12) {
                Picker("Layout", selection: $layout) {
                    Label("Grid", systemImage: "square.grid.2x2").tag(0)
                    Label("List", systemImage: "list.bullet").tag(1)
                }
                .pickerStyle(.segmented)
                .labelStyle(.iconOnly)
                .labelsHidden()
                .fixedSize()
                .help(".pickerStyle(.segmented)")

                HStack(spacing: 0) {
                    field("Entry", $first)
                    Divider()
                    field("Entry", $second)
                    Divider()
                    Button("Button") {}.padding(.horizontal, 10)
                }
                .modifier(LinkedShape())
            }
            HStack(alignment: .top, spacing: 12) {
                VStack(spacing: 0) {
                    icon("Cut", "scissors")
                    Divider()
                    icon("Copy", "doc.on.doc")
                    Divider()
                    icon("Paste", "doc.on.clipboard")
                }
                .frame(width: 36)
                .modifier(LinkedShape())

                VStack(spacing: 0) {
                    field("Street", $street)
                    Divider()
                    field("City", $city)
                    Divider()
                    field("Province", $province)
                }
                .modifier(LinkedShape())
            }
        }
    }

    private func field(_ prompt: String, _ text: Binding<String>) -> some View {
        TextField(prompt, text: text, prompt: Text(prompt))
            .labelsHidden()
            .textFieldStyle(.plain)
            .padding(.horizontal, 8)
            .frame(height: 28)
    }

    private func icon(_ title: String, _ symbol: String) -> some View {
        Button {} label: {
            Label(title, systemImage: symbol).labelStyle(.iconOnly).frame(width: 36, height: 28).contentShape(.rect)
        }
    }
}

private struct LinkedShape: ViewModifier {
    func body(content: Content) -> some View {
        content
            .buttonStyle(.borderless)
            .fixedSize(horizontal: false, vertical: true)
            .background(.quinary, in: .rect(cornerRadius: 8))
            .overlay { RoundedRectangle(cornerRadius: 8).strokeBorder(.separator).allowsHitTesting(false) }
            .help(".background(.quinary, in: .rect(cornerRadius: 8))")
    }
}

// MARK: Labels

private struct LabelSamples: View {
    let isNarrow: Bool

    var body: some View {
        SampleSection(title: "Labels", summary: "Text styles set the size and weight. Semantic colours follow the appearance.") {
            AdaptiveStack(isNarrow: isNarrow, spacing: 18) {
                VStack(alignment: .leading, spacing: 12) {
                    Text("Title 1").font(.largeTitle.bold()).help(".font(.largeTitle.bold())")
                    Text("Title 2").font(.title.bold()).help(".font(.title.bold())")
                    Text("Title 3").font(.title2.bold()).help(".font(.title2.bold())")
                    Text("Title 4").font(.title3.bold()).help(".font(.title3.bold())")
                    Text("Monospace").monospaced().help(".monospaced()")
                    Text("Numeric 0123456789").monospacedDigit().help(".monospacedDigit()")
                    Text("Accent").foregroundStyle(.tint).help(".foregroundStyle(.tint)")
                    Text("Success").foregroundStyle(.green).help(".foregroundStyle(.green)")
                    Text("Warning").foregroundStyle(.orange).help(".foregroundStyle(.orange)")
                    Text("Error").foregroundStyle(.red).help(".foregroundStyle(.red)")
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                VStack(alignment: .leading, spacing: 12) {
                    Text("Loose line spacing makes long text, such as an article or a message, easier to read.")
                        .font(.title3.leading(.loose)).help(".font(.title3.leading(.loose))")
                    Text("Heading").font(.headline).help(".font(.headline)")
                    Text("Body is the default style. It suits text that explains a part of the window.")
                        .font(.body).help(".font(.body)")
                    Text("Caption Heading").font(.caption.bold()).help(".font(.caption.bold())")
                    Text("A caption is small. Use it under pictures and for short side notes.")
                        .font(.caption).help(".font(.caption)")
                    Text("Secondary text steps back, so the main text stands out.")
                        .foregroundStyle(.secondary).help(".foregroundStyle(.secondary)")
                }
                .frame(maxWidth: 220, alignment: .leading)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}

// MARK: Cards and lists

private struct CardSamples: View {
    var body: some View {
        SampleSection(
            title: "Cards and Boxed Lists",
            summary: "A group box holds related content. A section of a grouped form is a boxed list."
        ) {
            HStack(spacing: 12) {
                GroupBox { cardText("Card") }
                    .help("GroupBox")
                Button {} label: { GroupBox { cardText("Card (Activatable)") } }
                    .buttonStyle(HighlightStyle(cornerRadius: 12))
                    .help("GroupBox in a Button with a custom ButtonStyle")
                Button {} label: { cardText("Card (Button)") }
                    .buttonStyle(.bordered)
                    .buttonBorderShape(.roundedRectangle(radius: 12))
                    .help(".buttonStyle(.bordered), .buttonBorderShape(.roundedRectangle(radius: 12))")
            }
            .frame(height: 100)
        }
        Section {
            Text("Row").help(".formStyle(.grouped)")
            Button {} label: {
                Text("Row (Activatable)").frame(maxWidth: .infinity, alignment: .leading)
            }
            .buttonStyle(HighlightStyle(cornerRadius: 6, outset: 6))
            .help(".formStyle(.grouped), a row with a custom ButtonStyle")
        }
    }

    private func cardText(_ title: String) -> some View {
        Text(title).multilineTextAlignment(.center).frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

/// Hover and press feedback for a whole card or row.
private struct HighlightStyle: ButtonStyle {
    let cornerRadius: CGFloat
    var outset: CGFloat = 0
    @State private var isHovered = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background {
                RoundedRectangle(cornerRadius: cornerRadius)
                    .fill(.primary.opacity(configuration.isPressed ? 0.12 : isHovered ? 0.06 : 0))
                    .padding(-outset)
            }
            .contentShape(.rect)
            .onHover { isHovered = $0 }
    }
}

// MARK: App icons

private struct IconSamples: View {
    var body: some View {
        SampleSection(
            title: "App Icons",
            summary: "A soft shadow lifts an icon off the page. At 32 points and below, macOS picks the small drawing and needs no shadow."
        ) {
            HStack(alignment: .bottom, spacing: 24) {
                icon(128, shadow: 4)
                icon(64, shadow: 2)
                icon(32, shadow: 0)
            }
            .frame(maxWidth: .infinity)
        }
    }

    private func icon(_ size: CGFloat, shadow: CGFloat) -> some View {
        VStack(spacing: 6) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .frame(width: size, height: size)
                .shadow(color: .black.opacity(shadow > 0 ? 0.3 : 0), radius: shadow, y: shadow / 2)
                .accessibilityLabel("App icon")
                .help(shadow > 0 ? ".shadow(radius: \(Int(shadow)))" : ".frame(width: 32, height: 32)")
            Text(size, format: .number).font(.caption).foregroundStyle(.secondary)
        }
    }
}

// MARK: Check boxes

private struct CheckSamples: View {
    @State private var regular = [true, false]
    @State private var selection = [true, false]

    var body: some View {
        SampleSection(title: "Check Boxes", summary: "Large round check marks suit picking items, as in a photo library.") {
            HStack(spacing: 48) {
                pair("Regular", $regular)
                    .toggleStyle(.checkbox)
                    .help(".toggleStyle(.checkbox)")
                pair("Selection Mode", $selection)
                    .toggleStyle(RoundCheckStyle())
                    .help("A custom ToggleStyle")
            }
            .frame(maxWidth: .infinity)
        }
    }

    private func pair(_ title: String, _ values: Binding<[Bool]>) -> some View {
        VStack(spacing: 6) {
            HStack(spacing: 12) {
                Toggle("\(title), first", isOn: values[0])
                Toggle("\(title), second", isOn: values[1])
            }
            .labelsHidden()
            .frame(height: 28)
            Text(title).font(.caption).foregroundStyle(.secondary)
        }
    }
}

private struct RoundCheckStyle: ToggleStyle {
    func makeBody(configuration: Configuration) -> some View {
        Button { configuration.isOn.toggle() } label: {
            Image(systemName: configuration.isOn ? "checkmark.circle.fill" : "circle")
                .font(.title)
                .foregroundStyle(configuration.isOn ? AnyShapeStyle(.tint) : AnyShapeStyle(.secondary))
        }
        .buttonStyle(.plain)
        .accessibilityRepresentation { Toggle(isOn: configuration.$isOn) { configuration.label } }
    }
}

// MARK: Toolbars

private struct ToolbarSamples: View {
    @State private var position = 50.0
    @State private var volume = 50.0
    @State private var showsVolume = false

    var body: some View {
        SampleSection(
            title: "Toolbars",
            summary: "Accessory bar buttons stay flat until you point at them. Glass suits controls that float over media. The bordered style gives a button its normal look back."
        ) {
            HStack(spacing: 6) {
                Menu("Open") { items }
                    .help(".buttonStyle(.accessoryBar)")
                Button("New Tab", systemImage: "plus.square.on.square") {}
                Spacer()
                Button("Undo", systemImage: "arrow.uturn.backward") {}
                Button("Redo", systemImage: "arrow.uturn.forward") {}
                Spacer().frame(width: 12)
                Menu("More", systemImage: "ellipsis") { items }.menuIndicator(.hidden)
            }
            .menuStyle(.button)
            .buttonStyle(.accessoryBar)
            .labelStyle(.iconOnly)
            .fixedSize(horizontal: false, vertical: true)
            .padding(8)
            .overlay { RoundedRectangle(cornerRadius: 15).strokeBorder(.separator).allowsHitTesting(false) }

            HStack(spacing: 8) {
                Button("Previous", systemImage: "backward.end.fill") {}
                Button("Pause", systemImage: "pause.fill") {}
                Button("Next", systemImage: "forward.end.fill") {}
                Slider(value: $position, in: 0...100) { Text("Position") }.labelsHidden()
                Button("Volume", systemImage: VolumeLevel.symbol(for: volume)) { showsVolume.toggle() }
                    .accessibilityValue(Text(volume / 100, format: .percent.precision(.fractionLength(0))))
                    .popover(isPresented: $showsVolume) {
                        Slider(value: $volume, in: 0...100) { Text("Volume") }
                            .labelsHidden()
                            .frame(width: 160)
                            .padding()
                    }
            }
            .buttonStyle(.accessoryBar)
            .labelStyle(.iconOnly)
            .padding(8)
            .glassEffect()
            .help(".glassEffect()")
            .modifier(MediaBackdrop())
        }
    }

    @ViewBuilder private var items: some View {
        ForEach(1...3, id: \.self) { item in Button("Item \(item)") {} }
    }
}

enum VolumeLevel {
    static func symbol(for volume: Double) -> String {
        switch volume {
        case ..<1: "speaker.slash.fill"
        case ..<34: "speaker.wave.1.fill"
        case ..<67: "speaker.wave.2.fill"
        default: "speaker.wave.3.fill"
        }
    }
}

// MARK: Backgrounds

private struct BackgroundSamples: View {
    var body: some View {
        SampleSection(title: "Backgrounds", summary: "Any view can take these backgrounds, and its text follows.") {
            HStack(spacing: 0) {
                area("Window").background(.windowBackground).help(".background(.windowBackground)")
                area("Content").background(.background).help(".background(.background)")
                area("Floating")
                    .background(.regularMaterial)
                    .environment(\.colorScheme, .dark)
                    .help(".background(.regularMaterial), .environment(\\.colorScheme, .dark)")
            }
            .frame(height: 100)
            .clipShape(.rect(cornerRadius: 8))
            .overlay { RoundedRectangle(cornerRadius: 8).strokeBorder(.separator).allowsHitTesting(false) }
        }
    }

    private func area(_ title: String) -> some View {
        Text(title).frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

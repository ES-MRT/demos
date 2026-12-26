import AppKit
import SwiftUI

struct BoxedListsPage: View {
    @Environment(ToastQueue.self) private var toasts
    @State private var radio = 1
    @State private var simple = 1
    @State private var complex = 1
    @State private var text = ""
    @State private var draft = ""
    @State private var applied = ""
    @State private var suffixText = ""
    @State private var password = ""
    @State private var number = 50.0
    @State private var isOn = false
    @State private var choice = "Foo"
    @State private var license = License.unknown
    @State private var expanderEnabled = true
    @State private var expanded = false

    var body: some View {
        FormPage(
            page: .boxedLists,
            elements: "Form, Section, NSButton, LabeledContent, TextField, SecureField, Stepper, Toggle, Picker, DisclosureGroup",
            note: """
                Text fields on macOS keep their label at the side, so there is no floating title. A pop-up menu has no \
                search field, so the searchable list is a popover. The switch that locks a disclosure group is built here.
                """
        ) {
            Section {
                LabeledContent {} label: {
                    Text("Rows have a title")
                    Text("They can have a subtitle too")
                }
                LabeledContent("Rows can end with a control") {
                    Button("Action") { toasts.show("Action pressed") }
                }
            }
            Section {
                ForEach(1...2, id: \.self) { index in
                    RadioRow(title: index == 1 ? "Rows can start with a control" : "This one does as well", tag: index, selection: $radio)
                }
            }
            Section("Rows With Body") {
                VStack(alignment: .leading) {
                    Text("Simple")
                    BodyPicker(label: "Simple", selection: $simple)
                }
                VStack(alignment: .leading) {
                    LabeledContent {
                        CopyButton(text: "Complex")
                    } label: {
                        Text("Complex")
                        Text("With a subtitle and a button")
                    }
                    BodyPicker(label: "Complex", selection: $complex)
                }
            }
            entryRows
            Section("Spin Rows") { SpinRow(value: $number) }
            Section("Switch Rows") {
                Toggle(isOn: $isOn) {
                    // A macOS switch ignores clicks on its label.
                    Text("Switch Row")
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .contentShape(.rect)
                        .onTapGesture { isOn.toggle() }
                }
            }
            Section("Combo Rows") {
                Picker("Combo Row", selection: $choice) {
                    ForEach(["Foo", "Bar", "Baz"], id: \.self) { Text($0) }
                }
                LabeledContent {
                    LicensePicker(selection: $license)
                } label: {
                    Text("Enumeration Combo Row")
                    Text("The choices come from an enumeration")
                }
            }
            expanderRows
            Section("Property Rows") {
                LabeledContent("Property Row") { Text("Value").textSelection(.enabled) }
            }
            Section {
                Text("Groups can have a control in their header")
            } header: {
                HStack {
                    Text("Groups With Suffix")
                    Spacer()
                    Button("Suffix", systemImage: "plus") { toasts.show("Suffix pressed") }
                        .buttonStyle(.borderless)
                }
            }
            buttonRows
        }
    }

    // One section per field, so that each one is a card of its own.
    @ViewBuilder private var entryRows: some View {
        Section("Entry Rows") { TextField("Entry Row", text: $text, prompt: Text("Text")) }
        Section {
            HStack {
                TextField("Entry With Confirmation", text: $draft, prompt: Text("Text")).onSubmit(apply)
                if draft != applied {
                    Button("Apply", systemImage: "checkmark", action: apply)
                        .labelStyle(.iconOnly)
                        .help("Apply")
                }
            }
        }
        Section {
            HStack {
                TextField("Entry With Suffix", text: $suffixText, prompt: Text("Text"))
                CopyButton(text: suffixText)
            }
        }
        Section { PasswordRow(password: $password) }
    }

    @ViewBuilder private var expanderRows: some View {
        Section("Expander Rows") {
            DisclosureGroup("Expander Row") { nestedRows }
            DisclosureGroup {
                nestedRows
            } label: {
                LabeledContent("Expander Row With an Action") { CopyButton(text: "Expander Row With an Action") }
            }
            DisclosureGroup(isExpanded: Binding { expanded } set: { expanded = $0 && expanderEnabled }) {
                nestedRows
            } label: {
                Toggle("Toggleable Expander Row", isOn: $expanderEnabled)
            }
            .onChange(of: expanderEnabled) { withAnimation { expanded = expanderEnabled } }
        }
    }

    @ViewBuilder private var nestedRows: some View {
        ForEach(["A Nested Row", "Another Nested Row"], id: \.self) {
            Text($0)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.leading, 12)
                .padding(.top, 6)
        }
    }

    private var buttonRows: some View {
        Section("Button Rows") {
            VStack(spacing: 10) {
                Button("Add Input Source", systemImage: "plus") { toasts.show("Add Input Source pressed") }
                Button { toasts.show("Add Calendar pressed") } label: {
                    HStack {
                        Text("Add Calendar")
                        Image(systemName: "chevron.forward").accessibilityHidden(true)
                    }
                }
                Button("Delete Event", role: .destructive) { toasts.show("Delete Event pressed") }
                    .foregroundStyle(.red)
                Button("Search") { toasts.show("Search pressed") }.buttonStyle(.borderedProminent)
            }
            .buttonSizing(.flexible)
            .controlSize(.extraLarge)
        }
    }

    private func apply() {
        guard draft != applied else { return }
        applied = draft
        toasts.show("Changes applied")
    }
}

/// A grouped form moves the radio buttons of a picker to the end of the row, so this is AppKit's own button.
private struct RadioRow: NSViewRepresentable {
    let title: String
    let tag: Int
    @Binding var selection: Int

    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeNSView(context: Context) -> NSButton {
        let button = NSButton(radioButtonWithTitle: title, target: context.coordinator, action: #selector(Coordinator.select))
        // Fills the row, so a click anywhere in it counts.
        button.setContentHuggingPriority(.init(1), for: .horizontal)
        return button
    }

    func updateNSView(_ button: NSButton, context: Context) {
        context.coordinator.onSelect = { selection = tag }
        button.state = selection == tag ? .on : .off
    }

    final class Coordinator: NSObject {
        var onSelect = {}
        @objc func select() { onSelect() }
    }
}

private struct BodyPicker: View {
    let label: String
    @Binding var selection: Int

    var body: some View {
        Picker(label, selection: $selection) {
            ForEach(1...3, id: \.self) { Text("Toggle \($0)") }
        }
        .pickerStyle(.segmented)
        .labelsHidden()
    }
}

private struct CopyButton: View {
    let text: String
    @Environment(ToastQueue.self) private var toasts

    var body: some View {
        Button("Copy", systemImage: "doc.on.doc") {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(text, forType: .string)
            toasts.show("Copied")
        }
        .labelStyle(.iconOnly)
        .buttonStyle(.borderless)
        .help("Copy")
        .disabled(text.isEmpty)
    }
}

private struct PasswordRow: View {
    @Binding var password: String
    @State private var revealed = false
    @FocusState private var focused: Bool

    var body: some View {
        HStack {
            Group {
                if revealed {
                    TextField("Password Entry", text: $password, prompt: Text("Password"))
                } else {
                    // Shows the Caps Lock symbol by itself.
                    SecureField("Password Entry", text: $password, prompt: Text("Password"))
                }
            }
            .focused($focused)
            Button(revealed ? "Hide Password" : "Show Password", systemImage: revealed ? "eye.slash" : "eye") {
                let wasFocused = focused
                revealed.toggle()
                // The other field is a new view, so it has to get the focus back.
                if wasFocused { Task { focused = true } }
            }
            .labelStyle(.iconOnly)
            .buttonStyle(.borderless)
            .help(revealed ? "Hide Password" : "Show Password")
        }
    }
}

private struct SpinRow: View {
    @Binding var value: Double

    var body: some View {
        Stepper("Spin Row", value: $value, in: 0...100, format: .number.precision(.fractionLength(0)))
            .onKeyPress(keys: [.upArrow, .downArrow, .pageUp, .pageDown]) { press in
                switch press.key {
                case .upArrow: step(1)
                case .downArrow: step(-1)
                case .pageUp: step(10)
                default: step(-10)
                }
                return .handled
            }
            .onChange(of: value) { step(0) }
    }

    private func step(_ change: Double) { value = min(max(value.rounded() + change, 0), 100) }
}

enum License: String, CaseIterable {
    case unknown, custom
    case gpl2 = "gpl-2-0", gpl3 = "gpl-3-0", lgpl21 = "lgpl-2-1", lgpl3 = "lgpl-3-0"
    case bsd
    case mit = "mit-x11"
    case artistic
    case gpl2Only = "gpl-2-0-only", gpl3Only = "gpl-3-0-only"
    case lgpl21Only = "lgpl-2-1-only", lgpl3Only = "lgpl-3-0-only"
    case agpl3 = "agpl-3-0", agpl3Only = "agpl-3-0-only"
    case bsd3 = "bsd-3"
    case apache2 = "apache-2-0"
    case mpl2 = "mpl-2-0"
    case zeroBSD = "0bsd"

    static func matching(_ search: String) -> [License] {
        search.isEmpty ? allCases : allCases.filter { $0.rawValue.localizedStandardContains(search) }
    }
}

/// A pop-up list with a search field. Arrow keys move, Return picks.
private struct LicensePicker: View {
    @Binding var selection: License
    @State private var isOpen = false
    @State private var search = ""
    @State private var highlighted: License?
    @FocusState private var searchFocused: Bool

    var body: some View {
        Button {
            search = ""
            highlighted = selection
            isOpen = true
        } label: {
            HStack {
                Text(selection.rawValue)
                Image(systemName: "chevron.up.chevron.down").imageScale(.small).accessibilityHidden(true)
            }
        }
        .accessibilityLabel("Enumeration Combo Row")
        .accessibilityValue(selection.rawValue)
        .popover(isPresented: $isOpen, arrowEdge: .bottom) { list }
    }

    private var list: some View {
        let matches = License.matching(search)
        return VStack(spacing: 0) {
            TextField("Search", text: $search, prompt: Text("Search"))
                .textFieldStyle(.roundedBorder)
                .focused($searchFocused)
                .onKeyPress(.downArrow) { move(1, in: matches) }
                .onKeyPress(.upArrow) { move(-1, in: matches) }
                .onSubmit { if let highlighted { pick(highlighted) } }
                .padding(10)
            ScrollViewReader { proxy in
                List(matches, id: \.self) { license in
                    Button { pick(license) } label: {
                        Label {
                            Text(license.rawValue).frame(maxWidth: .infinity, alignment: .leading)
                        } icon: {
                            Image(systemName: "checkmark").opacity(license == selection ? 1 : 0)
                        }
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(license == selection ? .isSelected : [])
                    .listRowBackground(
                        RoundedRectangle(cornerRadius: 6)
                            .fill(license == highlighted ? AnyShapeStyle(.selection) : AnyShapeStyle(.clear)))
                }
                .onChange(of: highlighted, initial: true) { proxy.scrollTo(highlighted) }
            }
            .overlay { if matches.isEmpty { ContentUnavailableView.search(text: search) } }
        }
        .frame(width: 220, height: 300)
        .onAppear { searchFocused = true }
        .onChange(of: search) { highlighted = License.matching(search).first }
    }

    private func move(_ offset: Int, in matches: [License]) -> KeyPress.Result {
        guard !matches.isEmpty else { return .handled }
        let index = highlighted.flatMap(matches.firstIndex) ?? 0
        highlighted = matches[min(max(index + offset, 0), matches.count - 1)]
        return .handled
    }

    private func pick(_ license: License) {
        selection = license
        isOpen = false
    }
}

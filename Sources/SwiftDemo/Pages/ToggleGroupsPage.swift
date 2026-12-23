import SwiftUI

struct ToggleGroupsPage: View {
    @State private var clock = "24-hour"
    @State private var view = "Grid View"
    @State private var alignment = "Left Align"
    @State private var mode = "Picture Mode"

    var body: some View {
        FormPage(
            page: .toggleGroups, elements: "Picker, .pickerStyle(.segmented), Toggle, .buttonStyle(.accessoryBar)",
            note: """
                A segmented control always has a background. The flat group is a row of toggle buttons in the accessory \
                bar style, kept to one choice here.
                """
        ) {
            Section {
                Picker("Group with Labels", selection: $clock) {
                    ForEach(["24-hour", "AM / PM"], id: \.self) { Text($0) }
                }
                IconPicker(
                    title: "Group with Icons", selection: $view,
                    items: [("Grid View", "square.grid.2x2"), ("List View", "list.bullet"), ("Dual View", "rectangle.split.2x1")])
                LabeledContent("Flat Group") {
                    FlatPicker(
                        selection: $alignment,
                        items: [
                            ("Left Align", "text.alignleft"), ("Center Align", "text.aligncenter"),
                            ("Right Align", "text.alignright"), ("Justify", "text.justify"),
                        ])
                }
                IconPicker(
                    title: "Round Group", selection: $mode,
                    items: [("Picture Mode", "camera"), ("Recording Mode", "video")])
                    .buttonBorderShape(.capsule)
            }
            .pickerStyle(.segmented)
        }
    }
}

private struct IconPicker: View {
    let title: String
    @Binding var selection: String
    let items: [(name: String, symbol: String)]

    var body: some View {
        Picker(title, selection: $selection) {
            ForEach(items, id: \.name) { item in
                Label(item.name, systemImage: item.symbol).labelStyle(.iconOnly).help(item.name)
            }
        }
    }
}

private struct FlatPicker: View {
    @Binding var selection: String
    let items: [(name: String, symbol: String)]

    var body: some View {
        HStack(spacing: 2) {
            ForEach(items, id: \.name) { item in
                Toggle(item.name, systemImage: item.symbol, isOn: Binding { selection == item.name } set: { _ in selection = item.name })
                    .help(item.name)
            }
        }
        .toggleStyle(.button)
        .buttonStyle(.accessoryBar)
        .labelStyle(.iconOnly)
        .onMoveCommand { direction in
            guard let index = items.firstIndex(where: { $0.name == selection }) else { return }
            let next = index + (direction == .right ? 1 : direction == .left ? -1 : 0)
            if items.indices.contains(next) { selection = items[next].name }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Flat Group")
    }
}

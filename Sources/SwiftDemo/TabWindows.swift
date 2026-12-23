import AppKit
import SwiftUI

/// One tab of the Tab View demo. macOS shows every tab as a window of a tab group.
@Observable
final class TabModel {
    static let symbols = [
        "leaf", "bolt", "star", "heart", "moon", "cloud", "flame", "drop", "snowflake", "hare",
        "tortoise", "bird", "fish", "ant", "ladybug", "tree", "camera", "guitars", "bicycle", "sailboat",
    ]
    static let colors: [Color] = [.blue, .green, .yellow, .orange, .red, .purple, .brown, .gray]
    private static var nextNumber = 1

    var title: String
    var symbol: String?
    var color: Color
    var isLoading = false
    var needsAttention = false
    var hasIndicator = false
    var isMuted = false
    var isPinned = false
    private var lastSymbol: String?

    init() {
        title = "Tab \(Self.nextNumber)"
        Self.nextNumber += 1
        symbol = Self.symbols.randomElement()
        color = Self.colors.randomElement()!
    }

    /// Everything but the pin is copied.
    init(copying other: TabModel) {
        title = other.title
        symbol = other.symbol
        lastSymbol = other.lastSymbol
        color = other.color
        isLoading = other.isLoading
        needsAttention = other.needsAttention
        hasIndicator = other.hasIndicator
        isMuted = other.isMuted
    }

    var showsIcon: Bool {
        get { symbol != nil }
        set {
            guard newValue != showsIcon else { return }
            if newValue {
                symbol = lastSymbol
            } else {
                lastSymbol = symbol
                symbol = nil
            }
        }
    }

    func refreshIcon() { symbol = Self.symbols.filter { $0 != symbol }.randomElement() }
}

/// Which tab actions make sense for the tab at `index`, given which tabs are pinned.
struct TabActions: Equatable {
    var close = false
    var closeLeft = false
    var closeRight = false
    var closeOthers = false
    var moveToNewWindow = false

    init() {}

    init(pinned: [Bool], index: Int) {
        let isPinned = pinned[index]
        close = !isPinned
        closeLeft = !isPinned && index > 0 && !pinned[index - 1]
        closeRight = pinned[(index + 1)...].contains(false)
        closeOthers = closeLeft || closeRight
        moveToNewWindow = !isPinned && pinned.count > 1
    }
}

/// The window behind one tab.
final class TabWindow: NSWindow {
    let tabModel: TabModel

    init(_ tabModel: TabModel) {
        self.tabModel = tabModel
        super.init(
            contentRect: NSRect(x: 0, y: 0, width: 800, height: 600),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered, defer: false)
        isReleasedWhenClosed = false
        isRestorable = false
        tabbingIdentifier = "tab-view-demo"
        let host = NSHostingController(rootView: TabContent(tab: tabModel))
        host.sceneBridgingOptions = [.toolbars]
        contentViewController = host
        setContentSize(NSSize(width: 800, height: 600))
        minSize = NSSize(width: 400, height: 300)
        standardWindowButton(.closeButton)?.target = self
        standardWindowButton(.closeButton)?.action = #selector(closeAllTabs)
        trackModel()
    }

    private func trackModel() {
        withObservationTracking(updateTab) { [weak self] in
            Task { @MainActor in self?.trackModel() }
        }
    }

    /// Mirrors the model in the native tab. macOS forgets the look of a tab when its window joins a group.
    func updateTab() {
        let model = tabModel
        title = model.title
        tab.toolTip = "\(model.title), with a longer tooltip"
        tab.attributedTitle = attributedTitle
        tab.accessoryView =
            model.isLoading || model.hasIndicator ? NSHostingView(rootView: TabAccessory(tab: model)) : nil
    }

    private var attributedTitle: NSAttributedString {
        let result = NSMutableAttributedString()
        func append(_ symbol: String, _ label: String, color: NSColor = .labelColor) {
            let configuration = NSImage.SymbolConfiguration(paletteColors: [color])
            let attachment = NSTextAttachment()
            attachment.image = NSImage(systemSymbolName: symbol, accessibilityDescription: label)?
                .withSymbolConfiguration(configuration)
            result.append(NSAttributedString(attachment: attachment))
            result.append(NSAttributedString(string: " "))
        }
        if tabModel.needsAttention { append("circle.fill", "Needs attention", color: .controlAccentColor) }
        if tabModel.isPinned { append("pin.fill", "Pinned") }
        if let symbol = tabModel.symbol { append(symbol, "") }
        // A pinned tab shows its icon alone, when it has one.
        if !tabModel.isPinned || tabModel.symbol == nil { result.append(NSAttributedString(string: tabModel.title)) }
        return result
    }

    /// The + button of the native tab bar.
    override func newWindowForTab(_ sender: Any?) { TabWindows.shared.newTab() }

    /// Without this, Command-W would run the red button's action below.
    override func performClose(_ sender: Any?) {
        if tabModel.isPinned { NSSound.beep() } else { close() }
    }

    /// The red button closes the whole window, pinned tabs included.
    @objc private func closeAllTabs() { (tabGroup?.windows ?? [self]).forEach { $0.close() } }
}

/// Opens, arranges and closes the demo's tabs.
@Observable
final class TabWindows: NSObject, NSWindowDelegate {
    static let shared = TabWindows()

    /// The tab in front, and what can be done with it. Stays set while another app is active.
    private(set) var current: TabWindow?
    private(set) var actions = TabActions()
    private(set) var tabCount = 0
    @ObservationIgnored private var open: [TabWindow] = []
    /// Tells when tabs are dragged.
    @ObservationIgnored private var groupObservation: NSKeyValueObservation?

    private override init() {
        super.init()
        NotificationCenter.default.addObserver(
            self, selector: #selector(windowBecameKey), name: NSWindow.didBecomeKeyNotification, object: nil)
    }

    @objc private func windowBecameKey(_ notification: Notification) {
        // Panels and popovers take the keyboard without replacing the tab in front.
        guard let window = notification.object as? NSWindow, window.canBecomeMain else { return }
        current = window as? TabWindow
        refresh()
    }

    var tabs: [TabWindow] { (current?.tabGroup?.windows ?? [current].compactMap(\.self)) as? [TabWindow] ?? [] }

    func newWindow() {
        let first = make(TabModel())
        first.center()
        // A window of its own, also for people who prefer tabs everywhere.
        first.tabbingMode = .disallowed
        first.makeKeyAndOrderFront(nil)
        first.tabbingMode = .preferred
        current = first
        for _ in 1...2 { newTab() }
    }

    func newTab() { insert(TabModel(), at: tabs.count) }

    func duplicate() {
        guard let current, let index = tabs.firstIndex(of: current) else { return }
        let pinnedCount = tabs.count(where: \.tabModel.isPinned)
        insert(TabModel(copying: current.tabModel), at: max(index + 1, pinnedCount))
    }

    func setPinned(_ pinned: Bool) {
        guard let current else { return }
        current.tabModel.isPinned = pinned
        let pinnedCount = tabs.count(where: \.tabModel.isPinned)
        move(to: pinned ? pinnedCount - 1 : pinnedCount)
    }

    func select(_ index: Int) {
        let tabs = tabs
        guard tabs.indices.contains(index) else { return }
        tabs[index].makeKeyAndOrderFront(nil)
        current = tabs[index]
        refresh()
    }

    func moveToNewWindow() {
        current?.moveTabToNewWindow(nil)
        refresh()
    }

    /// The previous or next tab, going round at the ends.
    func selectNeighbour(by offset: Int) {
        let tabs = tabs
        guard let current, let index = tabs.firstIndex(of: current) else { return }
        select((index + offset + tabs.count) % tabs.count)
    }

    func selectLast() { select(tabs.count - 1) }

    /// Moves the current tab, but keeps it in the pinned or the unpinned part. `Int.min` and `.max` mean the ends.
    func moveCurrent(by offset: Int) {
        guard let current, let index = tabs.firstIndex(of: current) else { return }
        let pinnedCount = tabs.count(where: \.tabModel.isPinned)
        let part = current.tabModel.isPinned ? 0..<pinnedCount : pinnedCount..<tabs.count
        let (target, overflow) = index.addingReportingOverflow(offset)
        let end = offset < 0 ? part.lowerBound : part.upperBound - 1
        move(to: overflow || !part.contains(target) ? end : target)
    }

    func closeLeft() { close { $0 < $1 } }
    func closeRight() { close { $0 > $1 } }
    func closeOthers() { close { $0 != $1 } }

    func refresh() {
        let tabs = tabs
        tabCount = tabs.count
        tabs.forEach { $0.updateTab() }
        actions = actions(for: current?.tabModel)
        groupObservation = current?.tabGroup?.observe(\.windows) { [weak self] _, _ in
            Task { @MainActor in self?.refresh() }
        }
    }

    /// The menu of a page in a background window works on that window's tab.
    func actions(for tab: TabModel?) -> TabActions {
        guard let window = open.first(where: { $0.tabModel === tab }) else { return TabActions() }
        let tabs = window.tabGroup?.windows as? [TabWindow] ?? [window]
        guard let index = tabs.firstIndex(of: window) else { return TabActions() }
        return TabActions(pinned: tabs.map(\.tabModel.isPinned), index: index)
    }

    func makeCurrent(_ tab: TabModel?) {
        guard let window = open.first(where: { $0.tabModel === tab }), window !== current else { return }
        current = window
        refresh()
    }

    private func make(_ model: TabModel) -> TabWindow {
        let window = TabWindow(model)
        window.delegate = self
        open.append(window)
        return window
    }

    private func insert(_ model: TabModel, at index: Int) {
        guard let current else { return }
        let window = make(model)
        // A lone window has no usable group yet, so the first tab is added by the window itself.
        if let group = current.tabGroup, group.windows.count > 1 {
            group.insertWindow(window, at: index)
        } else {
            current.addTabbedWindow(window, ordered: .above)
        }
        window.makeKeyAndOrderFront(nil)
        self.current = window
        refresh()
    }

    private func move(to index: Int) {
        guard let current, let group = current.tabGroup, group.windows.count > 1 else { return refresh() }
        group.removeWindow(current)
        group.insertWindow(current, at: index)
        current.makeKeyAndOrderFront(nil)
        refresh()
    }

    private func close(_ matches: (Int, Int) -> Bool) {
        let tabs = tabs
        guard let current, let index = tabs.firstIndex(of: current) else { return }
        for (offset, tab) in tabs.enumerated() where matches(offset, index) && !tab.tabModel.isPinned { tab.close() }
        refresh()
    }

    /// Closing a single tab, unlike closing its window, spares pinned tabs.
    func windowShouldClose(_ sender: NSWindow) -> Bool { (sender as? TabWindow)?.tabModel.isPinned != true }

    func windowWillClose(_ notification: Notification) {
        let window = notification.object as? TabWindow
        open.removeAll { $0 === window }
        if current === window { current = nil }
        // The group still counts the closing window at this point.
        Task { refresh() }
    }
}

/// The spinner and the sound button inside a native tab.
private struct TabAccessory: View {
    @Bindable var tab: TabModel

    var body: some View {
        HStack(spacing: 4) {
            if tab.isLoading { ProgressView().controlSize(.mini).accessibilityLabel("Loading") }
            if tab.hasIndicator {
                Button(tab.isMuted ? "Unmute Tab" : "Mute Tab", systemImage: tab.isMuted ? "speaker.slash.fill" : "speaker.wave.2.fill") {
                    tab.isMuted.toggle()
                }
                .labelStyle(.iconOnly)
                .buttonStyle(.borderless)
                .help(tab.isMuted ? "Unmute Tab" : "Mute Tab")
            }
        }
        .fixedSize()
    }
}

/// The actions on the current tab, for the menu bar, the toolbar and the context menu.
struct TabMenuItems: View {
    var tab: TabModel?
    private let windows = TabWindows.shared

    var body: some View {
        // The menu bar's tab changes its place without a change in the tab itself; `actions` tells about it.
        let actions = tab === windows.current?.tabModel ? windows.actions : windows.actions(for: tab)
        Group {
            Button("Move to New Window") { act { $0.moveToNewWindow() } }
                .disabled(!actions.moveToNewWindow)
            Button("Duplicate") { act { $0.duplicate() } }
            Divider()
            Button(tab?.isPinned == true ? "Unpin Tab" : "Pin Tab") {
                act { $0.setPinned(tab?.isPinned != true) }
            }
            Divider()
            Toggle("Icon", isOn: binding(\.showsIcon))
            Button("Refresh Icon") { tab?.refreshIcon() }.disabled(tab?.showsIcon != true)
            Divider()
            Toggle("Loading", isOn: binding(\.isLoading))
            Toggle("Needs Attention", isOn: binding(\.needsAttention))
            Toggle("Indicator", isOn: binding(\.hasIndicator))
            Divider()
            Button("Close Other Tabs") { act { $0.closeOthers() } }.disabled(!actions.closeOthers)
            Button("Close Tabs to the Left") { act { $0.closeLeft() } }.disabled(!actions.closeLeft)
            Button("Close Tabs to the Right") { act { $0.closeRight() } }.disabled(!actions.closeRight)
            Button("Close Tab") { act { $0.current?.performClose(nil) } }.disabled(!actions.close)
        }
        .disabled(tab == nil)
    }

    private func act(_ action: (TabWindows) -> Void) {
        windows.makeCurrent(tab)
        action(windows)
    }

    private func binding(_ keyPath: ReferenceWritableKeyPath<TabModel, Bool>) -> Binding<Bool> {
        Binding { tab?[keyPath: keyPath] ?? false } set: { tab?[keyPath: keyPath] = $0 }
    }
}

struct TabCommands: Commands {
    private let windows = TabWindows.shared

    var body: some Commands {
        let isInactive = windows.current == nil
        CommandGroup(replacing: .newItem) {
            Button("New Tab", systemImage: "plus") { windows.newTab() }
                .keyboardShortcut("t").disabled(isInactive)
            Button("New Tab View Window", systemImage: "macwindow.badge.plus") { windows.newWindow() }
                .keyboardShortcut("n")
        }
        CommandMenu("Tab") {
            TabMenuItems(tab: windows.current?.tabModel)
            Divider()
            Group {
                Button("Previous Tab") { windows.selectNeighbour(by: -1) }
                    .keyboardShortcut(.tab, modifiers: [.control, .shift])
                Button("Next Tab") { windows.selectNeighbour(by: 1) }
                    .keyboardShortcut(.tab, modifiers: .control)
                Button("First Tab") { windows.select(0) }
                    .keyboardShortcut(.home, modifiers: .control)
                Button("Last Tab") { windows.selectLast() }
                    .keyboardShortcut(.end, modifiers: .control)
                Button("Move Tab Left") { windows.moveCurrent(by: -1) }
                    .keyboardShortcut(.pageUp, modifiers: [.control, .shift])
                Button("Move Tab Right") { windows.moveCurrent(by: 1) }
                    .keyboardShortcut(.pageDown, modifiers: [.control, .shift])
                Button("Move Tab to Start") { windows.moveCurrent(by: .min) }
                    .keyboardShortcut(.home, modifiers: [.control, .shift])
                Button("Move Tab to End") { windows.moveCurrent(by: .max) }
                    .keyboardShortcut(.end, modifiers: [.control, .shift])
                Menu("Switch to Tab") {
                    ForEach(1...10, id: \.self) { number in
                        Button("Tab \(number)") { windows.select(number - 1) }
                            .keyboardShortcut(KeyEquivalent(Character("\(number % 10)")))
                    }
                }
            }
            .disabled(isInactive)
        }
    }
}

/// What a tab shows: its colour and an editable title.
private struct TabContent: View {
    @Bindable var tab: TabModel
    @FocusState private var titleFocused: Bool
    @State private var isNarrow = false
    private let windows = TabWindows.shared

    var body: some View {
        TextField("Title", text: $tab.title)
            .textFieldStyle(.roundedBorder)
            .controlSize(.large)
            .frame(width: 220)
            .focused($titleFocused)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(tab.color.opacity(0.18))
            .contentShape(.rect)
            .contextMenu { TabMenuItems(tab: tab) }
            .dropDestination(for: String.self) { texts, _ in
                guard let text = texts.first else { return false }
                tab.title = text
                return true
            }
            .onGeometryChange(for: Bool.self) { $0.size.width <= 600 } action: { isNarrow = $0 }
            .onAppear { titleFocused = true }
            .toolbar {
                ToolbarItem(placement: .navigation) {
                    Button("New Window", systemImage: "macwindow.badge.plus") { windows.newWindow() }.help("New Window")
                }
                ToolbarItemGroup {
                    if !isNarrow {
                        Button("New Tab", systemImage: "plus") { windows.newTab() }.help("New Tab")
                    }
                    Button { windows.current?.toggleTabOverview(nil) } label: {
                        Label(
                            "View Open Tabs, \(windows.tabCount)",
                            systemImage: isNarrow && windows.tabCount <= 50 ? "\(windows.tabCount).square" : "square.grid.2x2")
                    }
                    .help("View Open Tabs")
                    Menu("Tab Actions", systemImage: "ellipsis") { TabMenuItems(tab: tab) }.help("Tab Actions")
                }
            }
    }
}

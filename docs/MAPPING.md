# libadwaita demo to macOS mapping

Checked against the macOS 27 SDK (Xcode 27.3) and developer.apple.com on 2026-12-22. Prefer the SwiftUI name; AppKit appears only where SwiftUI has no control or lacks the feature. Availability is the first macOS version of the linked API unless the cell says otherwise. "Built" means assembled from native views, not a system control.

## Layout and navigation

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwNavigationSplitView | `NavigationSplitView` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/navigationsplitview>) | Never collapses into a single push stack on macOS, because the size class is always regular. |
| AdwOverlaySplitView, start sidebar | `NavigationSplitView` with `columnVisibility` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/navigationsplitviewstyle/prominentdetail>) | `.prominentDetail` keeps the detail size when the sidebar shows, which is the closest match to an overlay. |
| AdwOverlaySplitView, end sidebar | `.inspector(isPresented:)` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/view/inspector(ispresented:content:)>) | Add `InspectorCommands` for the standard menu item and shortcut. |
| AdwNavigationView | `NavigationStack` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/navigationstack>) | Bind a `NavigationPath` for push, pop and replace from code. |
| AdwNavigationPage, push and pop | `NavigationLink(value:)` + `.navigationDestination(for:)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/navigationdestination(for:destination:)>) | Pop with `dismiss` or `path.removeLast()`. |
| AdwMultiLayoutView | `AnyLayout`, or `ViewThatFits` | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/anylayout>) | `AnyLayout` keeps view identity across layouts; `ArrangementView` (27.1) is aimed at the iPhone Duo fold, so do not use it here. |
| AdwBreakpoint (adaptive sidebar and layouts) | `.onGeometryChange(for:of:action:)` + state | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/ongeometrychange(for:of:action:)>) | Compare the width yourself, because the size class is always regular on macOS. |
| AdwHeaderBar | `.toolbar` with `ToolbarItem` and `ToolbarSpacer` | native, different name | 11.0; `ToolbarSpacer` 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/toolbar(content:)>) | Use `ToolbarSpacer(.fixed)` to split glass groups, and `.principal` for a centred title widget. |
| AdwToolbarView, flat and raised | `.scrollEdgeEffectStyle(.soft or .hard, for:)` | native, different name | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/scrolledgeeffectstyle(_:for:)>) | Soft is the flat look and hard is the closest to raised. |
| AdwToolbarView bottom bar | `.safeAreaBar(edge: .bottom)` | native, different name | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/safeareabar(edge:alignment:spacing:content:)>) | Extends the scroll edge effect to your own bar, unlike a plain `safeAreaInset`. |
| Undershoot | `.scrollEdgeEffectStyle(_:for:)` | native, different name | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/scrolledgeeffectstyle(_:for:)>) | Automatic under system bars, so custom bars need `safeAreaBar`. |
| AdwSidebar, `.navigation-sidebar` | `List(selection:)` + `.listStyle(.sidebar)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/liststyle/sidebar>) | Use `Section`, `.badge(_:)` and `.searchable(placement: .sidebar)` for sections, counts and filter. |
| Boxed list | `Form` + `.formStyle(.grouped)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/formstyle/grouped>) | Gives leading labels, trailing controls and grouped sections. |
| AdwClamp | `.frame(maxWidth:)` inside a full-width frame | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/view/frame(minwidth:idealwidth:maxwidth:minheight:idealheight:maxheight:alignment:)>) | Tightening threshold has no parameter; write a small `Layout` if the demo must show it. |
| AdwWrapBox | Custom `Layout` | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/layout>) | There is no flow container, so line spacing, justify and alignment are yours. |

## View switching and tabs

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwViewStack + AdwViewSwitcher | `TabView` with `Tab` | native, different name | 10.15; `Tab` 15.0 | [link](<https://developer.apple.com/documentation/swiftui/tabview>) | `.sidebarAdaptable` always shows a sidebar on macOS and `.grouped` shows a segmented tab bar. |
| AdwViewSwitcher in a header bar | `Picker` + `.pickerStyle(.tabs)` in a `.principal` toolbar item | native, different name | 27.0 | [link](<https://developer.apple.com/documentation/swiftui/pickerstyle/tabs>) | Use `.segmented` on macOS 26 and switch the content yourself. |
| AdwViewSwitcherBar | `Picker` in `.safeAreaBar(edge: .bottom)` | built from native parts | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/safeareabar(edge:alignment:spacing:content:)>) | A bottom tab bar is not a macOS pattern and `tabViewBottomAccessory` is unavailable. |
| AdwInlineViewSwitcher | `Picker` + `.pickerStyle(.tabs)` | native, different name | 27.0 | [link](<https://developer.apple.com/documentation/swiftui/pickerstyle/tabs>) | Drawn as segments for navigation and read as tabs by VoiceOver; AppKit equivalent is `NSSegmentedControl.role = .tabs`. |
| AdwTabView + AdwTabBar, native route | `NSWindow` tabbing (`NSWindowTab`, `NSWindowTabGroup`) | native, different name | 10.13 | [link](<https://developer.apple.com/documentation/appkit/nswindowtab>) | Each tab is a whole window, with reorder, detach, merge and overview supplied by the system. |
| AdwTabView + AdwTabBar, in-window route | `ForEach` in a scrolling `HStack` | built from native parts | stack 10.15; `.reorderable()` 27.0 | [link](<https://developer.apple.com/documentation/swiftui/dynamicviewcontent/reorderable()>) | Pick this route to show every AdwTabView feature; on macOS 26 reorder needs `.draggable` and `.dropDestination`. |
| Tab: pin | Own `isPinned` flag in the built tab bar | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/view/contextmenu(menuitems:)>) | `NSWindowTab` has no pin property. |
| Tab: close confirmation | `.confirmationDialog`, or `windowShouldClose(_:)` for window tabs | built from native parts | 10.0 | [link](<https://developer.apple.com/documentation/appkit/nswindowdelegate/windowshouldclose(_:)>) | In SwiftUI windows, `.dismissalConfirmationDialog` (15.0) also works. |
| Tab: reorder | `.reorderable()` + `.reorderContainer(for:move:)` | native, different name | 27.0 | [link](<https://developer.apple.com/documentation/swiftui/view/reordercontainer(for:isenabled:move:)>) | Works in stacks as well as lists. |
| Tab: move to new window | `openWindow(id:value:)`, or `moveTabToNewWindow(_:)` | native, different name | 10.12 | [link](<https://developer.apple.com/documentation/appkit/nswindow/movetabtonewwindow(_:)>) | The built bar needs `WindowGroup(for:)`; drag-out to a new window is only free with window tabs. |
| Tab: loading, needs attention, indicator | `ProgressView`, a dot and a `Button` in the built tab | built from native parts | 10.13 | [link](<https://developer.apple.com/documentation/appkit/nswindowtab/accessoryview>) | `NSWindowTab.accessoryView` can host one such view, but the API has no loading or attention state. |
| AdwTabOverview | `LazyVGrid` of snapshots, or `NSWindowTabGroup.isOverviewVisible` | built from native parts | 10.13 | [link](<https://developer.apple.com/documentation/appkit/nswindowtabgroup/isoverviewvisible>) | The native overview only covers window tabs and offers no search, pin or extra-button API. |
| AdwTabButton | `Button` with a count label | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/button>) | For window tabs call `toggleTabOverview(_:)`. |
| AdwCarousel | Horizontal `ScrollView` + `.scrollTargetBehavior(.paging)` | built from native parts | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/scrolltargetbehavior/paging>) | `TabView` `.page` is unavailable, so page with `ScrollPosition` and offer previous and next buttons. |
| AdwCarouselIndicatorDots, Lines | `HStack` of `Circle` or `Capsule` | built from native parts | shapes 10.15 | [link](<https://developer.apple.com/design/human-interface-guidelines/page-controls>) | Page controls are listed as not supported in macOS, so drive the shapes from `onScrollGeometryChange` (15.0). |

## Feedback and dialogs

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwToast, AdwToastOverlay | Overlay view with a queue and a timer | built from native parts | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/glasseffect(_:in:)>) | No macOS toast exists; use one glass capsule, `.transition` and post an accessibility announcement. |
| AdwBanner | Row in `.safeAreaBar(edge: .top)` | built from native parts | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/view/safeareabar(edge:alignment:spacing:content:)>) | No banner control exists, so animate its height with `withAnimation`. |
| AdwAlertDialog | `.alert(_:isPresented:actions:message:)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/alert(_:ispresented:actions:message:)>) | The system may reorder the buttons by role and prominence. |
| Alert response: destructive | `Button(role: .destructive)` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/buttonrole/destructive>) | AppKit equivalent is `NSButton.hasDestructiveAction`. |
| Alert response: default, suggested | `.keyboardShortcut(.defaultAction)` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/keyboardshortcut/defaultaction>) | The default button is the prominent one, so default and suggested are a single concept. |
| Alert response: disabled | `.disabled(_:)` on the action | native | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/view/disabled(_:)>) | Compiles in alert actions but the result was not checked on screen; `NSAlert.buttons[n].isEnabled` is the fallback. |
| Alert extra child | `TextField` in the actions, or `NSAlert.accessoryView` | native, different name | 10.5 | [link](<https://developer.apple.com/documentation/appkit/nsalert/accessoryview>) | SwiftUI alerts take text fields, while any other view needs `NSAlert`. |
| AdwDialog | `.sheet` + `.presentationSizing(_:)` | native, different name | 10.15; sizing 15.0 | [link](<https://developer.apple.com/documentation/swiftui/view/sheet(ispresented:ondismiss:content:)>) | A macOS sheet is always modal to its window and people expect explicit Cancel and Done buttons. |
| AdwBottomSheet | None; show an inspector or a sheet, or draw an overlay | no equivalent | n/a | [link](<https://developer.apple.com/design/human-interface-guidelines/sheets>) | macOS sheets are floating cards, not edge sheets, so a drag-up sheet must be hand made. |
| AdwStatusPage | `ContentUnavailableView` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/contentunavailableview>) | Has label, description and actions slots. |
| AdwAboutDialog | `orderFrontStandardAboutPanel(options:)` or a `Window` scene | native, different name | 10.0 | [link](<https://developer.apple.com/documentation/appkit/nsapplication/orderfrontstandardaboutpanel(options:)>) | Shows only icon, name, versions, copyright and credits; replace the menu item with `CommandGroup(replacing: .appInfo)`. |
| About: credits, legal, release notes, debug info | `Window` scene with `TabView` | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/window>) | The standard panel has no pages for these, except one rich-text `.credits` area. |
| AdwPreferencesDialog | `Settings` scene | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/settings>) | Adds the Settings menu item and Command-Comma for free. |
| AdwPreferencesPage | `Tab` in a `TabView` inside `Settings` | native, different name | 15.0 | [link](<https://developer.apple.com/documentation/swiftui/tab>) | Panes appear in the settings window toolbar. |
| AdwPreferencesGroup | `Section` in a grouped `Form` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/section>) | Use the header and footer for title and description. |
| Preferences: search | `.searchable(text:placement:prompt:)` | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/searchable(text:placement:prompt:)>) | The field is native, but the index and result list are yours. |
| Preferences: subpages | `NavigationStack` in the pane | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/navigationstack>) | A sidebar `NavigationSplitView` is the System Settings alternative. |
| Preferences: toasts | Same overlay as AdwToast | built from native parts | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/view/overlay(alignment:content:)>) | No system support. |
| AdwShortcutsDialog | `Window` scene with a grouped `Form` | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/window>) | The Mac shows shortcuts in the menu bar, so this window is optional. |
| GtkShortcut, GtkShortcutController | `.keyboardShortcut(_:modifiers:)` in `.commands` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/view/keyboardshortcut(_:modifiers:)>) | Use `.onKeyPress` (14.0) for keys inside a focused view. |
| AdwShortcutLabel | `Text` with modifier glyphs | built from native parts | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/keyboardshortcut>) | No public key-cap view exists. |

## Rows

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwActionRow | `LabeledContent` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/labeledcontent>) | Pass two `Text` views in the label for title and subtitle. |
| AdwActionRow, activatable | `NavigationLink` or `Button` as the row | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/navigationlink>) | Show the chevron with `.navigationLinkIndicatorVisibility(.visible)`. |
| Property row | `LabeledContent(_:value:)` + `.textSelection(.enabled)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/labeledcontent>) | The value is already the emphasised trailing part. |
| AdwSwitchRow | `Toggle` in a grouped `Form` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/toggle>) | Automatically drawn as a mini switch there. |
| AdwComboRow | `Picker` + `.pickerStyle(.menu)` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/pickerstyle/menu>) | AdwComboRow search has no counterpart in a pop-up menu. |
| AdwComboRow + enum | `Picker` over a `CaseIterable` enum | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/picker>) | Use `ForEach(E.allCases)` with a `.tag`. |
| AdwSpinRow | `TextField(value:format:)` + `Stepper` | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/stepper>) | A `Stepper` alone has no editable number field. |
| AdwEntryRow | `TextField` in a `Form` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/textfield>) | Apply button becomes `.onSubmit` or an explicit trailing `Button`. |
| AdwPasswordEntryRow | `SecureField` in a `Form` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/securefield>) | A reveal button must swap in a `TextField`; none is built in. |
| AdwExpanderRow | `DisclosureGroup` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/disclosuregroup>) | Put the enable switch in the label, because there is no built-in one. |
| AdwButtonRow | `Button` as a form row | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/button>) | For destructive or suggested looks use a role or `.tint`. |

## Buttons and toggles

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwSplitButton | `Menu(content:label:primaryAction:)` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/menu/init(content:label:primaryaction:)>) | AppKit equivalent is `NSComboButton` (13.0). |
| AdwButtonContent | `Label` + `.labelStyle(.titleAndIcon)` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/label>) | Needed in toolbars, where the title is hidden by default. |
| GtkMenuButton | `Menu` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/menu>) | For a custom popover use a `Button` with `.popover`. |
| Linked buttons | `ControlGroup` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/controlgroup>) | Toolbar items in one group share a glass background automatically. |
| Regular button | `.buttonStyle(.bordered)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/bordered>) | Keep this in content; keep glass for controls that float above content. |
| `.flat` | `.buttonStyle(.borderless)` or `.accessoryBar` | native, different name | 10.15; `.accessoryBar` 14.0 | [link](<https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/borderless>) | `.accessoryBar` is meant for scope bars and also restyles toggles, pickers and menus. |
| `.raised` | `.buttonStyle(.bordered)`, or `.sharedBackgroundVisibility` in toolbars | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/bordered>) | Toolbar buttons already sit on glass. |
| `.circular` | `.buttonBorderShape(.circle)` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/buttonbordershape/circle>) | Give the icon a square frame, or the button measures slightly wider than tall. |
| `.pill` | `.buttonBorderShape(.capsule)` + `.controlSize(.extraLarge)` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/buttonbordershape/capsule>) | Use `.buttonSizing(.flexible)` (26.0) for full width. |
| `.suggested-action` | `.buttonStyle(.borderedProminent)` or `.glassProminent` | native, different name | 12.0; glass 26.0 | [link](<https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/glassprominent>) | Prominent bordered in content, prominent glass over content. |
| `.destructive-action` | `Button(role: .destructive)` + `.borderedProminent` + `.tint(.red)` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/view/tint(_:)>) | Plain `.bordered` ignores the tint background on macOS. |
| `.osd` buttons and bars | `.buttonStyle(.glass)`, `.glassEffect(_:in:)` in a `GlassEffectContainer` | native, different name | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/glass>) | Group neighbouring glass in one container, and use `.clear` only over rich media. |
| GtkToggleButton | `Toggle` + `.toggleStyle(.button)` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/togglestyle/button>) | Renders as a pressed or unpressed button. |
| AdwToggleGroup, icons or labels | `Picker` + `.pickerStyle(.segmented)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/pickerstyle/segmented>) | For value choice; use `.tabs` when it switches views. |
| AdwToggleGroup, icon and label together | `NSSegmentedControl` | native, different name | 10.0 | [link](<https://developer.apple.com/documentation/appkit/nssegmentedcontrol>) | The SwiftUI segmented picker drops the image of a `Label` and shows only its title. |
| AdwToggleGroup `.round` | `NSSegmentedControl.borderShape = .capsule` | native, different name | 26.0 | [link](<https://developer.apple.com/documentation/appkit/nssegmentedcontrol/bordershape>) | The SwiftUI picker documents no shape option. |
| AdwToggleGroup `.flat` | `HStack` of button toggles with `.accessoryBar` | built from native parts | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/accessorybar>) | No flat segmented style in SwiftUI. |
| GtkSwitch | `Toggle` + `.toggleStyle(.switch)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/togglestyle/switch>) | Outside forms the macOS default is a checkbox, so set the style. |
| GtkCheckButton | `Toggle` + `.toggleStyle(.checkbox)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/togglestyle/checkbox>) | Preferred over a switch for minor options. |
| GtkCheckButton, mixed | `Toggle(sources:isOn:)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/toggle/init(sources:ison:label:)>) | Mixed appears by itself when the sources differ. |
| GtkCheckButton, radio group | `Picker` + `.pickerStyle(.radioGroup)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/pickerstyle/radiogroup>) | macOS only. |

## Values, text and pickers

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwSpinner | `ProgressView()` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/progressviewstyle/circular>) | Measured 10, 16 and 32 pt for mini, small and regular, with nothing bigger, so large sizes need `scaleEffect` or a drawing. |
| GtkProgressBar | `ProgressView(value:total:)` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/progressviewstyle/linear>) | Without a value use `.linear` for the pulse look. |
| GtkLevelBar | `Gauge` + `.linearCapacity`, or `NSLevelIndicator` | native, different name | 10.0; `Gauge` 13.0 | [link](<https://developer.apple.com/documentation/appkit/nslevelindicator>) | Discrete segments and warning or critical colours only exist in `NSLevelIndicator`. |
| GtkScale with marks | `Slider(value:in:label:ticks:)` with `SliderTick` | native, different name | 26.0 | [link](<https://developer.apple.com/documentation/swiftui/slidertick>) | With `step:` the tick marks appear automatically. |
| GtkScaleButton | `Button` with `Slider` in a `.popover` | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/view/popover(ispresented:attachmentanchor:arrowedge:content:)>) | No single control. |
| GtkSpinButton | `TextField(value:format:)` + `Stepper` | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/stepper>) | Same composition as AdwSpinRow. |
| GtkEntry | `TextField` + `.textFieldStyle(.bordered)` | native, different name | 27.0 | [link](<https://developer.apple.com/documentation/swiftui/textfieldstyle/bordered>) | On macOS 26 use `.roundedBorder`, which is marked for future deprecation in the 27 SDK. |
| GtkEntry error, warning, success | Coloured overlay border, icon and message | built from native parts | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/view/overlay(alignment:content:)>) | No validation state exists, and colour alone is not enough for accessibility. |
| Round entry | `.textInputBorderShape(.capsule)` | native, different name | 27.0 | [link](<https://developer.apple.com/documentation/swiftui/view/textinputbordershape(_:)>) | On macOS 26.1 use `NSTextField.borderShape`. |
| GtkSearchEntry, GtkSearchBar | `.searchable(text:placement:prompt:)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/searchable(text:placement:prompt:)>) | For a field inside content wrap `NSSearchField`. |
| Linked entry | `HStack(spacing: 0)` with own clip shape | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/view/clipshape(_:style:)>) | `ControlGroup` is meant for buttons, and the Mac look is simply separate controls. |
| GtkTextView | `TextEditor` | native, different name | 11.0; rich text 26.0 | [link](<https://developer.apple.com/documentation/swiftui/texteditor>) | `TextEditor(text:selection:)` with `AttributedString` adds formatting. |
| GtkColorDialogButton | `ColorPicker` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/colorpicker>) | Opens the system Colors panel. |
| GtkFontDialogButton | `NSFontPanel` through `NSFontManager` | native, different name | 10.0 | [link](<https://developer.apple.com/documentation/appkit/nsfontpanel>) | SwiftUI has no font picker, so handle `changeFont(_:)` in the responder chain. |
| GtkCalendar | `DatePicker` + `.datePickerStyle(.graphical)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/datepickerstyle/graphical>) | Marked days and week numbers have no SwiftUI option. |
| AdwAvatar | `Circle` clip with `Image` or initials | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/view/clipshape(_:style:)>) | Pick the colour from a stable hash, since `hashValue` changes per launch. |

## Animation

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwTimedAnimation | `withAnimation` + `Animation.timingCurve`, or `UnitCurve` for sampling | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/animation/timingcurve(_:_:_:_:duration:)>) | Use `CustomAnimation` when the progress value itself must be shown. |
| Easings | `.linear`, `.easeIn`, `.easeOut`, `.easeInOut`, circular `UnitCurve`s | built from native parts | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/unitcurve>) | Sine to expo and back are cubic Béziers, while elastic and bounce need your own formula. |
| Repeat, alternate | `.repeatCount(_:autoreverses:)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/animation/repeatcount(_:autoreverses:)>) | `repeatForever` covers count 0. |
| Reverse | Swap the start and end values | built from native parts | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/animation>) | No reverse flag. |
| Pause, resume, skip, reset | `TimelineView(.animation(paused:))` and own elapsed time | built from native parts | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/timelineschedule/animation(minimuminterval:paused:)>) | A running SwiftUI animation has no handle, so compute value from time and curve. |
| AdwSpringAnimation | `Spring(mass:stiffness:damping:)` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/spring/init(mass:stiffness:damping:allowoverdamping:)>) | Sample with `value(target:initialVelocity:time:)` inside the same `TimelineView`. |
| Spring: initial velocity | `.interpolatingSpring(mass:stiffness:damping:initialVelocity:)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/animation/interpolatingspring(mass:stiffness:damping:initialvelocity:)>) | Velocity is relative to the animated distance. |
| Spring: epsilon | `settlingDuration(target:initialVelocity:epsilon:)` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/spring/settlingduration(target:initialvelocity:epsilon:)>) | Gives the estimated duration as well. |
| Spring: clamp | `min` and `max` on the sampled value | built from native parts | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/spring/value(target:initialvelocity:time:)>) | No clamp option. |

## Style

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| AdwStyleManager color scheme | `NSApp.appearance`, or `.preferredColorScheme(_:)` | native, different name | 10.14 | [link](<https://developer.apple.com/documentation/appkit/nsapplication/appearance>) | `nil` follows the system; `NSApp.appearance` covers all windows and panels at once. |
| Accent colours | `Color.accentColor`, and `.tint(_:)` for overrides | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/view/tint(_:)>) | The person can override the app accent, but a tint is always respected. |
| High contrast | `@Environment(\.colorSchemeContrast)` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/environmentvalues/colorschemecontrast>) | Read only, so the demo cannot offer a switch for it. |
| Reduce Motion | `@Environment(\.accessibilityReduceMotion)` | native | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/environmentvalues/accessibilityreducemotion>) | Replace moves with fades when it is on. |
| VoiceOver labels | `.accessibilityLabel(_:)` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/accessibilitylabel(_:)>) | Built parts also need `.accessibilityValue`, traits and grouping. |
| `.title-1` to `.title-4` | `.largeTitle`, `.title`, `.title2`, `.title3` | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/font/textstyle>) | Mac sizes are 26, 22, 17 and 15 pt. |
| `.heading`, `.body`, `.caption` | `.headline`, `.body`, `.caption` | native, different name | 10.15 | [link](<https://developer.apple.com/design/human-interface-guidelines/typography>) | Mac sizes are 13 bold, 13 and 10 pt, and Dynamic Type does not exist here. |
| `.dimmed` | `.foregroundStyle(.secondary)` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/view/foregroundstyle(_:)>) | Adapts to contrast and materials. |
| `.monospace` | `.monospaced()` | native, different name | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/view/monospaced(_:)>) | Uses SF Mono. |
| `.numeric` | `.monospacedDigit()` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/view/monospaceddigit()>) | Pair with `.contentTransition(.numericText())` for counters. |
| `.card` | `GroupBox`, or a filled rounded rectangle | native, different name | 10.15 | [link](<https://developer.apple.com/documentation/swiftui/groupbox>) | Do not use Liquid Glass here, because it belongs to the control layer. |
| `.osd` content overlay | `.background(.regularMaterial)` or `.glassEffect` | native, different name | 12.0 | [link](<https://developer.apple.com/documentation/swiftui/material>) | Material for content and glass for controls. |
| `.view`, `.background` surfaces | `.background(.background)` shape styles | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/shapestyle/background>) | Follows the window and its active state. |

## System

| Adwaita element | Swift element | Kind | macOS | Doc | Note |
|---|---|---|---|---|---|
| GdkClipboard, copy and read | `NSPasteboard.general` | native, different name | 10.0 | [link](<https://developer.apple.com/documentation/appkit/nspasteboard/general>) | Call `clearContents()` before writing; `PasteButton` handles paste in SwiftUI. |
| GtkFileDialog, open | `.fileImporter` | native, different name | 11.0 | [link](<https://developer.apple.com/documentation/swiftui/view/fileimporter(ispresented:allowedcontenttypes:allowsmultipleselection:oncompletion:)>) | Call `startAccessingSecurityScopedResource()` on the URL; `NSOpenPanel` is the fallback. |
| GtkFileDialog, save | `.fileExporter` with a `Transferable` item, or `NSSavePanel` | native, different name | 14.0 | [link](<https://developer.apple.com/documentation/swiftui/view/fileexporter(ispresented:item:contenttypes:defaultfilename:oncompletion:oncancellation:)>) | Several older `fileExporter` overloads are deprecated. |
| Avatar page: export PNG | `ImageRenderer` + `NSBitmapImageRep` | built from native parts | 13.0 | [link](<https://developer.apple.com/documentation/swiftui/imagerenderer>) | Set `scale` yourself, and draw only text, shapes and images, because complex controls are left out. |

## Traps

Each item names its evidence: *compiler* (the macOS 27 SDK rejects it), *measured* (small offscreen test on this Mac, macOS 27.3) or *docs*.

**Deployment target**
- These need macOS 27: `.reorderable()`, `.reorderContainer`, `.pickerStyle(.tabs)`, `.textFieldStyle(.bordered)`, `.textInputBorderShape`. With target 26 each one needs `if #available`. (compiler)
- `ArrangementView` is 27.1, not 27.0. (SDK)

**Unavailable on macOS**
- `TabView` `.page` and `.carousel`, `tabViewBottomAccessory`, `.pickerStyle(.wheel)` and `.navigationLink`, `.listStyle(.grouped)` and `.insetGrouped`, `listSectionSpacing`, `navigationBarTitleDisplayMode`, `fullScreenCover`, `editMode`, `ToolbarOverflowMenu`, `.topBarTrailing`, and the `.zoom` and `.crossFade` navigation transitions. (compiler, SDK)

**Tabs and segmented controls**
- `.sidebarAdaptable` always shows a sidebar on macOS. (docs)
- `TabView` `.grouped` is an `NSTabView` with a segmented bar. (measured)
- A segmented or tabs `Picker` given `Label` items shows the title only, even with `.labelStyle(.titleAndIcon)`. Use `NSSegmentedControl` for icon plus label. (measured)
- `NSWindowTab` has only a title, attributed title, tooltip and accessory view: no pin, loading or attention state. (SDK header)

**Buttons and sizes**
- Bordered and glass text buttons measure 13, 20, 24, 28 and 36 pt high from `.mini` to `.extraLarge`. The docs say `.extraLarge` falls back to `.large` outside visionOS, but it does not here. (measured)
- `.circle` with a bare symbol is not square (23 by 21 pt at regular size). A 20 by 20 pt label frame gives 28 by 28. (measured)
- `ProgressView()` stops growing at `.regular`, 32 pt. A circular `ProgressView` with a value works on macOS and has the same size. (measured)
- `TextField` stays 24 pt high above `.regular`. (measured)
- `.tint` fills `.borderedProminent` but not `.bordered`. (docs)

**Forms**
- A grouped `Form` contains its own scroll view, so do not put it in a `ScrollView`. (measured)
- Its toggles become mini switches, 36 by 16 pt. Apple recommends that size for single rows. (measured, docs)

**Sheets and navigation**
- macOS sheets are floating cards, always modal to their window. `presentationDetents` compiles but is no bottom sheet. (docs, compiler)
- In a sheet, `.cancellationAction` and `.confirmationAction` toolbar items both go to the trailing edge, with confirm last and in the accent colour. They are not in a header bar. (docs)
- `horizontalSizeClass` is always `.regular`. Use the measured width for adaptive layouts. (docs)

**Settings**
- `SettingsLink` and `openSettings()` take no destination. To open a given pane, set shared selection state first. (SDK)
- `SettingsLink` only opens a `Settings` scene, so declare one. (docs)
- Apple advises against a settings button in a window toolbar. (docs)

**Liquid Glass**
- Keep glass out of the content layer: no glass cards, rows or status pages. Use `GroupBox` or materials. (docs)
- System toolbars and sidebars already have glass, so do not add `glassEffect` to them. (docs)

**Appearance, access and export**
- `colorSchemeContrast`, `accessibilityReduceMotion` and `accessibilityReduceTransparency` are read only. The demo can show them, not switch them. (SDK)
- macOS has no Dynamic Type. (docs)
- `ImageRenderer` leaves out complex controls. Export the avatar from text, shapes and images only. (docs)

**Not confirmed, check on screen**
- Where the back button of a `NavigationStack` inside a sheet appears. If it is missing, add your own with `path.removeLast()`.
- Whether a disabled button in a SwiftUI `.alert` is drawn as disabled.
- Where `.tabBarOnly` puts its tabs. In a window without a toolbar it created no `NSTabView`.

# The pages

Swift Demo and BK-Demo have the same 34 pages in the same order. Each page has a short explanation, its captures, and the
main elements it is made of in each app.

A name links to its documentation: Apple's for Swift Demo,
[BarrierKit's guide](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/README.md) for BK-Demo. A name without
a link is a smaller part, or belongs to the app itself. [MAPPING.md](../swift-demo/docs/MAPPING.md) has the element of
libadwaita behind each native page.

The captures are from 2026-12-25, on macOS 27.3 and on Malaysia. The Mac has Keyboard Navigation on, so its windows open
with a ring around the first control. The kit draws its own symbols on Linux, so they differ from Apple's. In the pages
that move, the captures show different moments.

**The Linux captures look like this because they are taken on Malaysia.** Its compositor draws the glass and the blur.
On another desktop BK-Demo looks incomplete: see [Outside Malaysia](#outside-malaysia).

## Welcome

This is the first page and the shell around all the others. A sidebar lists the sections, and a search field over it filters the pages by title. The menu bar, Settings and Keyboard Shortcuts are part of it too.

Swift Demo gets the sidebar and the search field from SwiftUI. BK-Demo gets the same pair from the kit, with the same symbols, widths and selection. In a narrow window the sidebar hides, and its button brings it back.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Welcome in Swift Demo](shots/swift/welcome.png) | ![Welcome in BK-Demo on macOS](shots/bk/welcome.png) | ![Welcome in BK-Demo on Malaysia](shots/malaysia/welcome.png) |

- Page argument: `welcome`
- Swift Demo: [`NavigationSplitView`](https://developer.apple.com/documentation/swiftui/navigationsplitview), [`List`](https://developer.apple.com/documentation/swiftui/list), [`searchable`](<https://developer.apple.com/documentation/swiftui/view/searchable(text:placement:prompt:)>)
- BK-Demo: [`SplitView`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/10-sidebar.md#splitview), [`Sidebar`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/10-sidebar.md#sidebar), [`SearchField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-fields)

## Navigation

### Navigation View

Pages that go forward and back on a stack. Page 1 leads to pages 2 and 3, and page 2 leads to page 4. A menu in the title bar lists the earlier pages, to go back several steps at once.

In Swift Demo the stack, its slide and its Back button come from macOS. In BK-Demo the kit brings the stack and the slide, and the app adds the Back button. In both, Escape goes back and closes the window on the first page.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Navigation View in Swift Demo](shots/swift/navigationView.png) | ![Navigation View in BK-Demo on macOS](shots/bk/navigationView.png) | ![Navigation View in BK-Demo on Malaysia](shots/malaysia/navigationView.png) |

| The demo window, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![Navigation View, demo window in Swift Demo](shots/swift/window-navigationView.png) | ![Navigation View, demo window in BK-Demo on macOS](shots/bk/window-navigationView.png) | ![Navigation View, demo window in BK-Demo on Malaysia](shots/malaysia/window-navigationView.png) |

- Page argument: `navigationView`
- Swift Demo: [`NavigationStack`](https://developer.apple.com/documentation/swiftui/navigationstack), [`navigationDestination`](<https://developer.apple.com/documentation/swiftui/view/navigationdestination(for:destination:)>), [`Menu`](https://developer.apple.com/documentation/swiftui/menu)
- BK-Demo: [`NavigationStack`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#navigationstack), [`NavigationPath`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#navigationstack), [`MenuButton`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#menu-buttons)

### Split Views

Two windows with a sidebar next to the content. The first turns into a stack of pages when it gets narrow. In the second, the sidebar can stand on either side and floats over the content when there is no room.

Neither macOS nor the kit does this alone: a split view does not become a stack, and a sidebar cannot change sides. Both apps change to a navigation stack or a floating panel at 400 points, and use an inspector for the sidebar on the right.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Split Views in Swift Demo](shots/swift/splitViews.png) | ![Split Views in BK-Demo on macOS](shots/bk/splitViews.png) | ![Split Views in BK-Demo on Malaysia](shots/malaysia/splitViews.png) |

| The demo window, the split view, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![Split Views, demo window in Swift Demo](shots/swift/window-navigationSplit.png) | ![Split Views, demo window in BK-Demo on macOS](shots/bk/window-navigationSplit.png) | ![Split Views, demo window in BK-Demo on Malaysia](shots/malaysia/window-navigationSplit.png) |

| The demo window, the overlay, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![Split Views, demo window in Swift Demo](shots/swift/window-overlaySplit.png) | ![Split Views, demo window in BK-Demo on macOS](shots/bk/window-overlaySplit.png) | ![Split Views, demo window in BK-Demo on Malaysia](shots/malaysia/window-overlaySplit.png) |

- Page argument: `splitViews`
- Swift Demo: [`NavigationSplitView`](https://developer.apple.com/documentation/swiftui/navigationsplitview), [`inspector`](<https://developer.apple.com/documentation/swiftui/view/inspector(ispresented:content:)>), [`NavigationStack`](https://developer.apple.com/documentation/swiftui/navigationstack)
- BK-Demo: [`SplitView`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/10-sidebar.md#splitview), [`inspector`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/10-sidebar.md#inspector), [`NavigationStack`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#navigationstack)

### View Switcher

Four views of one window, a click apart. The switcher sits in the title bar and shows an icon, a label and a badge. In a narrow window it moves to a bar at the bottom. Command-1 to Command-4 also pick a view.

SwiftUI's segmented picker shows no icon next to a label, so Swift Demo uses AppKit's control. The kit's control has the same limit, so BK-Demo draws icon, label and badge itself. The bar at the bottom is made of buttons in both apps.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![View Switcher in Swift Demo](shots/swift/viewSwitcher.png) | ![View Switcher in BK-Demo on macOS](shots/bk/viewSwitcher.png) | ![View Switcher in BK-Demo on Malaysia](shots/malaysia/viewSwitcher.png) |

| The demo window, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![View Switcher, demo window in Swift Demo](shots/swift/window-viewSwitcher.png) | ![View Switcher, demo window in BK-Demo on macOS](shots/bk/window-viewSwitcher.png) | ![View Switcher, demo window in BK-Demo on Malaysia](shots/malaysia/window-viewSwitcher.png) |

- Page argument: `viewSwitcher`
- Swift Demo: [`NSSegmentedControl`](https://developer.apple.com/documentation/appkit/nssegmentedcontrol), [`ToolbarItem`](https://developer.apple.com/documentation/swiftui/toolbaritem), [`safeAreaBar`](<https://developer.apple.com/documentation/swiftui/view/safeareabar(edge:alignment:spacing:content:)>)
- BK-Demo: [`SegmentedControl`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#choices), [`ToolbarItem`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/09-titlebars.md#toolbar-items), `Shortcut`

### Tab View

Documents in the tabs of a window. Tabs can be added, pinned, moved, closed and sent to a new window. The actions are in the Tab menu, in the toolbar and in the context menu of the page.

On macOS every tab is a window of its own, so AppKit gives the dragging and the overview to both apps. Pinning is built in the apps, because the system has none. On Linux the kit draws the tab bar, and moving tabs and the overview are disabled.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Tab View in Swift Demo](shots/swift/tabView.png) | ![Tab View in BK-Demo on macOS](shots/bk/tabView.png) | ![Tab View in BK-Demo on Malaysia](shots/malaysia/tabView.png) |

- Page argument: `tabView`
- Swift Demo: [`NSWindowTab`](https://developer.apple.com/documentation/appkit/nswindowtab), [`NSWindowTabGroup`](https://developer.apple.com/documentation/appkit/nswindowtabgroup)
- BK-Demo: [`WindowOptions::tabbing_identifier`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/08-windows.md#tabs), `NSWindowTab`, `NSWindowTabGroup`

### Bottom Sheet

A panel that slides up over the content. Click the bar at the bottom or drag it up. Escape, a click outside, the Close button or a drag down closes it.

A sheet on macOS drops from the top of a window and cannot be dragged. So Swift Demo builds this one from a bar, a panel and a drag gesture. In BK-Demo it was built the same way first, and is now an element of the kit.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Bottom Sheet in Swift Demo](shots/swift/bottomSheet.png) | ![Bottom Sheet in BK-Demo on macOS](shots/bk/bottomSheet.png) | ![Bottom Sheet in BK-Demo on Malaysia](shots/malaysia/bottomSheet.png) |

- Page argument: `bottomSheet`
- Swift Demo: [`DragGesture`](https://developer.apple.com/documentation/swiftui/draggesture), `GestureState`, [`UnevenRoundedRectangle`](https://developer.apple.com/documentation/swiftui/unevenroundedrectangle)
- BK-Demo: [`BottomSheet`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#bottomsheet), `PresentationDetent`

### Carousel

Three pages side by side, turned with a swipe, a mouse drag, a wheel or the arrow keys. Indicators show the current page, as dots or as lines, and light up as the pages go past.

macOS has no paged view and no page dots. Swift Demo uses a scroll view that stops at each page and draws the indicators. The kit has the whole element, `PageView`, which came out of this page.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Carousel in Swift Demo](shots/swift/carousel.png) | ![Carousel in BK-Demo on macOS](shots/bk/carousel.png) | ![Carousel in BK-Demo on Malaysia](shots/malaysia/carousel.png) |

- Page argument: `carousel`
- Swift Demo: [`ScrollView`](https://developer.apple.com/documentation/swiftui/scrollview), [`scrollTargetBehavior`](https://developer.apple.com/documentation/swiftui/scrolltargetbehavior/paging), `scrollPosition`
- BK-Demo: [`PageView`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#pageview), `PageViewStyle::lines`

## Controls

### Boxed Lists

Rows in rounded groups, the way settings and details are shown. There are rows for text, passwords, numbers, switches, choices, properties, buttons, and rows that open to show more.

SwiftUI's grouped form gives most of it, and the kit's `Form` follows it. Two parts are built in both apps: the choice list with a search field, which opens in a popover, and the switch that locks a group.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Boxed Lists in Swift Demo](shots/swift/boxedLists.png) | ![Boxed Lists in BK-Demo on macOS](shots/bk/boxedLists.png) | ![Boxed Lists in BK-Demo on Malaysia](shots/malaysia/boxedLists.png) |

- Page argument: `boxedLists`
- Swift Demo: [`Form`](https://developer.apple.com/documentation/swiftui/form), [`Section`](https://developer.apple.com/documentation/swiftui/section), [`LabeledContent`](https://developer.apple.com/documentation/swiftui/labeledcontent), [`TextField`](https://developer.apple.com/documentation/swiftui/textfield), [`SecureField`](https://developer.apple.com/documentation/swiftui/securefield), [`Stepper`](https://developer.apple.com/documentation/swiftui/stepper), [`Toggle`](https://developer.apple.com/documentation/swiftui/toggle), [`Picker`](https://developer.apple.com/documentation/swiftui/picker), [`DisclosureGroup`](https://developer.apple.com/documentation/swiftui/disclosuregroup)
- BK-Demo: [`Form`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#form), [`Section`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#section), [`Row`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#row), [`TextField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-fields), [`SecureField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#passwords), [`NumberField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-fields), [`Switch`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#switch-and-checkbox), [`PopUpButton`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#choices), [`DisclosureGroup`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#disclosuregroup)

### Toggle Groups

One choice out of a few, side by side. The groups have labels, icons, a flat look and a round look.

A segmented control always has a background, on macOS and in the kit. So the flat group is a row of toggle buttons in both apps, and the app makes sure that only one stays on.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Toggle Groups in Swift Demo](shots/swift/toggleGroups.png) | ![Toggle Groups in BK-Demo on macOS](shots/bk/toggleGroups.png) | ![Toggle Groups in BK-Demo on Malaysia](shots/malaysia/toggleGroups.png) |

- Page argument: `toggleGroups`
- Swift Demo: [`Picker`](https://developer.apple.com/documentation/swiftui/picker), [`.segmented`](https://developer.apple.com/documentation/swiftui/pickerstyle/segmented), [`Toggle`](https://developer.apple.com/documentation/swiftui/toggle), [`.accessoryBar`](https://developer.apple.com/documentation/swiftui/primitivebuttonstyle/accessorybar)
- BK-Demo: [`SegmentedControl`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#choices), [`Button`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#buttons), `ButtonStyle::borderless`

### Buttons

Buttons in two parts. A click on the button runs its action, and a click on the arrow opens a menu. They come regular and flat, with an icon, a label or both.

In Swift Demo this is a `Menu` with a primary action. In BK-Demo it is the kit's `ComboButton`, with paddings and separator measured on SwiftUI's button.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Buttons in Swift Demo](shots/swift/buttons.png) | ![Buttons in BK-Demo on macOS](shots/bk/buttons.png) | ![Buttons in BK-Demo on Malaysia](shots/malaysia/buttons.png) |

- Page argument: `buttons`
- Swift Demo: [`Menu(primaryAction:)`](<https://developer.apple.com/documentation/swiftui/menu/init(content:label:primaryaction:)>)
- BK-Demo: [`ComboButton`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#menu-buttons), `ComboButtonStyle::borderless`

## Display

### Banner

A message that stays at the top of the page while it matters. The controls below change its text, its button and how much it stands out, or hide it.

macOS has no banner. Swift Demo places a bar with a label and a button in the safe area at the top. The kit has a `Banner` element that does the same.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Banner in Swift Demo](shots/swift/banner.png) | ![Banner in BK-Demo on macOS](shots/bk/banner.png) | ![Banner in BK-Demo on Malaysia](shots/malaysia/banner.png) |

- Page argument: `banner`
- Swift Demo: [`safeAreaBar`](<https://developer.apple.com/documentation/swiftui/view/safeareabar(edge:alignment:spacing:content:)>), `Label`, `Button`
- BK-Demo: [`Banner`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#banner), `safe_area_bar`

### Toasts

Short messages that leave by themselves. One shows at a time and the rest wait in a queue. Deleting several items updates the same message, and Undo brings them back.

macOS has no toasts. Swift Demo draws a glass capsule over the window, with its own queue and timer. The kit now has both. In both apps the pointer over a message keeps it open.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Toasts in Swift Demo](shots/swift/toasts.png) | ![Toasts in BK-Demo on macOS](shots/bk/toasts.png) | ![Toasts in BK-Demo on Malaysia](shots/malaysia/toasts.png) |

- Page argument: `toasts`
- Swift Demo: [`glassEffect`](<https://developer.apple.com/documentation/swiftui/view/glasseffect(_:in:)>), `overlay`, `transition`
- BK-Demo: [`Toasts`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#toasts), `Toast`, `ToastQueue`

### Spinner

Work of unknown length is under way. The page shows one large spinner and nothing else to press.

The system's spinners stop at 32 points, so Swift Demo scales one up. The kit's have the same limit, so BK-Demo draws this one on a canvas. Both keep turning when Reduce Motion is on, as the system's does.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Spinner in Swift Demo](shots/swift/spinner.png) | ![Spinner in BK-Demo on macOS](shots/bk/spinner.png) | ![Spinner in BK-Demo on Malaysia](shots/malaysia/spinner.png) |

- Page argument: `spinner`
- Swift Demo: [`ProgressView`](https://developer.apple.com/documentation/swiftui/progressview)
- BK-Demo: [`Canvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [`use_timeline`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/08-windows.md#timers)

### Avatar

A picture for a person, or their initials when there is none. Type a name, choose a picture, change the size and save the result as a file. A list of made-up contacts shows it small.

macOS has no avatar view, so Swift Demo makes a circle with a gradient. BK-Demo draws the circle on a canvas, to save it as a picture, and takes the color from the kit. A name always gives the same color.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Avatar in Swift Demo](shots/swift/avatar.png) | ![Avatar in BK-Demo on macOS](shots/bk/avatar.png) | ![Avatar in BK-Demo on Malaysia](shots/malaysia/avatar.png) |

- Page argument: `avatar`
- Swift Demo: [`Circle`](https://developer.apple.com/documentation/swiftui/circle), [`ImageRenderer`](https://developer.apple.com/documentation/swiftui/imagerenderer), `fileImporter`, [`fileExporter`](<https://developer.apple.com/documentation/swiftui/view/fileexporter(ispresented:item:contenttypes:defaultfilename:oncompletion:oncancellation:)>)
- BK-Demo: [`AvatarStyle`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#adornments), [`Canvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [`FileDialog`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/08-windows.md#documents-and-file-dialogs)

## Dialogs

### Alert Dialog

A question that has to be answered now: save the changes, discard them or cancel. The answer appears in a toast.

The system and the kit place the buttons themselves, side by side or stacked. In both apps Return saves, Escape cancels and Command-D discards.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Alert Dialog in Swift Demo](shots/swift/alertDialog.png) | ![Alert Dialog in BK-Demo on macOS](shots/bk/alertDialog.png) | ![Alert Dialog in BK-Demo on Malaysia](shots/malaysia/alertDialog.png) |

- Page argument: `alertDialog`
- Swift Demo: [`alert`](<https://developer.apple.com/documentation/swiftui/view/alert(_:ispresented:actions:message:)>), [`ButtonRole`](https://developer.apple.com/documentation/swiftui/buttonrole), `keyboardShortcut`
- BK-Demo: [`Alert`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#alert), `Alert::accessory_view`, [`ButtonRole`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#buttons)

### About Dialog

A window that says who made the app and what is in it. It has pages for news, credits and legal notes, and a page with facts for a bug report that can be copied or saved.

The standard About panel shows an icon, a version and one text, on macOS and in the kit. Both apps build the rest from a navigation stack and forms. The app that the demo describes does not exist.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![About Dialog in Swift Demo](shots/swift/aboutDialog.png) | ![About Dialog in BK-Demo on macOS](shots/bk/aboutDialog.png) | ![About Dialog in BK-Demo on Malaysia](shots/malaysia/aboutDialog.png) |

- Page argument: `aboutDialog`
- Swift Demo: [`NavigationStack`](https://developer.apple.com/documentation/swiftui/navigationstack), [`Form`](https://developer.apple.com/documentation/swiftui/form), [`Link`](https://developer.apple.com/documentation/swiftui/link), [`fileExporter`](<https://developer.apple.com/documentation/swiftui/view/fileexporter(ispresented:item:contenttypes:defaultfilename:oncompletion:oncancellation:)>)
- BK-Demo: [`NavigationStack`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#navigationstack), [`Form`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#form), [`Link`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#adornments), [`FileDialog`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/08-windows.md#documents-and-file-dialogs)

## Layout

### Clamp

Content that grows with the window up to a limit. After a threshold it grows more slowly, so it never stops with a jolt. The two numbers can be changed on the page.

A maximum width in SwiftUI or in the kit stops at once. Swift Demo writes a small custom layout for the slow part, and BK-Demo works out the same width.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Clamp in Swift Demo](shots/swift/clamp.png) | ![Clamp in BK-Demo on macOS](shots/bk/clamp.png) | ![Clamp in BK-Demo on Malaysia](shots/malaysia/clamp.png) |

- Page argument: `clamp`
- Swift Demo: [`Layout`](https://developer.apple.com/documentation/swiftui/layout), [`Form`](https://developer.apple.com/documentation/swiftui/form), [`Stepper`](https://developer.apple.com/documentation/swiftui/stepper)
- BK-Demo: `Size`, [`Form`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#form), [`TextField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-fields)

### Wrap Box

Tags that continue on the next line when a row is full. Remove one or add another, and the rest move to their new places.

macOS has no view that wraps its items, so Swift Demo has a small custom layout. In the kit it is `FlowLayout`, and `AnimatedLayout` moves the items.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Wrap Box in Swift Demo](shots/swift/wrapBox.png) | ![Wrap Box in BK-Demo on macOS](shots/bk/wrapBox.png) | ![Wrap Box in BK-Demo on Malaysia](shots/malaysia/wrapBox.png) |

- Page argument: `wrapBox`
- Swift Demo: [`Layout`](https://developer.apple.com/documentation/swiftui/layout), `Text`, `Button`
- BK-Demo: [`FlowLayout`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#flowlayout-and-animatedlayout), [`AnimatedLayout`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#flowlayout-and-animatedlayout)

### Multi-Layout View

The same two views in two arrangements, one for a wide window and one for a narrow window. Type in the sidebar and make the window narrow: the text stays.

SwiftUI keeps the state of a view that stays in the same place in the code, and the kit does so for a component in the same place in the tree. One layout with two sets of values is enough in both apps.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Multi-Layout View in Swift Demo](shots/swift/multiLayout.png) | ![Multi-Layout View in BK-Demo on macOS](shots/bk/multiLayout.png) | ![Multi-Layout View in BK-Demo on Malaysia](shots/malaysia/multiLayout.png) |

| The demo window, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![Multi-Layout View, demo window in Swift Demo](shots/swift/window-multiLayout.png) | ![Multi-Layout View, demo window in BK-Demo on macOS](shots/bk/window-multiLayout.png) | ![Multi-Layout View, demo window in BK-Demo on Malaysia](shots/malaysia/window-multiLayout.png) |

- Page argument: `multiLayout`
- Swift Demo: [`ZStack`](https://developer.apple.com/documentation/swiftui/zstack), `frame`, `padding`, [`onGeometryChange`](<https://developer.apple.com/documentation/swiftui/view/ongeometrychange(for:of:action:)>)
- BK-Demo: `Position`, `Gaps`, `on_sized`, [`use_animated`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#implicit-animation)

## Miscellaneous

### Style Classes

A window with the styles that controls and text can take: buttons, fields, toggles, labels, cards, check boxes, toolbars and backgrounds. Point at a sample to read the code behind it.

Neither side has class names for styles. SwiftUI uses modifiers, and the kit uses modifiers and a style closure. What is no system style, such as joined fields or round check marks, is built from parts in both apps.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Style Classes in Swift Demo](shots/swift/styleClasses.png) | ![Style Classes in BK-Demo on macOS](shots/bk/styleClasses.png) | ![Style Classes in BK-Demo on Malaysia](shots/malaysia/styleClasses.png) |

| The demo window, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![Style Classes, demo window in Swift Demo](shots/swift/window-styleClasses.png) | ![Style Classes, demo window in BK-Demo on macOS](shots/bk/window-styleClasses.png) | ![Style Classes, demo window in BK-Demo on Malaysia](shots/malaysia/window-styleClasses.png) |

- Page argument: `styleClasses`
- Swift Demo: [`ButtonStyle`](https://developer.apple.com/documentation/swiftui/buttonstyle), [`Font`](https://developer.apple.com/documentation/swiftui/font), [`Material`](https://developer.apple.com/documentation/swiftui/material), `ToggleStyle`, [`Glass`](https://developer.apple.com/documentation/swiftui/glass), [`Form`](https://developer.apple.com/documentation/swiftui/form)
- BK-Demo: [`ButtonStyle`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#buttons), [`Font`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/04-appearance-and-tokens.md#fonts), `StateValue`, [`Glass`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#glass-on-any-view), `Shape`, [`Form`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/11-views.md#form)

### Animations

A dot that moves along a curve or a spring. Choose the easing, the duration and the repeats, or the mass, the stiffness and the damping. The motion can be played, paused, skipped and reset.

A running animation cannot be paused, in SwiftUI or in the kit. So both apps ask the curve or the spring for its value on every frame. Curves that the system lacks, such as elastic and bounce, are short formulas.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Animations in Swift Demo](shots/swift/animations.png) | ![Animations in BK-Demo on macOS](shots/bk/animations.png) | ![Animations in BK-Demo on Malaysia](shots/malaysia/animations.png) |

- Page argument: `animations`
- Swift Demo: [`UnitCurve`](https://developer.apple.com/documentation/swiftui/unitcurve), [`Spring`](https://developer.apple.com/documentation/swiftui/spring), [`TimelineView`](https://developer.apple.com/documentation/swiftui/timelineview)
- BK-Demo: [`use_animation_timeline`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/08-windows.md#timers), `AnimationPlayer`, `Easing`

## Color and Light

The sections Color and Light, Matter and Type are ideas, not a tour of controls. Each page draws one unusual design in
real time, and How It Works, on the page, explains it.

Swift Demo draws them with Metal, Core Text or SwiftUI. BK-Demo draws with [Skia](https://skia.org/docs/) and writes its
shaders in [SkSL](https://skia.org/docs/user/sksl/). The document linked as Technique has the method, its sources and its
limits; its part on the native version is about Swift Demo.

### Living Gradient

A sheet of colors that leans towards the pointer. The colors hang on a mesh of 5 by 4 points, so they stretch like cloth. Show Mesh reveals the points at work.

Each point drifts on two slow waves, and a spring takes it to its place. Colors are mixed in Oklab, so a change of palette never passes through grey. Swift Demo uses SwiftUI's `MeshGradient`; BK-Demo fills the mesh with a shader.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Living Gradient in Swift Demo](shots/swift/livingGradient.jpg) | ![Living Gradient in BK-Demo on macOS](shots/bk/livingGradient.jpg) | ![Living Gradient in BK-Demo on Malaysia](shots/malaysia/livingGradient.jpg) |

- Page argument: `livingGradient`
- Swift Demo: [`MeshGradient`](https://developer.apple.com/documentation/swiftui/meshgradient), [`TimelineView`](https://developer.apple.com/documentation/swiftui/timelineview), [`Canvas`](https://developer.apple.com/documentation/swiftui/canvas)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`Slider`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#sliders), [`Switch`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#switch-and-checkbox)
- Technique: [livingGradient.md](../swift-demo/docs/ideas/livingGradient.md); studies [SwiftUI-MulticolorGradient](https://github.com/ArthurGuibert/SwiftUI-MulticolorGradient)

### Light Table

A table to paint on with light. Lamps have a color, walls are dark, and every wall casts a soft shadow. Light also goes around corners, because walls throw some of it back.

The technique is radiance cascades: near light is stored densely in space, and far light densely in direction. It uses no random rays, so there is no noise to clean up, and more lamps do not cost more.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Light Table in Swift Demo](shots/swift/lightTable.jpg) | ![Light Table in BK-Demo on macOS](shots/bk/lightTable.jpg) | ![Light Table in BK-Demo on Malaysia](shots/malaysia/lightTable.jpg) |

- Page argument: `lightTable`
- Swift Demo: [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview), [Metal compute](https://developer.apple.com/documentation/metal/compute-passes), [`DragGesture`](https://developer.apple.com/documentation/swiftui/draggesture)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`DragGesture`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#gestures), `SwatchPicker`
- Technique: [lightTable.md](../swift-demo/docs/ideas/lightTable.md); studies [Radiance Cascades](https://github.com/Yaazarai/GMShaders-Radiance-Cascades)

### Foil Card

A trading card that tilts with the pointer. Its foil, its glare and its shadow change with the angle. There are five finishes, and the card turns over.

The card is printed in layers. For every pixel a shader follows a line from the eye to the tilted card, and deeper layers are read further along it. The rainbow comes from the rule that real foil follows: tiny grooves that split light.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Foil Card in Swift Demo](shots/swift/foilCard.jpg) | ![Foil Card in BK-Demo on macOS](shots/bk/foilCard.jpg) | ![Foil Card in BK-Demo on Malaysia](shots/malaysia/foilCard.jpg) |

- Page argument: `foilCard`
- Swift Demo: [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview), [`ImageRenderer`](https://developer.apple.com/documentation/swiftui/imagerenderer), [`Spring`](https://developer.apple.com/documentation/swiftui/spring), [`onContinuousHover`](<https://developer.apple.com/documentation/swiftui/view/oncontinuoushover(coordinatespace:perform:)>)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`Spring`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#spring), [`SegmentedControl`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#choices)
- Technique: [foilCard.md](../swift-demo/docs/ideas/foilCard.md); studies [ShaderKit](https://github.com/jamesrochabrun/ShaderKit)

### Dithered Globe

A world in one bit: each dot is black or white, and there are no greys. Drag to turn it. The pattern can be pinned to the globe or to the screen, to see the difference.

A shader works out the light on land and rings, and compares each point with a threshold from a small tile. Pinned to the screen, every dot boils as the globe turns. Pinned to the globe, each dot belongs to a place on the ground.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Dithered Globe in Swift Demo](shots/swift/ditheredGlobe.jpg) | ![Dithered Globe in BK-Demo on macOS](shots/bk/ditheredGlobe.jpg) | ![Dithered Globe in BK-Demo on Malaysia](shots/malaysia/ditheredGlobe.jpg) |

- Page argument: `ditheredGlobe`
- Swift Demo: [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview), [`DragGesture`](https://developer.apple.com/documentation/swiftui/draggesture)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`DragGesture`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#gestures), `SwatchPicker`
- Technique: [ditheredGlobe.md](../swift-demo/docs/ideas/ditheredGlobe.md); studies [the dithering of Return of the Obra Dinn](https://www.alanzucconi.com/?p=10365)

## Matter

### Fluid Ink

Ink in water. Drag to stir it and drop more in. No motion is recorded: the app solves how the water flows on every frame, so no two pictures are the same.

One coarse grid stores the flow and a fine one stores the ink. Each frame removes the pressure, moves the ink along the flow and gives small whirls back their spin. On light paper colors darken each other; in dark mode they add up as light.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Fluid Ink in Swift Demo](shots/swift/fluidInk.jpg) | ![Fluid Ink in BK-Demo on macOS](shots/bk/fluidInk.jpg) | ![Fluid Ink in BK-Demo on Malaysia](shots/malaysia/fluidInk.jpg) |

- Page argument: `fluidInk`
- Swift Demo: [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview), [Metal compute](https://developer.apple.com/documentation/metal/compute-passes), [`MPSImageGaussianBlur`](https://developer.apple.com/documentation/metalperformanceshaders/mpsimagegaussianblur), [`DragGesture`](https://developer.apple.com/documentation/swiftui/draggesture)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`DragGesture`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#gestures)
- Technique: [fluidInk.md](../swift-demo/docs/ideas/fluidInk.md); studies [WebGL-Fluid-Simulation](https://github.com/PavelDoGreat/WebGL-Fluid-Simulation)

### Dust

Delete a message and it blows away as dust. Undo plays it backwards, and the dust falls back into place as the message.

The bubble is swapped for a picture of itself, cut into grains so fine that nobody sees the change. Each grain leaves at its own moment and rides a field of whirls. Swift Demo moves the grains on the graphics processor, and BK-Demo on a few threads.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Dust in Swift Demo](shots/swift/dust.jpg) | ![Dust in BK-Demo on macOS](shots/bk/dust.jpg) | ![Dust in BK-Demo on Malaysia](shots/malaysia/dust.jpg) |

- Page argument: `dust`
- Swift Demo: [`ScrollView`](https://developer.apple.com/documentation/swiftui/scrollview), [`ImageRenderer`](https://developer.apple.com/documentation/swiftui/imagerenderer), [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview)
- BK-Demo: [`ScrollView`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#scrolling), [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas)
- Technique: [dust.md](../swift-demo/docs/ideas/dust.md); studies [Telegram’s DustEffect](https://github.com/TelegramMessenger/Telegram-iOS/tree/master/submodules/TelegramUI/Components/DustEffect)

### Sticker Peel

Stickers on a board. Pull one by its edge and it curls, with its white back and a shadow. Past a certain point the glue lets go, and it can be put elsewhere.

The sheet is wrapped around an invisible cylinder that rolls half as far as the hand moves. For each pixel a shader asks which points of the sheet land there, at most two, and draws the lower one first.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Sticker Peel in Swift Demo](shots/swift/stickerPeel.jpg) | ![Sticker Peel in BK-Demo on macOS](shots/bk/stickerPeel.jpg) | ![Sticker Peel in BK-Demo on Malaysia](shots/malaysia/stickerPeel.jpg) |

- Page argument: `stickerPeel`
- Swift Demo: [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview), [`ImageRenderer`](https://developer.apple.com/documentation/swiftui/imagerenderer), [`Spring`](https://developer.apple.com/documentation/swiftui/spring), [`DragGesture`](https://developer.apple.com/documentation/swiftui/draggesture)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`Spring`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#spring), [`PopUpButton`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#choices)
- Technique: [stickerPeel.md](../swift-demo/docs/ideas/stickerPeel.md); studies [sticker-peel-demo](https://github.com/elishacoad/sticker-peel-demo)

### Particle Life

Dots of six colors, and a table that says which color likes which. Nobody tells them to form worms or cells, but they do. Change one square of the table and the world changes.

Each of the 7,168 dots adds up the pulls of the dots near it. The likes need not be mutual, and that keeps the world moving. Swift Demo does the sums on the graphics processor; BK-Demo shares them between threads.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Particle Life in Swift Demo](shots/swift/particleLife.jpg) | ![Particle Life in BK-Demo on macOS](shots/bk/particleLife.jpg) | ![Particle Life in BK-Demo on Malaysia](shots/malaysia/particleLife.jpg) |

- Page argument: `particleLife`
- Swift Demo: [`MTKView`](https://developer.apple.com/documentation/metalkit/mtkview), [Metal compute](https://developer.apple.com/documentation/metal/compute-passes)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes)
- Technique: [particleLife.md](../swift-demo/docs/ideas/particleLife.md); studies [particle-life](https://github.com/hunar4321/particle-life)

### Liquid Swipe

Pages that pour over each other. Pull at the edge and a bulge of the next page follows the hand. Let go, and it fills the window or falls back.

A single number, the progress, sets the shape of the wave: the bulge grows first, and the edge follows later. A spring moves that number and goes on with the speed of the hand.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Liquid Swipe in Swift Demo](shots/swift/liquidSwipe.jpg) | ![Liquid Swipe in BK-Demo on macOS](shots/bk/liquidSwipe.jpg) | ![Liquid Swipe in BK-Demo on Malaysia](shots/malaysia/liquidSwipe.jpg) |

- Page argument: `liquidSwipe`
- Swift Demo: [`Shape`](https://developer.apple.com/documentation/swiftui/shape), [`TimelineView`](https://developer.apple.com/documentation/swiftui/timelineview), [`DragGesture`](https://developer.apple.com/documentation/swiftui/draggesture)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [`Spring`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#spring), [`DragGesture`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#gestures)
- Technique: [liquidSwipe.md](../swift-demo/docs/ideas/liquidSwipe.md); studies [liquid-swipe](https://github.com/Cuberto/liquid-swipe)

## Type

### Text Flow

A magazine page with lamps that drift through its text. The words make room, and each line goes on at the other side of a lamp. Drag the lamps, or hold them still to read.

Letters are measured once, when the page opens. After that, fitting a line is a search in a list of places where it may end, so the whole page can be set again on every frame.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Text Flow in Swift Demo](shots/swift/textFlow.jpg) | ![Text Flow in BK-Demo on macOS](shots/bk/textFlow.jpg) | ![Text Flow in BK-Demo on Malaysia](shots/malaysia/textFlow.jpg) |

- Page argument: `textFlow`
- Swift Demo: [Core Text](https://developer.apple.com/documentation/coretext), [`Canvas`](https://developer.apple.com/documentation/swiftui/canvas), [`TimelineView`](https://developer.apple.com/documentation/swiftui/timelineview), [`accessibilityRepresentation`](<https://developer.apple.com/documentation/swiftui/view/accessibilityrepresentation(representation:)>)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [`DragGesture`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#gestures), [accessibility nodes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#accessibility-modifiers)
- Technique: [textFlow.md](../swift-demo/docs/ideas/textFlow.md); studies [Pretext](https://github.com/chenglou/pretext)

### Flap Board

The departure board of an old station. Every cell goes through all the letters in between, so the cells stop at different times. Write a message and the board shows it.

Each cell has a drum that turns one way only, and that gives the rhythm; nobody drew it. One shader draws all the flaps, with their light and shadow. On macOS they also clatter; on Linux the board is silent.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Flap Board in Swift Demo](shots/swift/flapBoard.jpg) | ![Flap Board in BK-Demo on macOS](shots/bk/flapBoard.jpg) | ![Flap Board in BK-Demo on Malaysia](shots/malaysia/flapBoard.jpg) |

- Page argument: `flapBoard`
- Swift Demo: [Core Text](https://developer.apple.com/documentation/coretext), [`AVAudioEngine`](https://developer.apple.com/documentation/avfaudio/avaudioengine), [`TextField`](https://developer.apple.com/documentation/swiftui/textfield), [`Toggle`](https://developer.apple.com/documentation/swiftui/toggle)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [shader passes](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#shader-passes), [`TextField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-fields), [`Button`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#buttons)
- Technique: [flapBoard.md](../swift-demo/docs/ideas/flapBoard.md); studies [splitflap](https://github.com/scottbez1/splitflap)

### Magnetic Type

A headline whose letters grow bold and wide as the pointer comes near. The line stays as wide as the poster, so the other letters squeeze together. Write your own words, or make the letters push and pull.

The system font is variable: weight and width can take any value. The distance to the pointer becomes a number on a bell curve, and a spring follows it. A short search finds the width that is left for the letters far away.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Magnetic Type in Swift Demo](shots/swift/magneticType.jpg) | ![Magnetic Type in BK-Demo on macOS](shots/bk/magneticType.jpg) | ![Magnetic Type in BK-Demo on Malaysia](shots/malaysia/magneticType.jpg) |

- Page argument: `magneticType`
- Swift Demo: [Core Text](https://developer.apple.com/documentation/coretext), [`Canvas`](https://developer.apple.com/documentation/swiftui/canvas), [`TimelineView`](https://developer.apple.com/documentation/swiftui/timelineview), [`TextField`](https://developer.apple.com/documentation/swiftui/textfield), [`Picker`](https://developer.apple.com/documentation/swiftui/picker)
- BK-Demo: [`AnimatedCanvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas), [`TextField`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-fields), [`SegmentedControl`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#choices)
- Technique: [magneticType.md](../swift-demo/docs/ideas/magneticType.md); studies [React Bits’ VariableProximity](https://github.com/DavidHDev/react-bits/blob/main/src/content/TextAnimations/VariableProximity/VariableProximity.jsx)

## Mini Apps

### Messages

A small messaging app. Send a text, choose an effect with the sparkles, double-click a bubble to react and click a picture to open it. The people are made up, the answers are written in the app, and nothing leaves the window.

Bubbles arrive in their own ways: they slam, whisper, shake or hide under ink, and balloons or confetti cross the screen. SwiftUI and the kit both do this with keyframes and phases, and the kit got its own from this page.

| Swift Demo on macOS | BK-Demo on macOS | BK-Demo on Malaysia |
|---|---|---|
| ![Messages in Swift Demo](shots/swift/messages.png) | ![Messages in BK-Demo on macOS](shots/bk/messages.png) | ![Messages in BK-Demo on Malaysia](shots/malaysia/messages.png) |

| The demo window, in Swift Demo | In BK-Demo on macOS | In BK-Demo on Malaysia |
|---|---|---|
| ![Messages, demo window in Swift Demo](shots/swift/window-messages.png) | ![Messages, demo window in BK-Demo on macOS](shots/bk/window-messages.png) | ![Messages, demo window in BK-Demo on Malaysia](shots/malaysia/window-messages.png) |

- Page argument: `messages`
- Swift Demo: [`KeyframeAnimator`](https://developer.apple.com/documentation/swiftui/keyframeanimator), [`PhaseAnimator`](https://developer.apple.com/documentation/swiftui/phaseanimator), [`TextRenderer`](https://developer.apple.com/documentation/swiftui/textrenderer), [`matchedGeometryEffect`](<https://developer.apple.com/documentation/swiftui/view/matchedgeometryeffect(id:in:properties:anchor:issource:)>), [`Canvas`](https://developer.apple.com/documentation/swiftui/canvas)
- BK-Demo: [`use_keyframe_animator`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#keyframes-and-phases), [`use_phase_animator`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#keyframes-and-phases), [`use_content_transition`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/14-animations.md#transitions), [`SystemFont`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#text-on-a-canvas), [`Canvas`](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/05-controls.md#canvas)

## Launch arguments

Both apps read the same arguments, so one command opens the same thing in each.

| Argument | Values | Opens |
|---|---|---|
| `-page` | The page argument of each page above | That page |
| `-window` | `navigationView`, `navigationSplit`, `overlaySplit`, `viewSwitcher`, `multiLayout`, `styleClasses`, `messages` | That demo window |
| `-appearance` | `light`, `dark` | The app in that look; BK-Demo ignores it on Linux |
| `-study` | `YES` | How It Works, with the page of an idea |
| `-play` | An effect, such as `slam`, `ripple` or `confetti`; or `send`, `picture`, `react`, `zoom` | A moment of Messages, with `-window messages` |

The lists are `DemoPage` and `DemoWindow` in [DemoPage.swift](../swift-demo/Sources/SwiftDemo/DemoPage.swift), and `Page`
and `DemoWindow` in [page.rs](../bk-demo/src/page.rs).

## What differs on Malaysia

The goal is the same app on both systems. On macOS, AppKit gives BK-Demo its windows, menus and glass. On Linux, the kit
draws the window and the compositor draws the glass;
[Who provides what on each platform](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/18-platform.md#who-provides-what-on-each-platform)
has the whole list. These are the differences in BK-Demo's own code:

| Where | On macOS | On Linux | Code |
|---|---|---|---|
| Light or dark | View > Appearance and `-appearance` choose it | The desktop chooses it, because the compositor draws the glass of every app in the look of the desktop; the menu is disabled | [commands.rs](../bk-demo/src/commands.rs), [launch.rs](../bk-demo/src/launch.rs) |
| Traffic lights | AppKit draws them | The kit draws them | [main_window.rs](../bk-demo/src/main_window.rs) |
| Tab View | The tabs are AppKit's: they can be dragged, detached and seen in the overview | [The kit draws the tab bar](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/08-windows.md#tabs). The overview and what needs the order of the tabs, such as moving one, are disabled | [tab_windows.rs](../bk-demo/src/pages/tab_windows.rs) |
| Flap Board | The flaps clatter | It is silent and the sound button is disabled | [flap_board_clatter.rs](../bk-demo/src/ideas/flap_board_clatter.rs) |
| About Dialog, facts for a bug report | macOS, AppKit and the graphics processor | The name of the distribution, without the graphics processor | [debug_info.rs](../bk-demo/src/debug_info.rs) |

## Outside Malaysia

BK-Demo looks like Swift Demo on Linux because it runs on [Malaysia](https://github.com/ES-MRT/malaysia). The app does not
blur anything itself. It tells the compositor where its glass is, and Malaysia's compositor draws the glass, the blur and
the edge of the window.

The app asks for them with Malaysia's own Wayland protocols, `limitless`, which are in
[BarrierKit](https://github.com/ES-MRT/barrierkit/tree/main/crates/limitless/protocols). A desktop that does not implement
them, such as GNOME, KDE Plasma or sway, gives the app no blur. BK-Demo still opens there, with flat fills in place of the
glass.

This is the same program, on the same day, on both kinds of desktop:

| On Malaysia | On sway, without Malaysia's protocols |
|---|---|
| ![Light Table in BK-Demo on Malaysia](shots/malaysia/lightTable.jpg) | ![Light Table in BK-Demo on sway](shots/other/lightTable.jpg) |
| ![Multi-Layout's window in BK-Demo on Malaysia](shots/malaysia/window-multiLayout.png) | ![Multi-Layout's window in BK-Demo on sway](shots/other/window-multiLayout.png) |

| Without | What is missing | What the kit does instead |
|---|---|---|
| `limitless_effects_v1` | The blur and the glass of the sidebar, the bars, the panels, the menus and the sheets | [Fills them with a flat color](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/15-backdrops-and-media.md#who-draws-the-blur) |
| `limitless_window_style_v1` | The frame of the window and of its popups, and the glass knob of a slider or a switch while it is held | [Draws the frame itself](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/09-titlebars.md#frame-lines-outside-malaysia), and an opaque knob |
| `limitless_focus_manager_v1` | The tint that the wallpaper gives to a window, and focus mode | Uses the plain colors and the desktop's own full screen |
| `org_kde_kwin_appmenu_manager`, which is KDE's | The app's menus in a menu bar at the top of the screen | Nothing: the menus do not show |

The [table of protocols](https://github.com/ES-MRT/barrierkit/blob/main/docs/barrierkit/18-platform.md#wayland-protocols) in
BarrierKit's guide has every one, with its version. A desktop that implements them gets the same look as Malaysia. Only
sway was tried here; GNOME and KDE Plasma were not.

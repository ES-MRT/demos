Legend: `[x]` present and working; `[~]` present in a different native form; `[-]` not possible or left out on macOS; `[!]` missing or broken.

# Feature inventory (acceptance checklist)

Derived from Adwaita Demo (libadwaita 1.11.alpha). Every line is one control, option, state or behaviour. Widget names in parentheses are the GTK/Adwaita originals. Texts are described by meaning, so write your own copy; short labels in "quotes" are the actual labels. Lines tagged **[quirk]** describe odd behaviour of the original: decide per item whether to copy or fix it. Lines tagged **[lib]** come from library defaults, not from the demo's own source.

Conventions:
- `sp` = a pixel that scales with the system text size; at normal text size 1 sp = 1 px.
- "Pill" = large, fully rounded button. "Suggested" = accent-filled. "Destructive" = red. "Flat" = no background until hovered.
- "Standard status page" = centred large icon, big title, short description, optional content below, scrolls when it does not fit (AdwStatusPage).
- "Dialog" = AdwDialog: attached to its parent window, has a header bar with title and close button, closes on Escape.

## App shell
### Window
- [~] SHELL-01 Main window (AdwApplicationWindow): title "Adwaita Demo", default size 1000 × 720, resizable → title is Swift Demo; the title bar shows the current page name
- [x] SHELL-02 Close-window shortcut: Cmd+W on macOS, Ctrl+W elsewhere
- [~] SHELL-03 Launch opens one main window; the app is non-unique, so launching again starts an independent instance → macOS runs one instance; launching again brings it to the front
- [~] SHELL-04 Whole window content sits inside one toast overlay (AdwToastOverlay) shared by all pages; toasts raised by Boxed Lists, Banner, Toasts and Alert Dialog appear at the bottom centre of the main window, over sidebar and content → toasts are centred on the detail pane, not on the whole window
- [x] SHELL-05 Toast survives a page change, because the overlay belongs to the window and not to the page
- [x] SHELL-06 **[lib]** Toast defaults: 5 s timeout, close button shown, one toast visible at a time, further normal-priority toasts queue, high-priority toasts show at once and push the current one back to the head of the queue; Escape dismisses while focus is in the toast
- [~] SHELL-07 Two-pane layout: sidebar and content (AdwNavigationSplitView); sidebar minimum width 220 sp; **[lib]** maximum 280 sp, preferred 25% of the window width → native split view, 220 pt minimum; the user drags the divider, no 25% rule
### Sidebar
- [~] SHELL-08 Sidebar header bar (AdwHeaderBar): app title in the centre, search toggle at the start, main menu button at the end → title in the title bar, search field always visible, menu in the menu bar
- [x] SHELL-09 Sidebar list (AdwSidebar): each row has an icon and a title; single selection
- [x] SHELL-10 Section 1, no title: Welcome
- [x] SHELL-11 Section 2 "Navigation": Navigation View, Split Views, View Switcher, Tab View, Bottom Sheet, Carousel
- [x] SHELL-12 Section 3 "Controls": Boxed Lists, Toggle Groups, Buttons
- [x] SHELL-13 Section 4 "Display": Banner, Toasts, Spinner, Avatar
- [x] SHELL-14 Section 5 "Dialogs": Alert Dialog, About Dialog
- [x] SHELL-15 Section 6 "Layout": Clamp, Wrap Box, Multi-Layout View
- [x] SHELL-16 Section 7 "Miscellaneous": Style Classes, Animations
- [~] SHELL-17 Sidebar row for Spinner uses a live animated spinner as its icon (AdwSpinnerPaintable); all other rows use static symbolic icons that stand for the page's widget → symbol with a repeating colour effect; still when Reduce Motion is on
- [x] SHELL-18 Welcome is selected and shown at launch
- [x] SHELL-19 Activating a row replaces the content with a newly created page: page state (values, toggles, counters) resets every time the page is entered again
- [x] SHELL-20 Activating the row that is already shown does not recreate the page; when collapsed it only navigates to the content
- [~] SHELL-21 Content navigation title equals the sidebar row title, but every page hides the title in its own header bar (header bar shows only window controls and, when collapsed, the back button) → macOS title bar shows the page name
### Search
- [~] SHELL-22 Search toggle button (GtkToggleButton, magnifier icon) shows/hides a search bar (GtkSearchBar) under the sidebar header; two-way bound with the search bar state → search field is always visible in the sidebar; Command-F focuses it
- [x] SHELL-23 Search field (GtkSearchEntry): placeholder says it finds pages; takes the full sidebar width
- [~] SHELL-24 Typing anywhere in the window opens the search bar and starts the search (key capture) → Command-F starts the search; typing in the list selects rows natively
- [x] SHELL-25 Rows are filtered live by title: substring match, case-insensitive (GtkStringFilter); **[lib]** sections without matches are hidden
- [x] SHELL-26 Empty result state in the sidebar (AdwStatusPage): magnifier icon, title for "no results", description suggesting another search
- [x] SHELL-27 Return in the search field moves keyboard focus to the sidebar list
- [~] SHELL-28 **[lib]** Escape in the search field closes the search bar and clears the filter → Escape clears the field; the field itself stays visible
### Main menu and app actions
- [~] SHELL-29 Main menu button (GtkMenuButton): menu icon, tooltip "Main Menu", opened by F10 → the macOS menu bar takes its place
- [~] SHELL-30 Menu section 1: "Inspector", "Adaptive Preview" → Toggle Compact Width in the View menu; no inspector
- [~] SHELL-31 Menu section 2: "Preferences", "Keyboard Shortcuts", "About Adwaita Demo"; all items have mnemonics → app menu and Help menu; macOS has no mnemonics
- [-] SHELL-32 "Inspector" opens the toolkit's interactive UI debugger (GTK Inspector); native counterpart needs a substitute or a documented omission → GTK only; use Xcode's view debugger instead
- [~] SHELL-33 "Adaptive Preview" toggles on/off a mode that shows the window content inside a simulated device-size frame (AdwApplicationWindow adaptive-preview) to test narrow layouts → View > Toggle Compact Width resizes the front window
- [~] SHELL-34 "Preferences" opens the preferences dialog on the active window; shortcut Cmd+, on macOS, Ctrl+, elsewhere → native Settings window with Command-comma
- [~] SHELL-35 "Keyboard Shortcuts" opens the shortcuts dialog; **[lib]** shortcut Ctrl+? → own window, opened with Command-slash
- [~] SHELL-36 "About" opens the app's about dialog on the active window → own window, opened from the app menu
- [~] SHELL-37 Quit action: Cmd+Q on macOS, Ctrl+Q elsewhere; quits at once, not listed in the menu → native Quit item in the app menu, Command-Q
### Adaptive behaviour
- [~] SHELL-38 Breakpoint: window width ≤ 500 sp collapses the split view to one pane, sidebar as root and content as pushed page (AdwBreakpoint) → a narrow window (600 pt or less) hides the sidebar; the sidebar button brings it back
- [-] SHELL-39 At the same breakpoint the sidebar changes to "page" mode: rows look like a full-width boxed list and have no persistent selection (AdwSidebar mode) → macOS sidebars have no page mode
- [~] SHELL-40 When collapsed, activating a row slides the content page in; the content header bar shows a back button; back swipe and Escape also return → no pushed page; the sidebar button shows and hides the list
- [x] SHELL-41 Growing the window past 500 sp restores both panes with the current page kept
- [x] SHELL-42 Every page works at 360 px width without horizontal scrolling
### Shortcuts dialog (AdwShortcutsDialog)
- [~] SHELL-43 Dialog lists shortcuts in titled groups, each row with a title and drawn key caps → window with a searchable grouped form; keys are plain text symbols
- [~] SHELL-44 Group "General": Open Menu (F10), Preferences, Keyboard Shortcuts, Close Current Window (Ctrl+W), Quit; accelerators for app actions are read from the live bindings → Mac shortcuts from a fixed list; Control-F2 replaces F10
- [~] SHELL-45 Group "Tab View": New Tab (Ctrl+T), New Window (Ctrl+N), Close Tab (Ctrl+W) → Command keys instead of Control
- [~] SHELL-46 Untitled group: Previous Tab (Ctrl+Shift+Tab or Ctrl+PageUp), Next Tab (Ctrl+Tab or Ctrl+PageDown), First Tab (Ctrl+Home), Last Tab (Ctrl+End) → part of the Tab View group; no Page Up or Page Down alternatives
- [~] SHELL-47 Untitled group: Move Tab Left (Ctrl+Shift+PageUp), Move Tab Right (Ctrl+Shift+PageDown); the pair is swapped in right-to-left layouts → part of the Tab View group; no right-to-left swap, English only
- [~] SHELL-48 Untitled group: Switch to Tab 1–9 (Alt+1…9), Switch to Tab 10 (Alt+0) → Command-1 to 9 and Command-0 instead of Alt
### Preferences dialog (AdwPreferencesDialog)
- [~] SHELL-49 Dialog: requested content height 1000 (limited by the window), search enabled; nothing in it changes real settings → native Settings window with a fixed size of 560 × 640
- [~] SHELL-50 Two pages with a view switcher in the header: "Layout" (first) and "Search", each with icon and mnemonic; **[lib]** switcher moves to a bottom bar at dialog width ≤ 600 px → native settings tabs in the toolbar; no mnemonics or bottom bar
- [x] SHELL-51 Layout page: always-visible banner without a button at the top saying that pages can have one (AdwBanner)
- [x] SHELL-52 Layout page: page description text saying that pages can have one
- [x] SHELL-53 Layout, group "Pages": description that preferences are organised in pages, plus two plain rows naming the pages (AdwActionRow)
- [x] SHELL-54 Layout, group "Groups": description explaining grouping and that long descriptions wrap, plus four plain rows: untitled group, Pages, Groups, Preferences
- [x] SHELL-55 Layout, group "Preferences": one plain row noting that rows go into the list, and below the list a dimmed one-line label (12 px margin above/below, start-aligned, ellipsised) noting that other widgets go after it
- [x] SHELL-56 Layout, group "Toasts": row "Show a Toast" with button "Show"; it shows a simple example toast inside the dialog, not in the main window
- [~] SHELL-57 Layout, group "Subpages": description that dialogs can have subpages; rows "Open Subpage" and "Open Another Subpage", activatable, with a forward chevron → the forward chevron is drawn; rows are buttons
- [~] SHELL-58 Subpage 1 (AdwNavigationPage "Subpage"): header bar with back button, status page with title only and pill button "Open Another Subpage" that pushes subpage 2 on top → own Back button, because the system one fails in a settings window
- [~] SHELL-59 Subpage 2 ("Another Subpage"): header bar with back button, status page with title only → own Back button, because the system one fails in a settings window
- [~] SHELL-60 Search page, group "Searching": description plus three rows: use the search button, a row showing the Ctrl+F key caps (AdwShortcutLabel, 12 px margins), type directly → the shortcut is text, not drawn key caps
- [x] SHELL-61 Dialog search: opened by the header search button, Ctrl+F/Cmd+F or by typing; **[lib]** filters rows of all pages by title/subtitle, results show page and group as subtitle, activating a result goes to that row, empty state when nothing matches
### About dialog (AdwAboutDialog)
- [~] SHELL-62 Main view: app icon, app name, developer "The GNOME Project", version button; name, summary, links and licence are read from the app metadata file → own window with own app data
- [x] SHELL-63 Release notes for the current version: one short line about a new build
- [~] SHELL-64 Links: website, issue tracker, support/help, plus two extra links "Documentation" and "Chat" → own links; a click shows a toast instead of opening the address
- [~] SHELL-65 Credits: 8 named developers, a design team listed as both designers and artists, translator credits when a translation provides them (native app: use own credits) → own short credits
- [~] SHELL-66 Legal: two copyright lines (2017–2022 and 2023–2024 holders), licence LGPL 2.1 or later (native app: use own values) → own notes on software and trademarks; no copyright line or licence
- [~] SHELL-67 Troubleshooting page: shows the debug info text, with copy button and save button; suggested file name `adwaita-1-demo-debug-info.txt` → own file name, swift-demo-debug-info.txt
### Debug info (plain text)
- [~] SHELL-68 Line 1: demo name, library version and VCS tag in brackets, then a blank line; every block below is a heading plus "- key: value" lines and a blank line → app name, version and build number; no VCS tag
- [~] SHELL-69 Block "Compiled against": GLib and GTK versions (native: SDK/deployment target) → minimum macOS and build configuration
- [~] SHELL-70 Block "Running against": GLib and GTK versions at run time (native: framework/OS versions) → macOS and AppKit versions
- [~] SHELL-71 Block "System": OS name and OS version → part of the block "Running on"
- [~] SHELL-72 Block "GTK": windowing backend (X11, Wayland, Broadway, Windows, macOS) and renderer (Vulkan, NGL, GL, Cairo) → block "Hardware": architecture, graphics and display scale
- [~] SHELL-73 Block "Flatpak", only inside a Flatpak: runtime, runtime commit, arch, Flatpak version, devel yes/no (native: sandbox/bundle info when present) → Flatpak does not exist; the sandbox state is shown
- [~] SHELL-74 Block "Environment": desktop, session name with type, language, running inside Builder yes/no → sandbox and Xcode; language left out for privacy, macOS has one desktop
- [-] SHELL-75 Environment block appends these variables only when set: GTK_DEBUG, GTK_THEME, ADW_DEBUG_COLOR_SCHEME, ADW_DEBUG_ACCENT_COLOR, ADW_DEBUG_HIGH_CONTRAST, ADW_DISABLE_PORTAL → GTK variables do not exist; a block with appearance settings takes their place
### General
- [~] SHELL-76 Light and dark appearance, accent colour and high contrast follow the system live; there is no in-app switch → follows the system, and the View menu can force light or dark
- [~] SHELL-77 All buttons and menu items are reachable by keyboard; labels with a mnemonic respond to Alt+letter → native keyboard navigation; macOS has no mnemonics

## Welcome
- [x] WELCOME-01 Header bar without title
- [x] WELCOME-02 Standard status page (AdwStatusPage): welcome icon, welcome title with the app name, description that this is a tour of the library
- [x] WELCOME-03 No controls on the page

## Navigation View
- [x] NAVVIEW-01 Header bar without title; standard status page: icon for navigation, title "Navigation View", description as a page-based navigation container
- [x] NAVVIEW-02 Pill button "Run the Demo", centred, opens the demo dialog
- [~] NAVVIEW-03 Dialog (AdwDialog): 360 × 360 content, minimum width 360, title names the navigation view demo; contains a navigation stack (AdwNavigationView) starting at Page 1 → own window, 480 × 420, instead of a dialog
- [x] NAVVIEW-04 Header bar of each stack page shows that page's title ("Page 1" … "Page 4") and a close button; pushed pages also show a back button
- [x] NAVVIEW-05 Page 1: two centred pill buttons, stacked, 18 px apart: "Open Page 2" and "Open Page 3"
- [x] NAVVIEW-06 Page 2: one centred pill button "Open Page 4"
- [x] NAVVIEW-07 Page 3: no buttons, a centred large-title label "Page 3"; end of every path
- [x] NAVVIEW-08 Page 4: one centred pill button "Open Page 3"
- [x] NAVVIEW-09 Paths: 1→2→4→3 and 1→3; back returns through the actual path, not a fixed order
- [~] NAVVIEW-10 **[lib]** Push/pop slide animation; back by button, Escape, Alt+Left, or swipe from the start edge; the back button's tooltip/context menu shows the earlier pages → native slide and Back button; earlier pages have a separate toolbar menu
- [x] NAVVIEW-11 **[lib]** Escape on Page 1 closes the dialog

## Split Views
- [x] SPLIT-01 Header bar without title; standard status page: split icon, title "Split Views", description about showing sidebar and content
- [x] SPLIT-02 Two pill buttons, stacked, 18 px apart, centred: "Navigation Split View" and "Overlay Split View"; each opens its dialog
### Navigation split view dialog
- [~] SPLIT-03 Dialog: content 640 × 480, minimum 360 × 200, title "Navigation Split View" (AdwNavigationSplitView inside) → own window, 680 × 480
- [x] SPLIT-04 Sidebar pane: header bar without title, status page titled "Sidebar"
- [~] SPLIT-05 Content pane: header bar without title, status page titled "Content" → the window title is visible above the content
- [x] SPLIT-06 Wide state: both panes side by side; the sidebar has no button
- [x] SPLIT-07 Breakpoint: dialog width ≤ 400 sp collapses to one pane, showing the sidebar, and reveals pill button "Open Content" in it
- [x] SPLIT-08 "Open Content" pushes the content pane; its header then has a back button; back swipe and Escape work too
- [x] SPLIT-09 **[lib]** Sidebar width 180–280 sp, preferred 25%
### Overlay split view dialog
- [~] SPLIT-10 Dialog: content 640 × 480, minimum 360 × 200, title "Overlay Split View"; one header bar over the full width with a raised (shadow-separated) style → own window with a native toolbar
- [x] SPLIT-11 Split view under the header (AdwOverlaySplitView): sidebar status page "Sidebar", content status page "Content"; sidebar visible by default
- [~] SPLIT-12 Header start toggle button (sidebar-at-start icon, tooltip "Toggle Sidebar"), active by default, visible only while the sidebar position is Start → native sidebar button when wide; own toggle when narrow
- [~] SPLIT-13 Header end toggle button (sidebar-at-end icon, same tooltip), visible only while the position is End → the end sidebar is a native inspector
- [x] SPLIT-14 Both header toggles and the split view's shown state are bound both ways: toggling, swiping or clicking outside keeps them in step
- [~] SPLIT-15 In the sidebar: two pill toggle buttons, stacked, 18 px apart, one exclusive group: "Start" (default) and "End"; they move the sidebar to that side at once → segmented picker instead of two pill toggles
- [x] SPLIT-16 Hiding/showing the sidebar is animated and the content resizes while not collapsed
- [x] SPLIT-17 Breakpoint: dialog width ≤ 400 sp collapses: the sidebar floats over the dimmed content; **[lib]** it closes by clicking outside, Escape or swipe, and opens by edge swipe; entering collapse hides the sidebar, leaving it shows it again

## View Switcher
- [x] VIEWSW-01 Header bar without title; standard status page: switcher icon, title "View Switcher", description about switching a window's view
- [x] VIEWSW-02 Pill button "Run the Demo" opens the demo dialog
- [~] VIEWSW-03 Dialog: content 640 × 480, minimum 360 × 200, title names the view switcher demo → own window, 680 × 480
- [x] VIEWSW-04 Header title area holds a wide view switcher (AdwViewSwitcher, wide policy: icon beside label), so the dialog title is not visible in the wide state
- [~] VIEWSW-05 Four views in a stack (AdwViewStack), first selected by default: "World", "Alarm", "Stopwatch", "Timer"; each has a clock-related icon and a mnemonic (W, A, S, E) → Command-1 to 4 instead of mnemonics
- [x] VIEWSW-06 Each view is a standard status page with the same icon and title and a one-line description of that clock function
- [~] VIEWSW-07 Stopwatch entry has badge number 3 and the needs-attention state: accent-coloured badge/dot in both switchers → badge drawn over the native segmented control
- [x] VIEWSW-08 Breakpoint: dialog width ≤ 550 sp removes the switcher from the header (the dialog title shows instead) and reveals a switcher bar at the bottom (AdwViewSwitcherBar: icon above label)
- [x] VIEWSW-09 Header and bottom switcher control the same stack; selection survives the switch between layouts

## Tab View
### Page
- [x] TABS-01 Header bar without title; standard status page: tabs icon, title "Tab View", description as a modern tab widget
- [~] TABS-02 Pill button "Run the Demo" opens a separate tab window filled with three tabs, transient for (kept above) the main window; every click opens another window → normal window, not kept above; may join an open tab window, check on screen
### Tab window (AdwTabViewDemoWindow)
- [~] TABS-03 Window: default 800 × 600, title "Tab View Demo", resizable, own header bar with raised style; tab bar below the header, page content below that → native tab bar; the window title is the title of the tab
- [x] TABS-04 Header start: New Window button (new-window icon, tooltip "New Window")
- [x] TABS-05 Header end: "View Open Tabs" button (grid icon with that tooltip) opens the overview; New Tab button (new-tab icon, tooltip "New Tab")
- [~] TABS-06 Narrow-only header button showing the number of open tabs (AdwTabButton); opens the overview; **[lib]** shows an attention dot when a tab needs attention → narrow toolbar button shows the count; no attention dot
- [~] TABS-07 Breakpoint: window width ≤ 600 px shows the tab-count button and hides the grid button, the New Tab button and the tab bar; new tabs are then made from the overview → New Tab button hides and the count appears; the native tab bar stays
- [~] TABS-08 New window (button or shortcut) opens another tab window with three new tabs, not transient → code opens three tabs; tabbingMode .preferred may join them to an open window
- [x] TABS-09 New tab (button or shortcut) appends a tab, selects it and moves focus to its content
- [x] TABS-10 Tab names are "Tab N"; N counts up from 1 for the whole app run, across all tab windows, and is never reused
- [x] TABS-11 Shortcuts: Cmd+T / Cmd+N / Cmd+W on macOS (Ctrl elsewhere) for new tab, new window, close tab
- [~] TABS-12 **[lib]** Tab shortcuts: Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+PageUp/PageDown, Ctrl+Home/End, Ctrl+Shift+PageUp/PageDown (move tab), Ctrl+Shift+Home/End (move to start/end), Alt+1…9, Alt+0 (10th tab) → all commands exist; Command-digits, and no Page Up or Page Down for switching
- [~] TABS-13 Closing the last tab, or moving it away, closes the window, except while the overview is open → native: a window ends with its last tab, also in the overview
### Tab content page (AdwTabViewDemoPage)
- [x] TABS-14 Content is one text field, centred in the page (GtkEntry), holding the tab title; editing it renames the tab live in tab bar, overview and tooltip
- [~] TABS-15 Tab tooltip: short phrase with the title in bold; title text is escaped, so markup characters show literally → plain text tooltip, because native tab tooltips have no bold
- [x] TABS-16 Page background: random tint out of 8 on creation: blue, green, yellow, orange, red, purple, brown, neutral grey
- [~] TABS-17 Tint tone: same hue and saturation at 92% lightness in light mode, 20% in dark mode; neutral is white in light and #363636 in dark mode → the colour at 18% opacity over the window background
- [-] TABS-18 Accent inside the page is neutral, not the system accent: black at 60% (light) or white at 60% (dark), with white / black-80% text on it → the only accented part is the field's focus ring, drawn by the system
- [x] TABS-19 Tab icon: random icon from the whole icon theme on creation (native: random SF Symbol from a list)
- [-] TABS-20 Overview thumbnail is anchored to the centre of the page when cropped → macOS draws the overview thumbnails
- [~] TABS-21 Thumbnails redraw when dark mode or high contrast changes → macOS redraws the thumbnails
### Tab bar (AdwTabBar) and dragging
- [~] TABS-22 **[lib]** Tabs share the width, scroll when there is no room, show icon + title + close button on hover/selection; hidden while there is one unpinned tab only (autohide) → native tab bar with system widths; icon is part of the tab title
- [~] TABS-23 **[lib]** Middle click closes a tab; right click opens its context menu → native tab bar; its context menu is closed to apps
- [~] TABS-24 Drag reorders tabs inside pinned and unpinned areas separately → native drag; it does not keep pinned and unpinned tabs apart
- [x] TABS-25 Drag a tab onto another tab window's bar to move it there; drag it out of any window to create a new empty tab window holding that tab
- [~] TABS-26 Dropping plain text on a tab (tab bar or overview) sets that tab's title to the text; **[quirk]** the page's text field keeps the old title until it is edited → drop text on the page; native tabs take none; the field updates too
### Overview (AdwTabOverview)
- [~] TABS-27 Full-window grid of tab thumbnails with title, icon and close button; opened by the header buttons, closed by choosing a tab or Escape → native tab overview
- [~] TABS-28 New Tab button inside the overview creates the next "Tab N", selects it and closes the overview → native plus button of the tab overview
- [~] TABS-29 **[lib]** Overview has search over titles (button, Ctrl+F/Cmd+F or typing), a "no results" state and an empty state when all tabs are closed → native overview search; no empty state, because the window closes
- [~] TABS-30 **[lib]** Overview thumbnails have the same context menu, reorder drag, pin state, loading and indicator display as the bar → native thumbnails with system menu; no own actions there
### Tab context menu
- [~] TABS-31 Right-click selects the target tab for all menu actions; while no menu is open the actions work on the selected tab → the native tab menu is closed to apps; the page context menu acts on its own tab
- [~] TABS-32 Menu order, by section: Move to New Window, Duplicate | Pin Tab or Unpin Tab | Icon, Refresh Icon | Loading, Needs Attention, Indicator | Close Other Tabs, Close Tabs to the Left, Close Tabs to the Right | Close → in the Tab menu, toolbar and page context menu; last item is Close Tab
- [x] TABS-33 "Move to New Window": moves the tab with its state into a new tab window that has no other tabs; enabled when the tab is not pinned and the window has more than one tab
- [~] TABS-34 "Duplicate": always enabled; new tab with same title, icon, tint, loading, attention, indicator and muted state; placed after the original and its earlier duplicates (after the pinned area if the original is pinned), never pinned, and selected → placed right after the original, before its earlier duplicates
- [~] TABS-35 "Pin Tab": shown only when the tab is not pinned; moves it to the end of the pinned area as a compact, icon-only tab → pin symbol and icon without title; native tabs keep equal widths
- [x] TABS-36 "Unpin Tab": shown only when the tab is pinned; moves it to the start of the unpinned area
- [x] TABS-37 "Icon" (checkable): checked when the tab has an icon; unchecking removes the icon, checking again restores the same icon; default on
- [~] TABS-38 **[quirk]** Duplicating a tab whose icon is off gives a tab that has no icon to restore → quirk fixed: the duplicate can restore its icon
- [x] TABS-39 "Refresh Icon": picks a new random icon; enabled only while the tab has an icon
- [~] TABS-40 "Loading" (checkable, default off): shows a spinner in place of the tab icon → spinner stands next to the icon, not in its place
- [~] TABS-41 "Needs Attention" (checkable, default off): highlights the tab; **[lib]** if it is scrolled out of view the bar's edge shows a hint → accent dot in the tab title; no hint at the edge of the bar
- [x] TABS-42 "Indicator" (checkable, default off): shows an audio icon button in the tab: playing or muted, with tooltip "Mute Tab" or "Unmute Tab"; unchecking removes icon and tooltip
- [x] TABS-43 Clicking the indicator toggles the muted flag and swaps icon and tooltip; the flag is kept when the indicator is hidden and shown again
- [x] TABS-44 "Close Other Tabs": enabled when either Left or Right is enabled; closes all other unpinned tabs
- [x] TABS-45 "Close Tabs to the Left": enabled when the tab is not pinned and has an unpinned tab directly before it; closes the unpinned tabs before it
- [x] TABS-46 "Close Tabs to the Right": enabled when the tab is not the last one; closes the unpinned tabs after it
- [~] TABS-47 "Close": enabled when the tab is not pinned → named Close Tab
- [x] TABS-48 Closing is immediate, with no confirmation; pinned tabs refuse to close, also through the shortcut
- [x] TABS-49 Checkmarks and enabled states are recomputed for the clicked tab each time the menu opens; when it closes, pin, unpin and all close actions become enabled again for shortcuts

## Bottom Sheet
- [x] SHEET-01 Whole page is a bottom sheet container (AdwBottomSheet): content, bottom bar and sheet
- [x] SHEET-02 Content: header bar without title; standard status page: sheet icon, title "Bottom Sheet", description about a sheet with an optional bottom bar
- [x] SHEET-03 Content keeps a bottom margin equal to the bottom bar's height, so the bar never covers it
- [x] SHEET-04 Bottom bar: minimum height 46 px, toolbar style, centred one-line label "Pull Up Here"
- [x] SHEET-05 Clicking the bar or dragging it up opens the sheet; the bar morphs into the sheet with an animation that follows the finger
- [x] SHEET-06 Open sheet: header bar without a title text and a status page showing only a down-arrow icon, meaning "pull down"
- [x] SHEET-07 **[lib]** Sheet is modal: content behind is dimmed; it closes by clicking outside, Escape, the close button or dragging down; a drag handle is shown; sheet uses the full width by default
- [x] SHEET-08 Starts closed; there is no other control on the page

## Carousel
- [x] CAROUSEL-01 Header bar without title; below it a paged carousel (AdwCarousel) that fills the page, and a page indicator strip along one edge with 6 px margins
- [x] CAROUSEL-02 Three carousel pages; starts on the first; horizontal by default
- [x] CAROUSEL-03 Page 1: standard status page: carousel icon, title "Carousel", description about paginated scrolling
- [~] CAROUSEL-04 Page 2: boxed settings list, maximum width 400 (tightening from 300), 12 px side and 32 px bottom margins, vertically centred → maximum width 440 pt, no tightening
- [x] CAROUSEL-05 Page 3: status page titled "Another Page" with a suggested pill button to return to the first page; it scrolls there with animation
- [x] CAROUSEL-06 Combo row "Orientation": "Horizontal" (default) or "Vertical" (AdwComboRow); changes the scroll axis at once
- [x] CAROUSEL-07 Orientation also moves the indicators: along the bottom edge when horizontal, along the end (trailing) edge when vertical, and turns them to match
- [x] CAROUSEL-08 An empty spacer of the same size as the indicators sits on the opposite edge, so the carousel stays centred
- [x] CAROUSEL-09 Combo row "Page Indicators": "Dots" (default, AdwCarouselIndicatorDots) or "Lines" (AdwCarouselIndicatorLines)
- [x] CAROUSEL-10 Indicators follow the scroll position continuously during a drag, not only after it
- [x] CAROUSEL-11 Switch row "Scroll Wheel", on by default: mouse wheel/trackpad discrete scrolling changes page; off: ignored
- [x] CAROUSEL-12 Switch row "Long Swipes", off by default: off = one swipe moves at most one page; on = a fast swipe can pass several pages
- [x] CAROUSEL-13 Drag/swipe with mouse, touch or trackpad moves between pages, with snap to the nearest page

## Boxed Lists
- [x] LISTS-01 Header bar without title; standard status page: list icon, title "Boxed Lists", description about rows for the boxed list pattern
- [~] LISTS-02 Content column: maximum width 400, tightening from 300 (AdwClamp); groups 12 px apart (AdwPreferencesGroup) → shared page width of 640 pt; native form sections
- [x] LISTS-03 Group 1 (untitled), row 1: title and subtitle, both saying that rows have them (AdwActionRow)
- [~] LISTS-04 Group 1, row 2: title about suffix widgets, with a button "Action" at the end; the button does nothing → the button shows a toast
- [x] LISTS-05 Group 2 (untitled): two rows titled about prefix widgets, each with a radio button at the start, one exclusive group, first selected (GtkCheckButton)
- [x] LISTS-06 Group 2: clicking anywhere on the row selects its radio button
- [x] LISTS-07 Group "Rows With Body", row "Simple": a toggle group of 3 toggles ("Toggle 1/2/3") below the title, inside the same row (AdwActionRow body, AdwToggleGroup); first is active
- [~] LISTS-08 Group "Rows With Body", row "Complex": title, subtitle, flat copy icon button at the end (tooltip "Copy", no action) and the same 3-toggle body → the copy button copies the row title
- [x] LISTS-09 Group "Entry Rows": rows are drawn as separate cards with gaps (separate-rows)
- [~] LISTS-10 Entry Row: editable text with floating title that shrinks above the text when focused or filled, edit icon when idle (AdwEntryRow); empty by default → macOS keeps the label at the side; no floating title or edit icon
- [x] LISTS-11 Entry With Confirmation: an apply button (check icon) appears after the text changes; click or Return applies, hides the button and shows a toast in the main window that changes were applied
- [~] LISTS-12 Entry With Suffix: entry row with a flat copy icon button (tooltip "Copy", no action) → the copy button copies the text
- [x] LISTS-13 Password Entry (AdwPasswordEntryRow): hidden text, a button to reveal/hide it, Caps Lock warning icon
- [x] LISTS-14 Group "Spin Rows", Spin Row: range 0–100, default 50, step 1, page step 10, no decimals, − and + buttons and editable number (AdwSpinRow)
- [~] LISTS-15 Spin Row limits: − is disabled at 0 and + at 100; arrow keys step by 1, Page Up/Down by 10; **[lib]** the scroll wheel never changes the value → limits hold and keys work; the native stepper does not grey out arrows
- [x] LISTS-16 Group "Switch Rows", Switch Row: switch at the end, off by default; clicking the whole row toggles it (AdwSwitchRow)
- [x] LISTS-17 Group "Combo Rows", Combo Row: popup list "Foo" (default), "Bar", "Baz" with a check mark on the current one; the current value shows in the row (AdwComboRow)
- [x] LISTS-18 Enumeration Combo Row: subtitle says that it comes from an enumeration; options are the GtkLicense values by nick, first ("unknown") selected
- [x] LISTS-19 Enumeration values in order **[lib]**: unknown, custom, gpl-2-0, gpl-3-0, lgpl-2-1, lgpl-3-0, bsd, mit-x11, artistic, gpl-2-0-only, gpl-3-0-only, lgpl-2-1-only, lgpl-3-0-only, agpl-3-0, agpl-3-0-only, bsd-3, apache-2-0, mpl-2-0, 0bsd
- [~] LISTS-20 Enumeration Combo Row popup has a search field that filters the options → popover with a search field, because pop-up menus have none
- [~] LISTS-21 Group "Expander Rows", Expander Row: arrow at the end, collapsed by default, expands with animation to two plain nested rows (AdwExpanderRow) → native disclosure group with the arrow at the start
- [~] LISTS-22 Expander Row With an Action: same, plus a flat copy icon button before the arrow (tooltip "Copy", no action); clicking the button does not expand the row → arrow at the start; the copy button copies the title
- [x] LISTS-23 Toggleable Expander Row: has an enable switch, **[lib]** on by default; off collapses the row and disables expanding, on expands it
- [~] LISTS-24 Group "Property Rows": row "Property Row" in property style: small dimmed title above, normal-size value "Value" below; the value text can be selected and copied → native labelled row: title at the side, selectable value at the end
- [~] LISTS-25 Group "Groups With Suffix": the group header has a flat button with add icon and label "Suffix" at the end (AdwButtonContent, no action); one row telling that groups can have one → the button shows a toast
- [~] LISTS-26 Group "Button Rows" (AdwButtonRow): separate cards; each whole row is one centred-label button; none has an action → wide buttons in one card; each shows a toast
- [x] LISTS-27 Button row "Add Input Source": plus icon before the label
- [x] LISTS-28 Button row "Add Calendar": forward chevron after the label
- [x] LISTS-29 Button row "Delete Event": destructive style
- [x] LISTS-30 Button row "Search": suggested style

## Toggle Groups
- [x] TOGGLES-01 Header bar without title; standard status page: toggle group icon, title "Toggle Groups", description as a group of toggle buttons
- [~] TOGGLES-02 One boxed list, maximum width 400 (tightening from 300), four rows, each with a toggle group at the end (AdwToggleGroup) → shared page width of 640 pt
- [~] TOGGLES-03 Every group: exactly one toggle active, first active by default, a click moves the selection with an animated highlight, arrow keys move inside the group; selection has no other effect → native segmented controls; the flat group has no sliding highlight
- [x] TOGGLES-04 Row "Group with Labels": "24-hour", "AM / PM"
- [x] TOGGLES-05 Row "Group with Icons": icons with tooltips "Grid View", "List View", "Dual View"
- [~] TOGGLES-06 Row "Flat Group": flat style (no trough background), icons with tooltips "Left Align", "Center Align", "Right Align", "Justify" → row of toggle buttons in the accessory bar style
- [x] TOGGLES-07 Row "Round Group": fully rounded style, icons with tooltips "Picture Mode" (camera), "Recording Mode" (video)

## Buttons
- [x] BUTTONS-01 Header bar without title; standard status page: buttons icon, title "Buttons", description about button helper widgets
- [~] BUTTONS-02 Grid of 6 split buttons, centred, 3 columns × 2 rows, 12 px spacing, in a 400-wide clamp (AdwSplitButton: main part plus dropdown arrow part) → two form sections with three native split buttons each
- [x] BUTTONS-03 Row 1 has the regular style, row 2 the same buttons in flat style
- [x] BUTTONS-04 Column 1: icon only (open document), tooltip "Open"
- [~] BUTTONS-05 Column 2: label "Open" with mnemonic O; may shrink and ellipsise → no mnemonic; the button keeps its full size
- [~] BUTTONS-06 Column 3: icon plus label "Open" with mnemonic (AdwButtonContent); may shrink and ellipsise → no mnemonic; the button keeps its full size
- [~] BUTTONS-07 Main part of each button: clickable, does nothing → a click shows a toast
- [~] BUTTONS-08 Dropdown part: opens a menu with "Item 1", "Item 2", "Item 3"; the items have no action, so they appear disabled → the items are enabled and show a toast

## Banner
- [x] BANNER-01 Header bar without title; banner directly below it over the full page width; status page centred in the rest
- [~] BANNER-02 Standard status page: banner icon, title "Banner", description as a bar with contextual information; settings list with maximum width 400 (tightening from 300) → shared page width of 640 pt
- [~] BANNER-03 Banner (AdwBanner): title plus optional button; shown by default; reveal and hide are animated → built from a bar, a label and a button
- [x] BANNER-04 Switch row "Show Banner", on by default, bound both ways with the banner's revealed state
- [~] BANNER-05 Entry row "Title": default text says that the connection is metered and updates are paused; every edit updates the banner title live; spell check, word completion, sentence capitalisation → native text field; spelling follows the system settings
- [~] BANNER-06 Entry row "Button": default text "Network Settings" with a mnemonic underscore before N; edits update the banner button live; spell check, word completion, word capitalisation → no underscore; spelling follows the system settings
- [-] BANNER-07 An underscore in the button text marks the mnemonic and is not displayed → macOS has no mnemonics
- [x] BANNER-08 Switch inside the "Button" row, on by default: off makes the entry read-only and removes the banner's button; on restores the button with the entry's text
- [x] BANNER-09 Empty button text also removes the button
- [x] BANNER-10 Switch row "Suggested Style", off by default: on = accent-coloured banner button, off = default style; disabled while the button switch is off, but keeps its value
- [x] BANNER-11 Clicking the banner button shows a toast that the banner action was triggered; the banner stays visible

## Toasts
- [~] TOASTS-01 Header bar without title; standard status page: toast icon, title "Toasts", description as transient in-app notifications; boxed list, maximum width 400 (tightening from 300) → shared page width of 640 pt
- [x] TOASTS-02 Row "Simple Toast", button "Show": adds a normal-priority toast with a short title; each click queues one more
- [x] TOASTS-03 Row "Toast With an Action", button "Show": state machine below; toast has an "Undo" button and high priority
- [x] TOASTS-04 Undo state, count 0 → 1: a new toast says that one named sample item was deleted; the trash button becomes enabled
- [x] TOASTS-05 Undo state, count n → n+1 while that toast exists: same toast, title changes to "N items deleted", its timeout restarts (or it moves forward in the queue); no second toast
- [x] TOASTS-06 Pressing "Undo": closes the toast and shows a new high-priority toast, without a button, saying that deleting N items is being undone; singular/plural by N
- [x] TOASTS-07 When the undo toast goes away for any reason (timeout, close, Undo, trash button, dismiss all): count returns to 0 and the trash button is disabled
- [x] TOASTS-08 Numbers in these titles use tabular digits, so the toast width does not jump
- [x] TOASTS-09 Same row, flat trash icon button, disabled by default: enabled only while the undo toast exists; dismisses only that toast
- [~] TOASTS-10 Row "Toast With a Long Title", button "Show": adds a normal toast with a sentence of about 120 characters of placeholder text, to show ellipsising → wraps to two lines before it is cut off
- [x] TOASTS-11 Row "Dismiss all Toasts", button "Dismiss", always enabled: closes the visible toast and clears the whole queue
- [x] TOASTS-12 Leaving the page does not dismiss its toasts

## Spinner
- [~] SPINNER-01 Header bar without title; status page with a large animated spinner in the icon place (AdwSpinnerPaintable), title "Spinner", description as a modern spinner widget → native spinner, scaled up to twice its size
- [x] SPINNER-02 The spinner runs all the time while the page is visible; no controls
- [x] SPINNER-03 **[lib]** The spinner keeps animating even when system animations are reduced

## Avatar
- [x] AVATAR-01 Header bar without title; page scrolls vertically only; content starts at the top with 36 px vertical and 12 px side margins
- [~] AVATAR-02 Large avatar (AdwAvatar) centred at the top, 36 px above the large title "Avatar" and a description about a user avatar with a generated fallback; 36 px below it follows the settings list → form header with smaller margins
- [~] AVATAR-03 Settings list and contacts list: maximum width 400 (tightening from 300), 12 px apart → shared page width of 640 pt
- [x] AVATAR-04 Entry row "Text": the avatar's name; filled at page creation with a random "First Last" name; edits update avatar initials and colour live; name-type input, no spell check, word capitalisation
- [x] AVATAR-05 Switch row "Show Initials", on by default: on = initials, off = generic person icon as fallback
- [x] AVATAR-06 **[lib]** Initials: first letter of the text plus first letter of the last word, upper case; empty text shows the person icon
- [~] AVATAR-07 **[lib]** Fallback background: one of 14 colour gradients chosen from a hash of the text, so the same name always has the same colour; random colour for empty text → 12 system colours; empty text always gets the same one
- [x] AVATAR-08 Row "File": button with open icon and the current file name, ellipsised in the middle; initial text is "(None)"
- [x] AVATAR-09 File button opens a file chooser titled for selecting an avatar, without a file type filter; cancel changes nothing
- [x] AVATAR-10 Choosing a file: shows its display name, sets it as the avatar image (cropped to the circle) and enables the trash button
- [~] AVATAR-11 Choosing a file that is not a readable image: the name is still shown and the trash button enabled, the avatar falls back to initials/icon, the error only goes to the log → a toast also says that the file is not a picture
- [x] AVATAR-12 Flat trash icon button in the "File" row, disabled by default: removes the image, resets the name to "(None)" and disables itself
- [x] AVATAR-13 Spin row "Size": 24–320, default 128, step 8, page step 8, numbers only; resizes the avatar live
- [x] AVATAR-14 Row "Export to File", flat save icon button: opens a save dialog titled for saving the avatar and writes a PNG of the avatar as shown, at the screen's scale factor
- [x] AVATAR-15 Contacts list (GtkListBox, boxed, no selection): 30 rows with a 40 px avatar with initials (12 px margins above/below) and a random name
- [x] AVATAR-16 Random names are made from 22 first names and 15 last names, regenerated on each page entry; duplicates possible

## Alert Dialog
- [x] ALERT-01 Header bar without title; standard status page: dialog icon, title "Alert Dialog", description as an adaptive alert dialog
- [x] ALERT-02 Pill button "Alert Dialog" opens the alert (AdwAlertDialog)
- [x] ALERT-03 Alert: heading asks whether to save changes; body warns that unsaved changes in the open document would be lost
- [~] ALERT-04 Three responses in order: "Cancel" (default style), "Discard" (destructive), "Save" (suggested); each has a mnemonic → macOS orders the buttons; Command-D discards, no mnemonics
- [x] ALERT-05 "Save" is the default response: Return triggers it
- [x] ALERT-06 Escape or any other way of closing returns the "cancel" response
- [x] ALERT-07 Buttons sit in a row when they fit and stack vertically when the space is too narrow **[lib]**
- [x] ALERT-08 After closing, a toast shows the response ID: "cancel", "discard" or "save"
- [x] ALERT-09 A new response toast first dismisses the previous response toast, so they do not queue

## About Dialog
- [x] ABOUT-01 Header bar without title; standard status page: about icon, title "About Dialog", short description
- [~] ABOUT-02 Pill button "Run Demo" opens an about dialog for a fictional font app (AdwAboutDialog) → native sheet
- [x] ABOUT-03 Main view: app icon (sample app), app name "Typeset", developer "Angela Avery", version "1.2.3" as a button
- [x] ABOUT-04 Version button copies the version number **[lib]**
- [x] ABOUT-05 "What's New" page: release notes headed for version 1.2.0 (not 1.2.3): intro line and 5 bullets: font export, better monospace support (inline code style), italic preview (inline emphasis), bug fixes/performance, translations
- [x] ABOUT-06 "Details" page: comment that the app does not exist and is example content; website link; "Documentation" link to the about dialog's API docs
- [~] ABOUT-07 "Support Questions" and "Report an Issue" rows open their URLs; all sample URLs are https://example.org → a click shows a toast with the address instead of opening it
- [x] ABOUT-08 "Credits" page: developer with e-mail link, a design team as artists, a custom section thanking the developer's cat, translator credits only when translated
- [x] ABOUT-09 "Legal" page: 2022 copyright line and LGPL 2.1 licence text/link, plus section "Fonts" with custom licence text that contains an inline link
- [x] ABOUT-10 "Other apps" section: one entry, Adwaita Demo, with icon, name and one-line summary
- [x] ABOUT-11 **[lib]** Subpages push inside the dialog with back button; there is no troubleshooting page, because no debug info is set

## Clamp
- [x] CLAMP-01 Header bar without title; standard status page: clamp icon, title "Clamp", description that the page grows smoothly up to a maximum width
- [x] CLAMP-02 The settings list itself is the clamped widget (AdwClamp): changing the values resizes this list live
- [x] CLAMP-03 Spin row "Maximum Width": 0–10000, default 400, step 10, page step 100
- [x] CLAMP-04 Spin row "Tightening Threshold": 0–10000, default 300, step 10, page step 100; below it the list takes the full width, above it grows ever slower up to the maximum
- [~] CLAMP-05 Combo row "Unit": "px", "pt", "sp" (default "sp"); applies to both values; 1 pt = 1/72 inch at the text DPI (96 at normal text size, so 1 pt ≈ 1.33 px), sp and pt follow the text scale → points, pixels and scaled points; macOS apps have no text scale
- [x] CLAMP-06 The three controls are independent; the threshold may be larger than the maximum

## Wrap Box
- [x] WRAP-01 Header bar without title; standard status page: wrap icon, title "Wrap Box", description about a box that wraps into several lines
- [~] WRAP-02 Tag flow (AdwWrapBox) in a clamp **[lib]** 600 wide: 6 px between tags and 6 px between lines, aligned to the start; it reflows on resize → shared page width of 640 pt
- [x] WRAP-03 Starts with 10 tags: the first 10 words of a title-cased lorem-ipsum text ("Lorem", "Ipsum", "Dolor", …)
- [x] WRAP-04 Tag: rounded capsule, background is the text colour at 10%, label with 12 px start padding, then a small flat circular close button (3 px margin, 6 px padding)
- [x] WRAP-05 A label too long for the line is ellipsised at its end
- [x] WRAP-06 Close button removes only its tag; the others reflow
- [x] WRAP-07 Flat circular plus button is always the last item in the flow; adds the next word of the text as a tag just before itself
- [x] WRAP-08 The word list has 79 words (some repeat) and starts again from the first after the last; removing tags does not move the counter back

## Multi-Layout View
- [x] MULTI-01 Header bar without title; standard status page: layout icon, title "Multi-Layout View", description about switching between layouts
- [x] MULTI-02 Pill button "Run the Demo" opens the demo dialog
- [~] MULTI-03 Dialog: content 800 × 600, minimum 360 × 200, no title → own window, 800 × 640
- [~] MULTI-04 Two shared children used by both layouts: large-title labels "Sidebar" and "Content" (AdwMultiLayoutView with AdwLayoutSlot) → each pane also has a text field to show its kept state
- [~] MULTI-05 Wide layout (default): sidebar pane next to content pane, each with its own header bar without title (AdwOverlaySplitView) → glass sidebar over one window; no header bar per pane
- [~] MULTI-06 Narrow layout: one header bar, "Content" in the middle, "Sidebar" as a raised bottom bar at least 100 px high → glass panel of 120 pt at the bottom
- [x] MULTI-07 Breakpoint: dialog width ≤ 500 sp switches to the narrow layout, wider goes back
- [x] MULTI-08 The same child widgets are moved between layouts, not recreated, so their state is kept

## Style Classes
### Page
- [x] STYLES-01 Header bar without title; standard status page: style icon, title "Style Classes", description about the available widget styles
- [x] STYLES-02 Pill button "Run the Demo" opens the style dialog
### Style dialog
- [~] STYLES-03 Dialog: title "Style Classes", content width 800, minimum 360 × 150, one scrolling preferences page → own window, 800 × 640
- [~] STYLES-04 Page description: hover over widgets to see the exact style class names; every styled sample has a tooltip with its class name(s) → tooltips name SwiftUI modifiers, because macOS has no style classes
- [x] STYLES-05 Breakpoint: dialog width ≤ 550 sp turns the first button box, both entry boxes, the toggle group box and the label columns from horizontal to vertical (label column spacing 18 → 12)
- [x] STYLES-06 Samples have no action unless stated below
### Group "Buttons"
- [~] STYLES-07 Description: flat, suggested and destructive can be combined with pill or circular; opaque is for custom-coloured buttons → describes style, shape, size, role and tint
- [~] STYLES-08 Four equal-width buttons, 6 px apart: "Regular" (no tooltip), "Flat" (`flat`), "Suggested" (`suggested-action`), "Destructive" (`destructive-action`); in the narrow layout they form 2 rows of 2 → native button styles
- [x] STYLES-09 Second line, 12 px below, three centred clusters
- [~] STYLES-10 Cluster 1: circular button with a plus icon (`circular`; **[quirk]** its tooltip says `pill`) and circular button with letter "A" (`circular`) → circular shape; the wrong tooltip is fixed
- [x] STYLES-11 Cluster 2: "Pill Button" (`pill`)
- [~] STYLES-12 Cluster 3: previous and next icon buttons in on-screen-display style (`osd`: dark translucent) → glass buttons on a coloured backdrop
### Group "Entries"
- [~] STYLES-13 Four text fields in a 2 × 2 arrangement, prefilled, placeholder same as the text, copy icon at the end (no action): Regular, Success (`success`), Warning (`warning`), Error (`error`) (GtkEntry) → colour on text and border, built here
### Group "Toggle Groups"
- [~] STYLES-14 Description: flat, round and osd can be combined → describes the native choices
- [~] STYLES-15 Three equal-width groups of two toggles, first active: "Flat" (`flat`), "Round" (`round`), "OSD" (`osd`) → accessory bar, capsule and glass versions
### Group "Linked Controls"
- [~] STYLES-16 Description: linked boxes visually join related buttons and entries → describes shared shapes and the plain field style
- [~] STYLES-17 Horizontal linked pair of exclusive icon toggle buttons: grid (default) and list (`linked`) → native segmented picker
- [~] STYLES-18 Horizontal linked: two expanding entries with placeholder "Entry" and a button "Button" (`linked`) → built from plain fields in one shape
- [~] STYLES-19 Vertical linked: three icon buttons for cut, copy, paste (`linked`) → built from borderless buttons in one shape
- [~] STYLES-20 Vertical linked, expanding: three entries with placeholders "Street", "City", "Province" (`linked`) → built from plain fields in one shape
### Group "Labels"
- [x] STYLES-21 Two columns, 18 px apart, labels 12 px apart, start-aligned
- [~] STYLES-22 Column 1 headings: "Title 1" to "Title 4" (`title-1` … `title-4`), decreasing size → native title fonts
- [~] STYLES-23 Column 1 text styles: "Monospace" (`monospace`), "Numeric" with ten digits (`numeric`: tabular digits) → native font modifiers
- [~] STYLES-24 Column 1 colours: "Accent" (`accent`), "Success" (`success`), "Warning" (`warning`), "Error" (`error`) → tint and system colours
- [~] STYLES-25 Column 2, wrapping at about 25 characters: document paragraph for main content (`document`), "Heading" (`heading`), body paragraph for UI descriptions (`body`), "Caption Heading" (`caption-heading`), caption paragraph (`caption`), dimmed paragraph for secondary text (`dimmed`) → native text styles; column 220 pt wide
### Group "Cards and Boxed Lists"
- [~] STYLES-26 Description: boxed-list is for list boxes, card for other containers and buttons; activatable adds hover and press styles → describes group boxes and form sections
- [~] STYLES-27 Three equal cards, 100 px high, 12 px apart: "Card" (`card`), "Card (Activatable)" (`card, activatable`, focusable, hover/press style), "Card (Button)" (`card`, a real button) → group boxes and a bordered button
- [~] STYLES-28 Boxed list below (`boxed-list`, no selection): "Row" and "Row (Activatable)", the second with hover/press feedback → rows of a grouped form
### Group "App Icons"
- [~] STYLES-29 Description: icon shadow keeps app icons legible; the low-resolution variant is for 32 px and smaller → macOS picks the small icon drawing itself
- [x] STYLES-30 One sample app icon at 128, 64 (`icon-dropshadow`) and 32 px (`lowres-icon`), bottom-aligned, with the size number under each
### Group "Check Buttons"
- [~] STYLES-31 Description: selection-mode makes check buttons large and round → describes round check marks
- [~] STYLES-32 Two pairs, each one checked and one unchecked, with a caption below: "Regular" and "Selection Mode" (`selection-mode`); all can be toggled → native check boxes, and a custom round style
### Group "Toolbars"
- [~] STYLES-33 Description: toolbar gives header-bar spacing and flat buttons; osd suits floating media controls; raised gives a button its normal look back → describes accessory bar, glass and bordered styles
- [~] STYLES-34 Toolbar 1 (`toolbar`) in a frame with 15 px corners, 12 px below it: menu button "Open", new-tab button, flexible space, undo, redo, fixed space, "more" menu button → accessory bar buttons in a frame
- [x] STYLES-35 Both menus of toolbar 1 hold "Item 1", "Item 2", "Item 3"; enabled, but do nothing
- [~] STYLES-36 Toolbar 2 (`toolbar, osd`): previous, pause, next buttons, expanding slider 0–100 with default 50, volume button that opens a volume slider and has 4 icon levels (muted, low, medium, high) → glass bar; the volume slider is in a popover
### Group "Backgrounds"
- [~] STYLES-37 Description: these classes give any widget that background and text colour → describes native backgrounds
- [~] STYLES-38 Three equal areas, 100 px high, without gaps: "Background" (`background`), "View" (`view`), "OSD" (`osd`) → window, content and dark material backgrounds
### Group "Misc"
- [~] STYLES-39 Row "Status Pages" with chevron opens the status pages dialog on top of this one → own window
- [~] STYLES-40 Row "Sidebar" with chevron opens the sidebar dialog on top of this one → own window
- [~] STYLES-41 Switch row "Development Window", subtitle names the `devel` class: gives the whole main window the striped development header style; stays active after the dialog closes and shows the right state when reopened → striped bar under the main window's toolbar
- [~] STYLES-42 Switch row "OSD Progress Bar", subtitle names the `osd` class on progress bars; off by default → named Progress Bar Over Content, no class name
- [~] STYLES-43 With "OSD Progress Bar" on: a thin progress bar at 50% floats over the top edge of the dialog content (tooltip `osd`) → native progress bar with a SwiftUI tooltip
- [x] STYLES-44 Both switches are bound both ways with their actions; the progress state is lost when the dialog closes
### Status pages dialog
- [~] STYLES-45 Dialog: title "Status Pages", content 640 × 480, minimum 360 × 200, raised header bar over a split view (AdwOverlaySplitView) → own window with a native split view
- [~] STYLES-46 Sidebar: compact status page (`compact`: smaller icon and title): welcome icon, title "Compact", description naming the class, pill button "Button" (no action) → built from smaller native text styles
- [~] STYLES-47 Content: regular status page: welcome icon, title "Regular", description, pill button "Button" (no action) → native ContentUnavailableView
- [~] STYLES-48 Header toggle button (sidebar icon), bound both ways with the sidebar's visibility, active by default; **[quirk]** a breakpoint sets it visible in narrow width, but it is always visible anyway → toolbar toggle; no forced reset in narrow width
- [x] STYLES-49 Breakpoint: dialog width ≤ 450 sp collapses, sidebar floats over the content
### Sidebar dialog
- [~] STYLES-50 Dialog: title "Sidebar", content 720 × 480, minimum 360 × 240 (AdwNavigationSplitView); sidebar width 140–240 sp → own window, 720 × 480
- [~] STYLES-51 Sidebar: header bar without title; scrolling list "Item 1" … "Item 5" (`navigation-sidebar`), exactly one selected (GtkListBox, browse) → native sidebar list style
- [~] STYLES-52 Content: header bar and status page titled "Sidebar", description naming the class and the list widgets it applies to; it does not depend on the selected item → text names listStyle(.sidebar)
- [x] STYLES-53 Breakpoint: dialog width ≤ 400 sp collapses to one pane and turns off row selection
- [x] STYLES-54 Activating a row when collapsed opens the content pane, with a back button

## Animations
### Layout
- [~] ANIM-01 Header bar without title; page scrolls vertically only, content vertically centred, 36 px vertical and 12 px side margins → grouped form that starts at the top
- [x] ANIM-02 Sample: green 30 × 30 px circle (vertical gradient from light to dark green) in a lane at most 400 px wide
- [x] ANIM-03 Sample position: animation value 0 = lane start, 0.5 = centre, 1 = lane end; values outside 0–1 (elastic, back, spring) move it past the ends without clipping
- [~] ANIM-04 Large title "Animations" and a description about simple transitions below the sample → title and description stand above the sample
- [x] ANIM-05 Playback buttons in a row, 18 px apart, 30 px above and below; order is always left-to-right, also in right-to-left languages
- [~] ANIM-06 Mode switcher "Timed" (default) / "Spring" (AdwInlineViewSwitcher), equal-width segments, at least 250 px, 32 px above the settings list → native segmented picker, 250 pt wide
- [~] ANIM-07 Settings list: maximum width 400 (tightening from 300); changes with a cross-fade and follows the height of the current mode → shared page width of 640 pt; form rows change with animation
### Playback
- [~] ANIM-08 Each mode has its own animation from 0 to 1, with states idle, playing, paused, finished; the page starts idle → one player for both modes, reset on a mode change
- [x] ANIM-09 Play/pause button (48 × 48, circular, suggested): idle or finished → play from the start; paused → resume; playing → pause; icon is pause while playing and play otherwise
- [~] ANIM-10 Reset button (skip-back icon, flat circular): stops both animations and puts the sample at the start; enabled when either animation is not idle → one shared player
- [~] ANIM-11 Skip button (skip-forward icon, flat circular): jumps both animations to their end value and finished state; enabled only when neither animation is finished → one shared player
- [~] ANIM-12 **[quirk]** After Skip both are finished, so when playing again the other animation is still finished and Skip stays disabled until Reset → quirk fixed: one shared player
- [x] ANIM-13 Switching mode resets both animations
- [x] ANIM-14 Changing settings does not start playback; new values apply to a running or the next animation
- [x] ANIM-15 Animations ignore the system "reduce animations" setting
- [~] ANIM-16 **[lib]** Leaving the page while playing finishes the animation → leaving the page discards the animation
### Timed settings (AdwTimedAnimation)
- [x] ANIM-17 Combo row "Easing": 35 options, default "Ease-in-out (Cubic)"
- [x] ANIM-18 Easing order: Linear; then In, Out, In-out for each of Quadratic, Cubic, Quartic, Quintic, Sine, Exponential, Circular, Elastic, Back, Bounce (labels like "Ease-in (Quadratic)"); then Ease, Ease-in, Ease-out, Ease-in-out
- [x] ANIM-19 **[lib]** Last four are CSS cubic Béziers: Ease (0.25, 0.1, 0.25, 1), Ease-in (0.42, 0, 1, 1), Ease-out (0, 0, 0.58, 1), Ease-in-out (0.42, 0, 0.58, 1)
- [x] ANIM-20 **[lib]** The other 31 are the standard Penner curves: Back overshoot 1.70158 (× 1.525 for in-out), Elastic period 0.3, Bounce factor 7.5625
- [x] ANIM-21 Spin row "Duration": 100–4000 ms, default 500, step 50, page step 100, numbers only
- [x] ANIM-22 Spin row "Repeat Count": 0–10, default 1, step 1, page step 1; 0 = repeats forever
- [x] ANIM-23 Switch row "Reverse", off by default: plays from end to start
- [x] ANIM-24 Switch row "Alternate", off by default: every second repetition runs in the opposite direction
- [x] ANIM-25 End position: the value reached by the last repetition; Reverse without Alternate ends at the lane start
### Spring settings (AdwSpringAnimation)
- [x] ANIM-26 Spring model: damped harmonic oscillator m·x″ + b·x′ + k·x = 0 from 0 to 1, with underdamped, critically damped and overdamped cases; no fixed duration
- [x] ANIM-27 Spin row "Initial Velocity": −1000 to 1000, default 0, step 1, page step 10
- [x] ANIM-28 Spin row "Damping": 0–1000, default 10, step 1, page step 10
- [~] ANIM-29 **[quirk]** A Damping change alone does not reach the animation; it is applied with the next change of Mass or Stiffness (the row has no change handler). Recommended: apply it at once → quirk fixed: applied at once
- [x] ANIM-30 Spin row "Mass": 0–100, default 1, step 1, page step 10; applied at once
- [x] ANIM-31 Spin row "Stiffness": 0–1000, default 100, step 1, page step 10; applied at once
- [~] ANIM-32 **[quirk]** Mass 0 is allowed by the row but is not physically valid; guard against division by zero → guarded: the mass is at least 0.001
- [x] ANIM-33 Spin row "Epsilon": 0.0001–0.01, default 0.001, step 0.001, page step 0.001, 5 decimals; precision at which the spring counts as settled
- [x] ANIM-34 Switch row "Clamp", off by default: on = stops at the first arrival at the end value, without overshoot
- [x] ANIM-35 **[lib]** Damping 0 has infinite duration, with Clamp on or off: it runs until paused, reset or skipped

import SwiftUI

/// Every page of the app, in sidebar order. The raw value is also the `-page` launch argument.
enum DemoPage: String, CaseIterable, Identifiable {
    case welcome
    case navigationView, splitViews, viewSwitcher, tabView, bottomSheet, carousel
    case boxedLists, toggleGroups, buttons
    case banner, toasts, spinner, avatar
    case alertDialog, aboutDialog
    case clamp, wrapBox, multiLayout
    case styleClasses, animations
    case livingGradient, lightTable, foilCard, ditheredGlobe
    case fluidInk, dust, stickerPeel, particleLife, liquidSwipe
    case textFlow, flapBoard, magneticType
    case messages

    struct Group: Identifiable {
        let title: String?
        let pages: [DemoPage]
        var id: String? { title }
    }

    static let groups = [
        Group(title: nil, pages: [.welcome]),
        Group(title: "Navigation", pages: [.navigationView, .splitViews, .viewSwitcher, .tabView, .bottomSheet, .carousel]),
        Group(title: "Controls", pages: [.boxedLists, .toggleGroups, .buttons]),
        Group(title: "Display", pages: [.banner, .toasts, .spinner, .avatar]),
        Group(title: "Dialogs", pages: [.alertDialog, .aboutDialog]),
        Group(title: "Layout", pages: [.clamp, .wrapBox, .multiLayout]),
        Group(title: "Miscellaneous", pages: [.styleClasses, .animations]),
        Group(title: "Color and Light", pages: [.livingGradient, .lightTable, .foilCard, .ditheredGlobe]),
        Group(title: "Matter", pages: [.fluidInk, .dust, .stickerPeel, .particleLife, .liquidSwipe]),
        Group(title: "Type", pages: [.textFlow, .flapBoard, .magneticType]),
        Group(title: "Mini Apps", pages: [.messages]),
    ]

    /// Groups whose pages match the search text; empty groups are left out.
    static func groups(matching search: String) -> [Group] {
        let search = search.trimmingCharacters(in: .whitespaces)
        guard !search.isEmpty else { return groups }
        return groups.compactMap { group in
            let pages = group.pages.filter { $0.title.localizedStandardContains(search) }
            return pages.isEmpty ? nil : Group(title: group.title, pages: pages)
        }
    }

    var id: Self { self }

    var title: String {
        switch self {
        case .welcome: "Welcome"
        case .navigationView: "Navigation View"
        case .splitViews: "Split Views"
        case .viewSwitcher: "View Switcher"
        case .tabView: "Tab View"
        case .bottomSheet: "Bottom Sheet"
        case .carousel: "Carousel"
        case .boxedLists: "Boxed Lists"
        case .toggleGroups: "Toggle Groups"
        case .buttons: "Buttons"
        case .banner: "Banner"
        case .toasts: "Toasts"
        case .spinner: "Spinner"
        case .avatar: "Avatar"
        case .alertDialog: "Alert Dialog"
        case .aboutDialog: "About Dialog"
        case .clamp: "Clamp"
        case .wrapBox: "Wrap Box"
        case .multiLayout: "Multi-Layout View"
        case .styleClasses: "Style Classes"
        case .animations: "Animations"
        case .livingGradient: "Living Gradient"
        case .lightTable: "Light Table"
        case .foilCard: "Foil Card"
        case .ditheredGlobe: "Dithered Globe"
        case .fluidInk: "Fluid Ink"
        case .dust: "Dust"
        case .stickerPeel: "Sticker Peel"
        case .particleLife: "Particle Life"
        case .liquidSwipe: "Liquid Swipe"
        case .textFlow: "Text Flow"
        case .flapBoard: "Flap Board"
        case .magneticType: "Magnetic Type"
        case .messages: "Messages"
        }
    }

    var symbol: String {
        switch self {
        case .welcome: "hand.wave"
        case .navigationView: "rectangle.stack"
        case .splitViews: "sidebar.left"
        case .viewSwitcher: "rectangle.topthird.inset.filled"
        case .tabView: "macwindow.on.rectangle"
        case .bottomSheet: "rectangle.bottomhalf.inset.filled"
        case .carousel: "rectangle.split.3x1"
        case .boxedLists: "list.bullet.rectangle"
        case .toggleGroups: "switch.2"
        case .buttons: "button.horizontal"
        case .banner: "flag"
        case .toasts: "bubble.middle.bottom"
        case .spinner: "progress.indicator"
        case .avatar: "person.crop.circle"
        case .alertDialog: "exclamationmark.bubble"
        case .aboutDialog: "info.circle"
        case .clamp: "arrow.right.and.line.vertical.and.arrow.left"
        case .wrapBox: "text.word.spacing"
        case .multiLayout: "rectangle.3.group"
        case .styleClasses: "paintpalette"
        case .animations: "point.topleft.down.to.point.bottomright.curvepath"
        case .livingGradient: "circle.hexagongrid"
        case .lightTable: "light.beacon.max"
        case .foilCard: "sparkles.rectangle.stack"
        case .ditheredGlobe: "circle.dotted.circle"
        case .fluidInk: "drop"
        case .dust: "aqi.medium"
        case .stickerPeel: "seal"
        case .particleLife: "atom"
        case .liquidSwipe: "water.waves"
        case .textFlow: "text.justify.left"
        case .flapBoard: "airplane.departure"
        case .magneticType: "textformat.size"
        case .messages: "bubble.left.and.bubble.right"
        }
    }

    var summary: String {
        switch self {
        case .welcome: "A tour of the native elements macOS gives to a Swift app."
        case .navigationView: "Pages that push and pop on a stack."
        case .splitViews: "A sidebar or an inspector next to the content."
        case .viewSwitcher: "A few views of the same window, one click apart."
        case .tabView: "Documents in the tabs of a window."
        case .bottomSheet: "A panel that slides up over the content."
        case .carousel: "Pages you swipe through."
        case .boxedLists: "Grouped rows for settings and details."
        case .toggleGroups: "One choice out of a few, side by side."
        case .buttons: "Buttons that open a menu or carry an icon and a label."
        case .banner: "A message that stays at the top while it matters."
        case .toasts: "Short messages that leave by themselves."
        case .spinner: "Work of unknown length is under way."
        case .avatar: "A picture for a person, or their initials."
        case .alertDialog: "A question that has to be answered now."
        case .aboutDialog: "Who made the app, and what is in it."
        case .clamp: "Content that grows with the window, up to a limit."
        case .wrapBox: "Items that continue on the next line."
        case .multiLayout: "The same views, arranged in two ways."
        case .styleClasses: "The styles controls and text can take."
        case .animations: "Curves and springs, with their parameters."
        case .livingGradient: "A mesh of colours that leans towards the pointer."
        case .lightTable: "Paint with light, and every wall casts a soft shadow."
        case .foilCard: "A trading card whose foil changes as you tilt it."
        case .ditheredGlobe: "A world in one bit, black or white and nothing else."
        case .fluidInk: "Ink that swirls in water where you drag."
        case .dust: "Delete a message and watch it blow away."
        case .stickerPeel: "Peel a sticker off by its edge and put it elsewhere."
        case .particleLife: "Coloured dots with likes and dislikes that start to look alive."
        case .liquidSwipe: "Pages that pour over each other as you pull."
        case .textFlow: "A page of text that makes room for whatever moves through it."
        case .flapBoard: "The clattering board of an old station."
        case .magneticType: "Letters that grow bold as the pointer comes near."
        case .messages: "A conversation in which every bubble has a way to arrive."
        }
    }

    @ViewBuilder var content: some View {
        switch self {
        case .welcome: WelcomePage()
        case .navigationView: NavigationViewPage()
        case .splitViews: SplitViewsPage()
        case .viewSwitcher: ViewSwitcherPage()
        case .tabView: TabViewPage()
        case .bottomSheet: BottomSheetPage()
        case .carousel: CarouselPage()
        case .boxedLists: BoxedListsPage()
        case .toggleGroups: ToggleGroupsPage()
        case .buttons: ButtonsPage()
        case .banner: BannerPage()
        case .toasts: ToastsPage()
        case .spinner: SpinnerPage()
        case .avatar: AvatarPage()
        case .alertDialog: AlertDialogPage()
        case .aboutDialog: AboutDialogPage()
        case .clamp: ClampPage()
        case .wrapBox: WrapBoxPage()
        case .multiLayout: MultiLayoutPage()
        case .styleClasses: StyleClassesPage()
        case .animations: AnimationsPage()
        case .livingGradient: LivingGradientPage()
        case .lightTable: LightTablePage()
        case .foilCard: FoilCardPage()
        case .ditheredGlobe: DitheredGlobePage()
        case .fluidInk: FluidInkPage()
        case .dust: DustPage()
        case .stickerPeel: StickerPeelPage()
        case .particleLife: ParticleLifePage()
        case .liquidSwipe: LiquidSwipePage()
        case .textFlow: TextFlowPage()
        case .flapBoard: FlapBoardPage()
        case .magneticType: MagneticTypePage()
        case .messages: MessagesPage()
        }
    }
}

/// Demos that need a window of their own. Open one with `openWindow(value:)`.
enum DemoWindow: String, Codable {
    case navigationView, navigationSplit, overlaySplit, viewSwitcher, multiLayout, styleClasses, messages

    var size: CGSize {
        switch self {
        case .navigationView: CGSize(width: 480, height: 420)
        case .navigationSplit, .overlaySplit, .viewSwitcher: CGSize(width: 680, height: 480)
        case .multiLayout, .styleClasses: CGSize(width: 800, height: 640)
        case .messages: CGSize(width: 900, height: 640)
        }
    }

    @ViewBuilder var content: some View {
        switch self {
        case .navigationView: NavigationViewDemo()
        case .navigationSplit: NavigationSplitDemo()
        case .overlaySplit: OverlaySplitDemo()
        case .viewSwitcher: ViewSwitcherDemo()
        case .multiLayout: MultiLayoutDemo()
        case .styleClasses: StyleClassesDemo()
        case .messages: MessagesDemo()
        }
    }
}

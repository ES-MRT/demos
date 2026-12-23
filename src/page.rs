use bk::prelude::*;

use crate::layout::Study;
use crate::{ideas, pages};

/// Every page of the app, in sidebar order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Welcome,
    NavigationView,
    SplitViews,
    ViewSwitcher,
    TabView,
    BottomSheet,
    Carousel,
    BoxedLists,
    ToggleGroups,
    Buttons,
    Banner,
    Toasts,
    Spinner,
    Avatar,
    AlertDialog,
    AboutDialog,
    Clamp,
    WrapBox,
    MultiLayout,
    StyleClasses,
    Animations,
    LivingGradient,
    LightTable,
    FoilCard,
    DitheredGlobe,
    FluidInk,
    Dust,
    StickerPeel,
    ParticleLife,
    LiquidSwipe,
    TextFlow,
    FlapBoard,
    MagneticType,
    Messages,
}

pub struct Group {
    pub title: Option<&'static str>,
    pub pages: &'static [Page],
}

pub const GROUPS: [Group; 11] = [
    Group {
        title: None,
        pages: &[Page::Welcome],
    },
    Group {
        title: Some("Navigation"),
        pages: &[
            Page::NavigationView,
            Page::SplitViews,
            Page::ViewSwitcher,
            Page::TabView,
            Page::BottomSheet,
            Page::Carousel,
        ],
    },
    Group {
        title: Some("Controls"),
        pages: &[Page::BoxedLists, Page::ToggleGroups, Page::Buttons],
    },
    Group {
        title: Some("Display"),
        pages: &[Page::Banner, Page::Toasts, Page::Spinner, Page::Avatar],
    },
    Group {
        title: Some("Dialogs"),
        pages: &[Page::AlertDialog, Page::AboutDialog],
    },
    Group {
        title: Some("Layout"),
        pages: &[Page::Clamp, Page::WrapBox, Page::MultiLayout],
    },
    Group {
        title: Some("Miscellaneous"),
        pages: &[Page::StyleClasses, Page::Animations],
    },
    Group {
        title: Some("Color and Light"),
        pages: &[
            Page::LivingGradient,
            Page::LightTable,
            Page::FoilCard,
            Page::DitheredGlobe,
        ],
    },
    Group {
        title: Some("Matter"),
        pages: &[
            Page::FluidInk,
            Page::Dust,
            Page::StickerPeel,
            Page::ParticleLife,
            Page::LiquidSwipe,
        ],
    },
    Group {
        title: Some("Type"),
        pages: &[Page::TextFlow, Page::FlapBoard, Page::MagneticType],
    },
    Group {
        title: Some("Mini Apps"),
        pages: &[Page::Messages],
    },
];

impl Page {
    /// The page whose `-page` launch argument is `name`, as the Swift demo spells it.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "welcome" => Self::Welcome,
            "navigationView" => Self::NavigationView,
            "splitViews" => Self::SplitViews,
            "viewSwitcher" => Self::ViewSwitcher,
            "tabView" => Self::TabView,
            "bottomSheet" => Self::BottomSheet,
            "carousel" => Self::Carousel,
            "boxedLists" => Self::BoxedLists,
            "toggleGroups" => Self::ToggleGroups,
            "buttons" => Self::Buttons,
            "banner" => Self::Banner,
            "toasts" => Self::Toasts,
            "spinner" => Self::Spinner,
            "avatar" => Self::Avatar,
            "alertDialog" => Self::AlertDialog,
            "aboutDialog" => Self::AboutDialog,
            "clamp" => Self::Clamp,
            "wrapBox" => Self::WrapBox,
            "multiLayout" => Self::MultiLayout,
            "styleClasses" => Self::StyleClasses,
            "animations" => Self::Animations,
            "livingGradient" => Self::LivingGradient,
            "lightTable" => Self::LightTable,
            "foilCard" => Self::FoilCard,
            "ditheredGlobe" => Self::DitheredGlobe,
            "fluidInk" => Self::FluidInk,
            "dust" => Self::Dust,
            "stickerPeel" => Self::StickerPeel,
            "particleLife" => Self::ParticleLife,
            "liquidSwipe" => Self::LiquidSwipe,
            "textFlow" => Self::TextFlow,
            "flapBoard" => Self::FlapBoard,
            "magneticType" => Self::MagneticType,
            "messages" => Self::Messages,
            _ => return None,
        })
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Welcome => "Welcome",
            Self::NavigationView => "Navigation View",
            Self::SplitViews => "Split Views",
            Self::ViewSwitcher => "View Switcher",
            Self::TabView => "Tab View",
            Self::BottomSheet => "Bottom Sheet",
            Self::Carousel => "Carousel",
            Self::BoxedLists => "Boxed Lists",
            Self::ToggleGroups => "Toggle Groups",
            Self::Buttons => "Buttons",
            Self::Banner => "Banner",
            Self::Toasts => "Toasts",
            Self::Spinner => "Spinner",
            Self::Avatar => "Avatar",
            Self::AlertDialog => "Alert Dialog",
            Self::AboutDialog => "About Dialog",
            Self::Clamp => "Clamp",
            Self::WrapBox => "Wrap Box",
            Self::MultiLayout => "Multi-Layout View",
            Self::StyleClasses => "Style Classes",
            Self::Animations => "Animations",
            Self::LivingGradient => "Living Gradient",
            Self::LightTable => "Light Table",
            Self::FoilCard => "Foil Card",
            Self::DitheredGlobe => "Dithered Globe",
            Self::FluidInk => "Fluid Ink",
            Self::Dust => "Dust",
            Self::StickerPeel => "Sticker Peel",
            Self::ParticleLife => "Particle Life",
            Self::LiquidSwipe => "Liquid Swipe",
            Self::TextFlow => "Text Flow",
            Self::FlapBoard => "Flap Board",
            Self::MagneticType => "Magnetic Type",
            Self::Messages => "Messages",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Welcome => "A tour of the native elements BarrierKit gives to a Rust app.",
            Self::NavigationView => "Pages that push and pop on a stack.",
            Self::SplitViews => "A sidebar or an inspector next to the content.",
            Self::ViewSwitcher => "A few views of the same window, one click apart.",
            Self::TabView => "Documents in the tabs of a window.",
            Self::BottomSheet => "A panel that slides up over the content.",
            Self::Carousel => "Pages you swipe through.",
            Self::BoxedLists => "Grouped rows for settings and details.",
            Self::ToggleGroups => "One choice out of a few, side by side.",
            Self::Buttons => "Buttons that open a menu or carry an icon and a label.",
            Self::Banner => "A message that stays at the top while it matters.",
            Self::Toasts => "Short messages that leave by themselves.",
            Self::Spinner => "Work of unknown length is under way.",
            Self::Avatar => "A picture for a person, or their initials.",
            Self::AlertDialog => "A question that has to be answered now.",
            Self::AboutDialog => "Who made the app, and what is in it.",
            Self::Clamp => "Content that grows with the window, up to a limit.",
            Self::WrapBox => "Items that continue on the next line.",
            Self::MultiLayout => "The same views, arranged in two ways.",
            Self::StyleClasses => "The styles controls and text can take.",
            Self::Animations => "Curves and springs, with their parameters.",
            Self::LivingGradient => "A mesh of colours that leans towards the pointer.",
            Self::LightTable => "Paint with light, and every wall casts a soft shadow.",
            Self::FoilCard => "A trading card whose foil changes as you tilt it.",
            Self::DitheredGlobe => "A world in one bit, black or white and nothing else.",
            Self::FluidInk => "Ink that swirls in water where you drag.",
            Self::Dust => "Delete a message and watch it blow away.",
            Self::StickerPeel => "Peel a sticker off by its edge and put it elsewhere.",
            Self::ParticleLife => "Coloured dots with likes and dislikes that start to look alive.",
            Self::LiquidSwipe => "Pages that pour over each other as you pull.",
            Self::TextFlow => "A page of text that makes room for whatever moves through it.",
            Self::FlapBoard => "The clattering board of an old station.",
            Self::MagneticType => "Letters that grow bold as the pointer comes near.",
            Self::Messages => "A conversation in which every bubble has a way to arrive.",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Welcome => "hand.wave",
            Self::NavigationView => "rectangle.stack",
            Self::SplitViews => "sidebar.left",
            Self::ViewSwitcher => "rectangle.topthird.inset.filled",
            Self::TabView => "macwindow.on.rectangle",
            Self::BottomSheet => "rectangle.bottomhalf.inset.filled",
            Self::Carousel => "rectangle.split.3x1",
            Self::BoxedLists => "list.bullet.rectangle",
            Self::ToggleGroups => "switch.2",
            Self::Buttons => "button.horizontal",
            Self::Banner => "flag",
            Self::Toasts => "bubble.middle.bottom",
            Self::Spinner => "progress.indicator",
            Self::Avatar => "person.crop.circle",
            Self::AlertDialog => "exclamationmark.bubble",
            Self::AboutDialog => "info.circle",
            Self::Clamp => "arrow.right.and.line.vertical.and.arrow.left",
            Self::WrapBox => "text.word.spacing",
            Self::MultiLayout => "rectangle.3.group",
            Self::StyleClasses => "paintpalette",
            Self::Animations => "point.topleft.down.to.point.bottomright.curvepath",
            Self::LivingGradient => "circle.hexagongrid",
            Self::LightTable => "light.beacon.max",
            Self::FoilCard => "sparkles.rectangle.stack",
            Self::DitheredGlobe => "circle.dotted.circle",
            Self::FluidInk => "drop",
            Self::Dust => "aqi.medium",
            Self::StickerPeel => "seal",
            Self::ParticleLife => "atom",
            Self::LiquidSwipe => "water.waves",
            Self::TextFlow => "text.justify.left",
            Self::FlapBoard => "airplane.departure",
            Self::MagneticType => "textformat.size",
            Self::Messages => "bubble.left.and.bubble.right",
        }
    }

    /// What the "How It Works" button shows; only the pages of ideas have it.
    pub fn study(self) -> Option<Study> {
        Some(match self {
            Self::LivingGradient => ideas::living_gradient::STUDY,
            Self::LightTable => ideas::light_table::STUDY,
            Self::FoilCard => ideas::foil_card::STUDY,
            Self::DitheredGlobe => ideas::dithered_globe::STUDY,
            Self::FluidInk => ideas::fluid_ink::STUDY,
            Self::Dust => ideas::dust::STUDY,
            Self::StickerPeel => ideas::sticker_peel::STUDY,
            Self::ParticleLife => ideas::particle_life::STUDY,
            Self::LiquidSwipe => ideas::liquid_swipe::STUDY,
            Self::TextFlow => ideas::text_flow::STUDY,
            Self::FlapBoard => ideas::flap_board::STUDY,
            Self::MagneticType => ideas::magnetic_type::STUDY,
            _ => return None,
        })
    }

    pub fn content(self) -> Element {
        match self {
            Self::Welcome => pages::welcome::WelcomePage.into_element(),
            Self::NavigationView => pages::navigation_view::NavigationViewPage.into_element(),
            Self::SplitViews => pages::split_views::SplitViewsPage.into_element(),
            Self::ViewSwitcher => pages::view_switcher::ViewSwitcherPage.into_element(),
            Self::TabView => pages::tab_view::TabViewPage.into_element(),
            Self::BottomSheet => pages::bottom_sheet::BottomSheetPage.into_element(),
            Self::Carousel => pages::carousel::CarouselPage.into_element(),
            Self::BoxedLists => pages::boxed_lists::BoxedListsPage.into_element(),
            Self::ToggleGroups => pages::toggle_groups::ToggleGroupsPage.into_element(),
            Self::Buttons => pages::buttons::ButtonsPage.into_element(),
            Self::Banner => pages::banner::BannerPage.into_element(),
            Self::Toasts => pages::toasts::ToastsPage.into_element(),
            Self::Spinner => pages::spinner::SpinnerPage.into_element(),
            Self::Avatar => pages::avatar::AvatarPage.into_element(),
            Self::AlertDialog => pages::alert_dialog::AlertDialogPage.into_element(),
            Self::AboutDialog => pages::about_dialog::AboutDialogPage.into_element(),
            Self::Clamp => pages::clamp::ClampPage.into_element(),
            Self::WrapBox => pages::wrap_box::WrapBoxPage.into_element(),
            Self::MultiLayout => pages::multi_layout::MultiLayoutPage.into_element(),
            Self::StyleClasses => pages::style_classes::StyleClassesPage.into_element(),
            Self::Animations => pages::animations::AnimationsPage.into_element(),
            Self::LivingGradient => ideas::living_gradient::LivingGradientPage.into_element(),
            Self::LightTable => ideas::light_table::LightTablePage.into_element(),
            Self::FoilCard => ideas::foil_card::FoilCardPage.into_element(),
            Self::DitheredGlobe => ideas::dithered_globe::DitheredGlobePage.into_element(),
            Self::FluidInk => ideas::fluid_ink::FluidInkPage.into_element(),
            Self::Dust => ideas::dust::DustPage.into_element(),
            Self::StickerPeel => ideas::sticker_peel::StickerPeelPage.into_element(),
            Self::ParticleLife => ideas::particle_life::ParticleLifePage.into_element(),
            Self::LiquidSwipe => ideas::liquid_swipe::LiquidSwipePage.into_element(),
            Self::TextFlow => ideas::text_flow::TextFlowPage.into_element(),
            Self::FlapBoard => ideas::flap_board::FlapBoardPage.into_element(),
            Self::MagneticType => ideas::magnetic_type::MagneticTypePage.into_element(),
            Self::Messages => pages::messages::MessagesPage.into_element(),
        }
    }
}

/// The demos that open in their own window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemoWindow {
    NavigationView,
    NavigationSplit,
    OverlaySplit,
    ViewSwitcher,
    MultiLayout,
    StyleClasses,
    Messages,
    /// The windows of the style demo carry a number, so that each click opens a new one.
    StatusPages(u32),
    SidebarStyle(u32),
}

impl DemoWindow {
    /// The window whose `-window` launch argument is `name`, as the Swift demo spells it.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "navigationView" => Self::NavigationView,
            "navigationSplit" => Self::NavigationSplit,
            "overlaySplit" => Self::OverlaySplit,
            "viewSwitcher" => Self::ViewSwitcher,
            "multiLayout" => Self::MultiLayout,
            "styleClasses" => Self::StyleClasses,
            "messages" => Self::Messages,
            // The Swift demo only opens these two from the style demo.
            "statusPages" => Self::StatusPages(0),
            "sidebarStyle" => Self::SidebarStyle(0),
            _ => return None,
        })
    }

    pub fn size(self) -> (u32, u32) {
        match self {
            Self::NavigationView => (480, 420),
            Self::NavigationSplit | Self::OverlaySplit | Self::ViewSwitcher => (680, 480),
            Self::MultiLayout | Self::StyleClasses => (800, 640),
            Self::Messages => (900, 640),
            Self::StatusPages(_) => (640, 480),
            Self::SidebarStyle(_) => (720, 480),
        }
    }

    pub fn content(self) -> Element {
        match self {
            Self::NavigationView => pages::navigation_view::NavigationViewDemo.into_element(),
            Self::NavigationSplit => pages::split_views::NavigationSplitDemo.into_element(),
            Self::OverlaySplit => pages::split_views::OverlaySplitDemo.into_element(),
            Self::ViewSwitcher => pages::view_switcher::ViewSwitcherDemo.into_element(),
            Self::MultiLayout => pages::multi_layout::MultiLayoutDemo.into_element(),
            Self::StyleClasses => pages::style_classes::StyleClassesDemo.into_element(),
            Self::Messages => crate::messages::MessagesDemo.into_element(),
            Self::StatusPages(_) => pages::style_windows::StatusPagesDemo.into_element(),
            Self::SidebarStyle(_) => pages::style_windows::SidebarStyleDemo.into_element(),
        }
    }
}

/// The groups with the pages whose title holds `search`; empty groups are left out.
pub fn matching(search: &str) -> Vec<(Option<&'static str>, Vec<Page>)> {
    let search = search.trim().to_lowercase();
    GROUPS
        .iter()
        .map(|group| {
            let pages = group.pages.iter().copied();
            let found = pages.filter(|page| page.title().to_lowercase().contains(&search));
            (group.title, found.collect::<Vec<_>>())
        })
        .filter(|(_, pages)| !pages.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_filters_pages_and_drops_empty_groups() {
        let found = matching(" view ").into_iter().flat_map(|(_, pages)| pages);
        assert_eq!(
            found.collect::<Vec<_>>(),
            [
                Page::NavigationView,
                Page::SplitViews,
                Page::ViewSwitcher,
                Page::TabView,
                Page::MultiLayout
            ]
        );
        assert!(matching("zzz").is_empty());
        assert_eq!(matching("").len(), GROUPS.len());
    }
}

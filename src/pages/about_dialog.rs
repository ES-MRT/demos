use bk::adornments::Link;
use bk::app::Shortcut;
use bk::file_dialog::FileDialog;
use bk::pasteboard::Pasteboard;
use bk::platform::WindowControls;
use bk::prelude::*;
use bk::views::feedback::Sheet;
use bk::views::navigation_stack::{NavigationPath, NavigationStack};
use torin::prelude::Gaps;

use super::split_views::window_page;
use crate::commands::use_commands;
use crate::controls::card;
use crate::debug_info;
use crate::grouped::{Scrolled, grouped_form, title_bar};
use crate::layout::{StatusPage, is_window_active, run_demo_button};
use crate::page::Page;
use crate::toasts::{Toasts, use_toasts};

const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 560.0;

/// Opens an About sheet of an app that does not exist, and the app's own About window.
#[derive(PartialEq)]
pub struct AboutDialogPage;

impl Component for AboutDialogPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        let mut shows_sample = use_state(|| false);
        let page = StatusPage::new(
            Page::AboutDialog,
            "NavigationStack, Form, Link, FileDialog",
        )
        .note(
            "The standard About panel of the kit shows an icon, a version and one text. This one adds pages for \
            news, credits and legal notes. The demo describes an app that does not exist.",
        )
        .child(run_demo_button("Run the Demo", move |_| {
            shows_sample.set(true)
        }))
        .child(Button::new("About BK-Demo").on_press(move |_| open.open("about")));
        rect()
            .expanded()
            .child(page)
            .maybe_child(shows_sample.read().then(|| {
                Sheet::new(AboutView {
                    info: AboutInfo::sample(),
                    on_done: Some(Callback::new(move |()| shows_sample.set(false))),
                })
                .style(|style| SheetStyle {
                    padding: 0.0,
                    ..style
                })
            }))
    }
}

/// The content of the app's own About window.
pub fn about_window() -> Element {
    use_commands();
    AboutView {
        info: AboutInfo::app(),
        on_done: None,
    }
    .into_element()
}

/// A title and its lines, in Markdown so that a line can end in a link.
type Block = (&'static str, &'static [&'static str]);

#[derive(Clone, Copy, PartialEq)]
struct WebLink {
    title: &'static str,
    symbol: &'static str,
    address: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
struct AboutInfo {
    name: &'static str,
    title: &'static str,
    maker: &'static str,
    version: &'static str,
    /// The app's own icon without one.
    symbol: Option<&'static str>,
    news_version: &'static str,
    news_intro: &'static str,
    news: &'static [&'static str],
    details: &'static str,
    detail_links: &'static [WebLink],
    credits: &'static [Block],
    legal: &'static [Block],
    has_debug_info: bool,
    shows_other_apps: bool,
}

const SUPPORT_LINKS: &[WebLink] = &[
    WebLink {
        title: "Support Questions",
        symbol: "questionmark.circle",
        address: "https://example.org",
    },
    WebLink {
        title: "Report an Issue",
        symbol: "ladybug",
        address: "https://example.org",
    },
];

impl AboutInfo {
    fn app() -> Self {
        let version = debug_info::version();
        Self {
            name: "BK-Demo",
            title: "About BK-Demo",
            maker: "Made with BarrierKit",
            version,
            symbol: None,
            news_version: version,
            news_intro: "The first version.",
            news: &[
                "One page for each of 21 topics",
                "A search field for the pages",
                "Light and dark looks",
            ],
            details: "A tour of the elements BarrierKit gives to a Rust app.",
            detail_links: &[
                WebLink {
                    title: "Website",
                    symbol: "globe",
                    address: "https://example.org",
                },
                WebLink {
                    title: "Documentation",
                    symbol: "book",
                    address: "https://github.com/ES-MRT/barrierkit",
                },
                WebLink {
                    title: "Forums",
                    symbol: "bubble.left.and.bubble.right",
                    address: "https://example.org/forums",
                },
            ],
            credits: &[("Code", &["Made with BarrierKit"])],
            legal: &[
                (
                    "Software",
                    &[
                        "This app is made with BarrierKit, which draws with Freya and Skia. Each has a license of its own.",
                    ],
                ),
                (
                    "Trademarks",
                    &["Swift, SwiftUI and macOS are trademarks of Apple Inc."],
                ),
            ],
            has_debug_info: true,
            shows_other_apps: false,
        }
    }

    fn sample() -> Self {
        Self {
            name: "Typeset",
            title: "About Typeset",
            maker: "Example Type Studio",
            version: "1.2.3",
            symbol: Some("textformat"),
            news_version: "1.2.0",
            news_intro: "This version makes it easier to compare fonts.",
            news: &[
                "Fonts can be exported",
                "Better support for `monospaced` fonts",
                "A preview in *italics*",
                "Fewer bugs and faster lists",
                "New translations",
            ],
            details: "Typeset does not exist. It is here to fill this window.",
            detail_links: &[
                WebLink {
                    title: "Website",
                    symbol: "globe",
                    address: "https://example.org",
                },
                WebLink {
                    title: "Documentation",
                    symbol: "book",
                    address: "https://github.com/ES-MRT/barrierkit",
                },
            ],
            credits: &[
                (
                    "Code",
                    &["[Example Type Studio](mailto:studio@example.org)"],
                ),
                ("Design", &["The Example Design Team"]),
                ("Thanks To", &["The studio cat"]),
            ],
            legal: &[
                (
                    "Typeset",
                    &[
                        "© 2022 Example Type Studio",
                        "Licensed under the [GNU LGPL 2.1](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html).",
                    ],
                ),
                (
                    "Fonts",
                    &[
                        "The fonts have a license of their own. [Read it here](https://example.org).",
                    ],
                ),
            ],
            has_debug_info: false,
            shows_other_apps: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Subpage {
    News,
    Details,
    Credits,
    Legal,
    Troubleshooting,
}

impl Subpage {
    const ALL: [Self; 5] = [
        Self::News,
        Self::Details,
        Self::Credits,
        Self::Legal,
        Self::Troubleshooting,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::News => "What’s New",
            Self::Details => "Details",
            Self::Credits => "Credits",
            Self::Legal => "Legal",
            Self::Troubleshooting => "Troubleshooting",
        }
    }

    fn content(self, info: AboutInfo) -> Element {
        let form = match self {
            Self::News => news(info),
            Self::Details => grouped_form(false)
                .section(Section::new().illustration(card([Text::new(info.details).into()])))
                .section(Section::new().illustration(web_links(info.detail_links))),
            Self::Credits => blocks(info.credits),
            Self::Legal => blocks(info.legal),
            Self::Troubleshooting => return window_page(Troubleshooting),
        };
        window_page(Scrolled::from(form))
    }
}

/// The pages of an app's About window, or of a sheet when it has something to do when it is done.
#[derive(Clone, PartialEq)]
struct AboutView {
    info: AboutInfo,
    on_done: Option<Callback<(), ()>>,
}

impl Component for AboutView {
    fn render(&self) -> impl IntoElement {
        let info = self.info;
        let mut path = use_state(NavigationPath::<Subpage>::new);
        let current = path.read().clone().pop();
        let title = current.map_or(info.title, Subpage::title);
        let mut back = move || {
            path.write().pop();
        };
        let bar = match (&self.on_done, current) {
            (None, None) => title_bar(title).into_element(),
            (None, Some(_)) => title_bar(title)
                .toolbar(
                    ToolbarItem::new(
                        ToolbarItemPlacement::Navigation,
                        IconButton::new(Symbol::ChevronLeft, "Back").on_press(move |_| back()),
                    )
                    .help("Back"),
                )
                .into_element(),
            (Some(_), _) => sheet_bar(
                title,
                current.map(|_| {
                    Button::new("Back")
                        .label(|| {
                            Image::system(Symbol::Named("chevron.left"))
                                .font_size(15.0)
                                .cap_centered()
                        })
                        .style(|style| ButtonStyle {
                            height: 32.0,
                            ..style.circular().glass()
                        })
                        .on_press(move |_| back())
                }),
            ),
        };
        // The sheet's bar lies over the page, a window's above it.
        let height = if self.on_done.is_some() {
            HEIGHT - SHEET_BAR
        } else {
            HEIGHT
        };
        let stack = NavigationStack::new(path, root(info, path), move |page: &Subpage| {
            page.content(info)
        });
        rect()
            .width(Size::px(WIDTH))
            .background(color(Palette::current().content_background))
            .child(rect().layer(Layer::Overlay).child(bar))
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(height))
                    .child(Toasts(stack.into_element())),
            )
            .maybe_child(self.on_done.clone().map(sheet_footer))
    }
}

const SHEET_BAR: f32 = 48.0;

fn line() -> Rect {
    rect()
        .width(Size::fill())
        .height(Size::px(1.0))
        .background(color(Palette::current().separator))
}

/// The title of a sheet, which has no title bar of its own.
fn sheet_bar(title: &'static str, back: Option<Button>) -> Element {
    rect()
        .width(Size::fill())
        .height(Size::px(SHEET_BAR + 1.0))
        .background(color(Palette::current().content_background))
        .child(
            HStack::new()
                .width(Size::fill())
                .height(Size::px(SHEET_BAR))
                .spacing(0.0)
                .main_align(Alignment::Start)
                .cross_align(Alignment::Center)
                .padding(Gaps::new(0.0, 8.0, 0.0, 9.0))
                .child(rect().width(Size::px(39.0)).maybe_child(back))
                .child(
                    Text::new(title)
                        .font(HEADLINE)
                        .bold(true)
                        .a11y_role(AccessibilityRole::Heading),
                ),
        )
        .child(line())
        .into_element()
}

fn sheet_footer(on_done: Callback<(), ()>) -> Element {
    let is_active = is_window_active();
    rect()
        .width(Size::fill())
        .child(line())
        .child(
            rect()
                .width(Size::fill())
                .height(Size::px(64.0))
                .padding((0.0, 20.0))
                .main_align(Alignment::Center)
                .cross_align(Alignment::End)
                .child(
                    Button::new("Done")
                        .width(Size::px(64.0))
                        // A prominent button of an inactive window looks like any other, as in AppKit.
                        .style(move |style| match is_active {
                            true => style.bordered_prominent(),
                            false => style,
                        })
                        .keyboard_shortcut(Shortcut::DEFAULT_ACTION)
                        .on_press(on_done),
                ),
        )
        .into_element()
}

fn root(info: AboutInfo, mut path: State<NavigationPath<Subpage>>) -> Element {
    let pages = Subpage::ALL
        .into_iter()
        .filter(|page| *page != Subpage::Troubleshooting || info.has_debug_info)
        .fold(Section::new(), |section, page| {
            section.row(Row::navigation(page.title(), move |_| {
                // A second click while the page slides in opens nothing.
                if path.peek().is_empty() {
                    path.write().push(page);
                }
            }))
        });
    let form = grouped_form(false)
        .section(Section::new().illustration(Header(info)))
        .section(pages)
        .section(Section::new().illustration(web_links(SUPPORT_LINKS)));
    window_page(Scrolled::from(if info.shows_other_apps {
        form.section(Section::titled("Other Apps").illustration(card([other_app()])))
    } else {
        form
    }))
}

/// The app's icon, 256 pixels wide, out of the icon file.
fn app_icon(size: f32) -> Image {
    const FILE: &[u8] = include_bytes!("../../assets/AppIcon.icns");
    Image::data(icns_picture(FILE, b"ic08").unwrap_or_default()).frame(size, size)
}

/// The PNG of `kind` in an icon file: each picture has its kind and its length, with these eight bytes, before it.
fn icns_picture<'a>(file: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    let mut rest = file.get(8..)?;
    loop {
        let length: [u8; 4] = rest.get(4..8)?.try_into().ok()?;
        let length = (u32::from_be_bytes(length) as usize).max(8);
        if rest.starts_with(kind) {
            return rest.get(8..length);
        }
        rest = rest.get(length..)?;
    }
}

#[derive(PartialEq)]
struct Header(AboutInfo);

impl Component for Header {
    fn render(&self) -> impl IntoElement {
        let info = self.0;
        let toasts = use_toasts();
        let icon = match info.symbol {
            Some(name) => Image::system(Symbol::Named(name))
                .font_size(69.0)
                .color(Palette::system().accent)
                .into_element(),
            None => app_icon(80.0).into_element(),
        };
        VStack::new()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(8.0)
            .padding((18.0, 10.0))
            .child(
                rect()
                    .width(Size::px(80.0))
                    .height(Size::px(80.0))
                    .center()
                    .child(icon),
            )
            .child(
                Text::new(info.name)
                    .font(TITLE)
                    .bold(true)
                    .a11y_role(AccessibilityRole::Heading),
            )
            .child(Text::new(info.maker).foreground_style(ShapeStyle::Role(Role::SecondaryLabel)))
            .child(
                rect()
                    .child(
                        Button::new(info.version)
                            .style(|style| ButtonStyle {
                                shape: Shape::Capsule,
                                ..style
                            })
                            .on_press(move |_| {
                                Pasteboard::general().copy(&info.version.to_string());
                                toasts.show("Version copied");
                            }),
                    )
                    .help("Copy Version"),
            )
    }
}

fn news(info: AboutInfo) -> Form {
    let news = info.news.iter().map(|news| {
        HStack::new()
            .spacing(10.0)
            .padding((0.0, 1.0))
            .cross_align(Alignment::Center)
            .child(Image::system(Symbol::Named("sparkle")))
            .child(Text::markdown(news))
            .into_element()
    });
    let rows = std::iter::once(Text::new(info.news_intro).into_element()).chain(news);
    grouped_form(true)
        .section(Section::titled(format!("Version {}", info.news_version)).illustration(card(rows)))
}

fn blocks(blocks: &'static [Block]) -> Form {
    let sections = blocks.iter().map(|(title, lines)| {
        let lines = lines.iter().map(|line| LinkedLine(line).into_element());
        Section::titled(*title).illustration(card(lines))
    });
    sections.fold(grouped_form(true), Form::section)
}

/// The text before a line's link, the link's title and address, and the text after it.
fn link_parts(line: &'static str) -> Option<[&'static str; 4]> {
    let (before, rest) = line.split_once('[')?;
    let (title, rest) = rest.split_once("](")?;
    let (address, after) = rest.split_once(')')?;
    Some([before, title, address, after])
}

/// A line of text with a link that stays inside the demo, which the kit's Markdown would open in the browser.
// shortcut: a line with a link does not wrap, draw it as one text when the kit's Text can say which link was pressed
#[derive(PartialEq)]
struct LinkedLine(&'static str);

impl Component for LinkedLine {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let Some([before, title, address, after]) = link_parts(self.0) else {
            return Text::new(self.0).into_element();
        };
        // A line drops the space at its end.
        let before = before.replace(' ', "\u{a0}");
        HStack::new()
            .spacing(0.0)
            .maybe_child((!before.is_empty()).then(|| Text::new(before)))
            .child(
                Link::new(title)
                    .on_press(move |_| toasts.show(format!("This would open {address}"))),
            )
            .maybe_child((!after.is_empty()).then(|| Text::new(after)))
            .into_element()
    }
}

fn web_links(links: &'static [WebLink]) -> Element {
    card(links.iter().map(|link| LinkRow(*link).into_element()))
}

#[derive(PartialEq)]
struct LinkRow(WebLink);

impl Component for LinkRow {
    fn render(&self) -> impl IntoElement {
        let link = self.0;
        let toasts = use_toasts();
        let show = move || toasts.show(format!("This would open {}", link.address));
        HStack::new()
            .spacing(10.0)
            .padding((0.0, 1.0))
            .cross_align(Alignment::Center)
            .on_press(move |_| show())
            .child(
                // The ladybug is taller than a line.
                rect().height(Size::px(16.0)).center().child(
                    Image::system(Symbol::Named(link.symbol)).color(bk::theme::resolved().link),
                ),
            )
            .child(Link::new(link.title).on_press(move |_| show()))
    }
}

fn other_app() -> Element {
    HStack::new()
        .spacing(12.0)
        .cross_align(Alignment::Center)
        .child(app_icon(32.0))
        .child(
            VStack::new().child(Text::new("BK-Demo")).child(
                Text::new(Page::Welcome.summary())
                    .font(CALLOUT)
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
            ),
        )
        .into_element()
}

#[derive(PartialEq)]
struct Troubleshooting;

impl Component for Troubleshooting {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let text = debug_info::text();
        let (copied, saved) = (text.clone(), text.clone());
        let copy = move |_| {
            Pasteboard::general().copy(&copied);
            toasts.show("Debug info copied");
        };
        let save = move |_| {
            let (window, text) = (WindowControls::get(), saved.clone());
            spawn(async move {
                let dialog = FileDialog::save("bk-demo-debug-info.txt");
                let Some(path) = dialog.present(&window).await.into_iter().next() else {
                    return;
                };
                match std::fs::write(path, text) {
                    Ok(()) => toasts.show("Debug info saved"),
                    Err(error) => toasts.show(error.to_string()),
                }
            });
        };
        let facts = Text::new(text)
            .font(Font {
                family: MONO.family,
                ..CALLOUT
            })
            .text_selection(true)
            .width(Size::fill());
        let buttons = HStack::new()
            .spacing(8.0)
            .child(Button::new("Copy").on_press(copy))
            .child(Button::new("Save…").on_press(save));
        Scrolled::from(
            grouped_form(true)
                .section(Section::titled("Debug Info").illustration(card([facts.into_element()])))
                .section(Section::new().header(buttons)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, label, open};

    #[test]
    fn a_line_splits_at_its_link() {
        assert_eq!(
            link_parts("Under the [LGPL](https://a.org/b)."),
            Some(["Under the ", "LGPL", "https://a.org/b", "."])
        );
        assert_eq!(link_parts("The studio cat"), None);
    }

    #[test]
    fn the_icon_file_holds_a_picture() {
        let file = include_bytes!("../../assets/AppIcon.icns");
        assert!(icns_picture(file, b"ic08").is_some_and(|png| png.starts_with(b"\x89PNG")));
        assert_eq!(icns_picture(file, b"none"), None);
    }

    #[test]
    fn the_sample_opens_its_pages_and_links_stay_inside() {
        let sample = || {
            AboutView {
                info: AboutInfo::sample(),
                on_done: None,
            }
            .into_element()
        };
        let mut window = open(sample, 420.0);
        assert!(label(&window, "Troubleshooting").is_none());
        click(&mut window, "Legal");
        click(&mut window, "Read it here");
        assert!(label(&window, "This would open https://example.org").is_some());
    }
}

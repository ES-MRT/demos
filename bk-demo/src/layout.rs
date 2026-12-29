//! The parts every page shares: the header, the note, and the form, status and idea pages.

use bk::adornments::Link;
use bk::prelude::*;
use bk::sidebar::is_emphasized;
use bk::views::group::GroupBox;
use ctdesign::GLASS_CONTROL;
use freya_core::accessibility::tree::ACCESSIBILITY_ROOT_ID;
use torin::prelude::{Content, Gaps, Position};

use crate::page::Page;

/// The centred symbol, title and summary at the top of a page, as in System Settings.
#[derive(PartialEq)]
pub struct PageHeader(pub Page);

impl Component for PageHeader {
    fn render(&self) -> impl IntoElement {
        VStack::new()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(8.0)
            .padding((12.0, 0.0))
            .child(
                // SwiftUI gives every symbol of a size the same height.
                rect().height(Size::px(62.0)).offset_y(-2.0).center().child(
                    Image::system(Symbol::Named(self.0.symbol()))
                        .font_size(52.0)
                        .font_weight(SymbolWeight::Light)
                        .color(Palette::system().accent)
                        .cap_centered(),
                ),
            )
            .child(Text::new(self.0.title()).font(LARGE_TITLE).bold(true))
            .child(
                Text::new(self.0.summary())
                    .font(BODY)
                    .text_align(TextAlign::Center)
                    .width(Size::fill())
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
            )
    }
}

/// Says which elements a page is made of, and what the kit does not have.
#[derive(Clone, PartialEq)]
pub struct PageNote {
    pub elements: &'static str,
    pub note: Option<&'static str>,
}

impl Component for PageNote {
    fn render(&self) -> impl IntoElement {
        VStack::new()
            .width(Size::fill())
            .spacing(6.0)
            .cross_align(Alignment::Start)
            .child(
                HStack::new()
                    .spacing(8.0)
                    .child(
                        Image::system(Symbol::Named("shippingbox")).font_size(CALLOUT.size as f32),
                    )
                    .child(Text::new(self.elements).font(Font {
                        family: MONO.family,
                        ..CALLOUT
                    })),
            )
            .maybe_child(self.note.map(|note| {
                Text::new(note)
                    .font(CALLOUT)
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
            }))
    }
}

/// A page whose content is a grouped form, at most 600 points wide.
pub fn form_page(
    page: Page,
    elements: &'static str,
    note: Option<&'static str>,
    sections: impl IntoIterator<Item = Section>,
) -> FormPage {
    let header = rect()
        .width(Size::fill())
        .padding((12.0, 0.0, 10.0, 0.0))
        .child(PageHeader(page));
    let made_with = rect()
        .width(Size::fill())
        .padding(10.0)
        .child(PageNote { elements, note });
    let form = Form::new().section(Section::new().illustration(header));
    FormPage(
        sections
            .into_iter()
            .fold(form, Form::section)
            .section(Section::titled("Made With").illustration(made_with)),
    )
}

/// The colours of controls under `label`: the accent of an inactive window is a shade of it, as in SwiftUI.
pub fn control_palette(label: Rgba) -> Palette {
    Palette {
        label,
        accent_inactive: Rgba { a: 0.1, ..label },
        ..Palette::system()
    }
}

#[derive(PartialEq)]
pub struct FormPage(pub Form);

impl Component for FormPage {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let mut scrolled_width = use_state(|| 0.0f32);
        let margin = ((*width.read() - 600.0) / 2.0).max(20.0);
        // A scroller that is always shown takes its room from the margin, not from the form.
        let scroller = *width.read() - *scrolled_width.read();
        let trailing = (margin - scroller).max(20.0);
        let form = self.0.clone().style(move |style| FormStyle {
            padding: [style.padding[0], trailing, style.padding[2], margin],
            // SwiftUI leaves more room over a section's title than the kit.
            header_padding: [
                style.header_padding[0] + 20.0,
                style.header_padding[1],
                style.header_padding[2],
                style.header_padding[3],
            ],
            ..style
        });
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .child(
                ScrollView::new().expanded().child(
                    rect()
                        .width(Size::fill())
                        .on_sized(move |event: Event<SizedEventData>| {
                            scrolled_width.set_if_modified(event.area.width())
                        })
                        .child(form)
                        .environment(control_palette(Palette::system().label)),
                ),
            )
    }
}

/// A page with a header and little else, such as a button that opens a demo window.
#[derive(PartialEq)]
pub struct StatusPage {
    page: Page,
    note: PageNote,
    content: Vec<Element>,
}

impl StatusPage {
    pub fn new(page: Page, elements: &'static str) -> Self {
        Self {
            page,
            note: PageNote {
                elements,
                note: None,
            },
            content: Vec::new(),
        }
    }

    pub fn note(mut self, note: &'static str) -> Self {
        self.note.note = Some(note);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.push(child.into_element());
        self
    }
}

impl Component for StatusPage {
    fn render(&self) -> impl IntoElement {
        rect().expanded().center().child(
            VStack::new()
                .height(Size::fill())
                .width(Size::fill())
                .max_width(Size::px(600.0))
                .padding(20.0)
                .spacing(24.0)
                .cross_align(Alignment::Center)
                .child(Spacer::new())
                .child(PageHeader(self.page))
                .children(self.content.clone())
                .child(Spacer::new())
                .child(note_box(self.note.clone())),
        )
    }
}

/// The box at the bottom of a page, with SwiftUI's room around the note.
pub fn note_box(note: PageNote) -> GroupBox {
    GroupBox::new(None).child(rect().width(Size::fill()).padding(6.0).child(note))
}

/// The large button that starts a demo.
pub fn run_demo_button(title: &'static str, action: impl Into<Callback<(), ()>>) -> Button {
    // A prominent button of an inactive window looks like any other, as in AppKit.
    let is_active = is_window_active();
    Button::new(title)
        .style(move |style| match is_active {
            true => style.bordered_prominent(),
            false => style,
        })
        .style(|style| ButtonStyle {
            shape: Shape::Capsule,
            ..style
        })
        .size(ControlSize::ExtraLarge)
        .on_press(action)
}

/// Where an idea comes from: work by other people that the page was built after studying.
#[derive(Clone, Copy, PartialEq)]
pub struct Source {
    pub title: &'static str,
    pub detail: &'static str,
    pub url: &'static str,
}

/// A page that shows one unusual design: a stage that fills the window and controls that float over it.
#[derive(PartialEq)]
pub struct IdeaPage {
    is_full_bleed: bool,
    background: Option<Element>,
    stage: Element,
    controls: Vec<Element>,
}

/// The space around the controls, and the one SwiftUI leaves between them and a stage that ends above them.
const CONTROLS_MARGIN: f32 = 12.0;
const CONTROLS_GAP: f32 = 8.0;
const UNBOUNDED: f32 = 4000.0;

impl IdeaPage {
    pub fn new() -> Self {
        Self {
            is_full_bleed: true,
            background: None,
            stage: rect().into_element(),
            controls: Vec::new(),
        }
    }

    pub fn stage(mut self, stage: impl IntoElement) -> Self {
        self.stage = stage.into_element();
        self
    }

    /// Ends the stage above the controls and lets `background` run on behind them: for a stage with text to read.
    pub fn above_controls(mut self, background: impl IntoElement) -> Self {
        self.is_full_bleed = false;
        self.background = Some(background.into_element());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.controls.push(control.into_element());
        self
    }
}

impl Component for IdeaPage {
    fn render(&self) -> impl IntoElement {
        let mut stage_width = use_state(|| 0.0f32);
        let mut row_width = use_state(|| 0.0f32);
        // One row of buttons, until the controls are laid out.
        let mut controls_height = use_state(|| 44.0f32);
        let bottom = if self.is_full_bleed {
            0.0
        } else {
            *controls_height.read() + 2.0 * CONTROLS_MARGIN + CONTROLS_GAP
        };
        let width = *stage_width.read();
        // Controls that do not fit side by side go under each other.
        let fits = *row_width.read() <= width - 24.0;
        let controls = if fits {
            rect().direction(Direction::Horizontal).spacing(16.0)
        } else {
            rect().spacing(10.0)
        };
        let controls = controls.cross_align(Alignment::Center);
        // Labels on glass are black or white, and the accent of an inactive window is their shade.
        let label = match bk::theme::resolved().scheme.is_dark() {
            true => GLASS_CONTROL.ink_dark,
            false => GLASS_CONTROL.ink_light,
        };
        let palette = control_palette(label);
        rect()
            .expanded()
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| {
                stage_width.set_if_modified(event.area.width())
            })
            .maybe_child(self.background.clone().map(|background| {
                rect()
                    .position(Position::new_absolute().top(0.0).left(0.0))
                    .expanded()
                    .child(background)
            }))
            .child(
                rect()
                    .expanded()
                    .padding(Gaps::new(0.0, 0.0, bottom, 0.0))
                    .child(self.stage.clone()),
            )
            .child(
                // Wider than any row, so that the row is never squeezed and tells its natural width.
                rect()
                    .position(
                        Position::new_absolute()
                            .bottom(CONTROLS_MARGIN)
                            .left((width - UNBOUNDED) / 2.0),
                    )
                    .layer(Layer::Overlay)
                    .width(Size::px(UNBOUNDED))
                    .cross_align(Alignment::Center)
                    .child(
                        controls
                            .padding((10.0, 18.0))
                            .on_sized(move |event: Event<SizedEventData>| {
                                controls_height.set_if_modified(event.area.height());
                                if fits {
                                    row_width.set_if_modified(event.area.width());
                                }
                            })
                            .children(self.controls.clone())
                            .glass_effect(
                                Glass::REGULAR,
                                Shape::RoundedRectangle {
                                    radius: 22.0,
                                    style: CornerStyle::Continuous,
                                },
                            )
                            .environment(palette),
                    ),
            )
    }
}

/// A control of an [`IdeaPage`] after its title, as SwiftUI shows a labelled picker or slider.
pub fn labeled(title: &'static str, control: impl IntoElement + 'static) -> HStack {
    HStack::new()
        .spacing(9.0)
        .child(ControlTitle(title))
        .child(control)
}

/// A view of its own, so that its text is made inside the bar and takes the bar's colour.
#[derive(PartialEq)]
struct ControlTitle(&'static str);

impl Component for ControlTitle {
    fn render(&self) -> impl IntoElement {
        Text::new(self.0)
    }
}

/// What an idea page explains in the "How It Works" popover of the toolbar.
#[derive(Clone, Copy, PartialEq)]
pub struct Study {
    pub page: Page,
    pub elements: &'static str,
    /// The technique in order, one short paragraph a step.
    pub steps: &'static [&'static str],
    pub sources: &'static [Source],
}

impl Component for Study {
    fn render(&self) -> impl IntoElement {
        let accent = Palette::current().accent;
        let secondary = ShapeStyle::Role(Role::SecondaryLabel);
        let steps = self.steps.iter().enumerate().map(|(index, step)| {
            HStack::new()
                .width(Size::fill())
                .spacing(10.0)
                .cross_align(Alignment::Start)
                .child(
                    rect()
                        .width(Size::px(18.0))
                        .height(Size::px(18.0))
                        .corner_radius(9.0)
                        .center()
                        .background(bk::theme::color(accent))
                        .child(
                            Text::new((index + 1).to_string())
                                .font(CAPTION)
                                .bold(true)
                                .color(Color::WHITE),
                        ),
                )
                .child(Text::new(*step).font(BODY).width(Size::flex(1.0)))
                .content(Content::Flex)
        });
        let sources = self.sources.iter().map(|source| {
            let url = source.url;
            VStack::new()
                .width(Size::fill())
                .spacing(2.0)
                .child(Link::new(source.title).on_press(move |_| open_url(url)))
                .child(
                    Text::new(source.detail)
                        .font(CALLOUT)
                        .foreground_style(secondary.clone()),
                )
        });
        ScrollView::new().child(
            VStack::new()
                .width(Size::fill())
                .padding(20.0)
                .spacing(14.0)
                .child(Text::new(self.page.title()).font(TITLE_2).bold(true))
                .child(
                    Text::new(self.page.summary())
                        .font(BODY)
                        .foreground_style(secondary.clone()),
                )
                .children(steps)
                .child(Divider::new())
                .child(Text::new("Studied From").font(HEADLINE))
                .children(sources)
                .child(Divider::new())
                .child(PageNote {
                    elements: self.elements,
                    note: None,
                }),
        )
    }
}

/// Opens a page of `sources` in the browser.
fn open_url(url: &str) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(error) = std::process::Command::new(opener).arg(url).spawn() {
        eprintln!("{opener} did not start: {error}");
    }
}

/// Whether the window is the active one: the kit gives an inactive window a grey accent.
pub fn is_window_active() -> bool {
    Palette::current().accent == Palette::system().accent
}

/// The rows of a `List(selection:)` in a sidebar: the arrow keys move its selection.
#[derive(Clone, PartialEq)]
pub struct SelectableRows<T: 'static> {
    pub selection: State<T>,
    pub items: Callback<(), Vec<T>>,
    /// The `.id` of an item's row, which scrolls into view.
    pub id: Callback<T, &'static str>,
    pub rows: Vec<Element>,
}

impl<T: Clone + PartialEq + 'static> Component for SelectableRows<T> {
    fn render(&self) -> impl IntoElement {
        let list = use_consume::<ScrollController>();
        let is_emphasized = is_emphasized();
        let (mut selection, items, id) = (self.selection, self.items.clone(), self.id.clone());
        let step = Callback::new(move |event: Event<KeyboardEventData>| {
            let down = match event.key {
                Key::Named(NamedKey::ArrowDown) => true,
                Key::Named(NamedKey::ArrowUp) => false,
                _ => return,
            };
            // Or the list scrolls.
            event.stop_propagation();
            let next = neighbour(&items.call(()), &selection.peek(), down);
            if let Some(next) = next {
                list.scroll_to(
                    ScrollPosition::id(id.call(next.clone()), None),
                    Animation::None,
                );
                selection.set(next);
            }
        });
        let global_step = step.clone();
        rect()
            .width(Size::fill())
            // A clicked row keeps the focus, and with it a ring that a SwiftUI list does not draw.
            .on_pointer_press(|_| {
                // Not `request_focus`: in a quick click the row has asked for the focus and does not have it yet.
                Platform::get()
                    .current_window()
                    .send(UserEvent::FocusAccessibilityNode(
                        AccessibilityFocusStrategy::Node(ACCESSIBILITY_ROOT_ID),
                    ));
            })
            .on_key_down(move |event| step.call(event))
            .on_global_key_down(move |event| {
                if is_emphasized && ACCESSIBILITY_ROOT_ID.is_focused() {
                    global_step.call(event);
                }
            })
            .children(self.rows.clone())
    }
}

/// Whether a new window still has to focus its first control, as AppKit does while macOS's Keyboard Navigation is on.
pub fn use_first_focus() -> State<bool> {
    use_state(keyboard_navigation)
}

#[cfg(target_os = "macos")]
fn keyboard_navigation() -> bool {
    objc2::MainThreadMarker::new().is_some_and(|main| {
        objc2_app_kit::NSApplication::sharedApplication(main).isFullKeyboardAccessEnabled()
    })
}

#[cfg(not(target_os = "macos"))]
fn keyboard_navigation() -> bool {
    false
}

/// The control that takes the focus, once, when its window opens.
#[derive(PartialEq)]
pub struct FirstControl {
    pub wants_focus: State<bool>,
    pub control: Element,
}

impl Component for FirstControl {
    fn render(&self) -> impl IntoElement {
        let target = use_focus_state::<()>();
        let mut wants_focus = self.wants_focus;
        // After the control has mounted, or it could not be focused yet.
        use_after_side_effect(move || {
            if *wants_focus.peek() {
                wants_focus.set(false);
                // The ring shows only in keyboard mode.
                Platform::get()
                    .current_window()
                    .navigation_mode
                    .clone()
                    .set(NavigationMode::Keyboard);
                target.set(Some(()));
            }
        });
        self.control.clone().focused(target, ())
    }
}

fn neighbour<T: Clone + PartialEq>(items: &[T], current: &T, down: bool) -> Option<T> {
    let next = match items.iter().position(|item| item == current) {
        Some(at) if down => at + 1,
        Some(at) => at.checked_sub(1)?,
        // A search can hide the selected row.
        None if down => 0,
        None => items.len().checked_sub(1)?,
    };
    items.get(next).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{label, open, press, settle};

    /// Two buttons that say which of them has the focus; the window wants it on the first.
    #[derive(PartialEq)]
    struct Pair;

    impl Component for Pair {
        fn render(&self) -> impl IntoElement {
            let wants_focus = use_state(|| true);
            let mut presses = use_state(|| [0, 0]);
            rect()
                .child(FirstControl {
                    wants_focus,
                    control: Button::new("First")
                        .on_press(move |_| presses.write()[0] += 1)
                        .into_element(),
                })
                .child(Button::new("Second").on_press(move |_| presses.write()[1] += 1))
                .child(Text::new(format!("{:?}", *presses.read())))
        }
    }

    #[test]
    fn the_first_control_takes_the_focus_once() {
        let mut window = open(|| Pair.into_element(), 400.0);
        press(&mut window, NamedKey::Enter);
        assert!(label(&window, "[1, 0]").is_some());
        press(&mut window, NamedKey::Tab);
        press(&mut window, NamedKey::Enter);
        settle(&mut window);
        assert!(label(&window, "[1, 1]").is_some());
    }

    #[test]
    fn the_arrows_stop_at_the_ends_and_enter_a_list_that_hides_the_selection() {
        let items = ["a", "b", "c"];
        assert_eq!(neighbour(&items, &"a", true), Some("b"));
        assert_eq!(neighbour(&items, &"b", false), Some("a"));
        assert_eq!(neighbour(&items, &"c", true), None);
        assert_eq!(neighbour(&items, &"a", false), None);
        assert_eq!(neighbour(&items, &"z", true), Some("a"));
        assert_eq!(neighbour(&items, &"z", false), Some("c"));
        assert_eq!(neighbour(&[], &"z", false), None);
    }
}

use std::cell::Cell;
use std::rc::Rc;

use bk::interaction::use_interaction;
use bk::password::PasswordField;
use bk::pasteboard::Pasteboard;
use bk::prelude::*;
use bk::views::feedback::ContentUnavailableView;
use bk::views::group::DisclosureGroup;
use ctdesign::LIST_GROUP;
use torin::prelude::{Content, Gaps, Position};

use crate::controls::{
    BorderlessButton, NumberField, card, control_row, form_field, labeled, lifted_row,
};
use crate::layout::form_page;
use crate::page::Page;
use crate::toasts::use_toasts;

#[derive(PartialEq)]
pub struct BoxedListsPage;

impl Component for BoxedListsPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let radio = use_state(|| 0);
        let simple = use_state(|| 0);
        let complex = use_state(|| 0);
        let text = use_state(String::new);
        let suffix_text = use_state(String::new);
        let number = use_state(|| 50.0);
        let mut is_on = use_state(|| false);
        let choice = use_state(|| 0);
        let license = use_state(|| 0);

        let rows = Section::new().illustration(card([
            titled("Rows have a title", "They can have a subtitle too").into_element(),
            control_row(
                "Rows can end with a control",
                Button::new("Action").on_press(move |_| toasts.show("Action pressed")),
            ),
        ]));
        let radios = Section::new().illustration(card(
            ["Rows can start with a control", "This one does as well"]
                .into_iter()
                .enumerate()
                .map(|(tag, title)| {
                    RadioRow {
                        title,
                        tag,
                        selection: radio,
                    }
                    .into_element()
                }),
        ));
        let bodies = Section::titled("Rows With Body").illustration(card([
            VStack::new()
                .cross_align(Alignment::Start)
                .spacing(8.0)
                .child(Text::new("Simple"))
                .child(body_picker("Simple", simple))
                .into_element(),
            VStack::new()
                .cross_align(Alignment::Start)
                .width(Size::fill())
                .spacing(8.0)
                .child(
                    HStack::new()
                        .width(Size::fill())
                        .content(Content::Flex)
                        .cross_align(Alignment::Start)
                        .child(
                            titled("Complex", "With a subtitle and a button")
                                .width(Size::flex(1.0)),
                        )
                        .child(CopyButton("Complex".into())),
                )
                .child(body_picker("Complex", complex))
                .into_element(),
        ]));
        // One section per field, so that each one is a card of its own.
        let entry = Section::titled("Entry Rows").illustration(card([labeled(
            "Entry Row",
            form_field(text, "Text"),
            None,
        )]));
        let confirmation = Section::new().illustration(card([ConfirmationRow.into_element()]));
        let suffix = Section::new().illustration(card([labeled(
            "Entry With Suffix",
            form_field(suffix_text, "Text"),
            Some(CopyButton(suffix_text.read().clone()).into_element()),
        )]));
        let password = Section::new().illustration(card([PasswordRow.into_element()]));
        let spin = Section::titled("Spin Rows").illustration(card([control_row(
            "Spin Row",
            NumberField::new("Spin Row", number, (0.0, 100.0)).page_step(10.0),
        )]));
        let switch = Section::titled("Switch Rows").illustration(card([HStack::new()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .child(
                rect()
                    .width(Size::flex(1.0))
                    .on_press(move |_| is_on.toggle())
                    .child(Text::new("Switch Row")),
            )
            .child(Switch::new("Switch Row", is_on).size(ControlSize::Mini))
            .into_element()]));
        let combos = Section::titled("Combo Rows").illustration(card([
            lifted_row(
                "Combo Row",
                0.0,
                ["Foo", "Bar", "Baz"]
                    .into_iter()
                    .fold(PopUpButton::new("Combo Row", choice), PopUpButton::item)
                    // What the kit gives the pop-up button of a `Row`.
                    .style(|style| PopUpButtonStyle {
                        background: StateValue::new(ShapeStyle::Clear),
                        indicator: StateValue::new(ShapeStyle::Role(Role::ControlBackground)),
                        height: LIST_GROUP.popup_height,
                        indicator_size: LIST_GROUP.popup_indicator,
                        gap: LIST_GROUP.popup_gap,
                        leading_padding: 0.0,
                        trailing_padding: LIST_GROUP.popup_trailing,
                        ..style
                    }),
            ),
            HStack::new()
                .width(Size::fill())
                .content(Content::Flex)
                .child(
                    titled(
                        "Enumeration Combo Row",
                        "The choices come from an enumeration",
                    )
                    .width(Size::flex(1.0)),
                )
                .child(
                    rect()
                        .margin(Gaps::new(-LIST_GROUP.control_overhang, 0.0, 0.0, 0.0))
                        .child(LicensePicker { selection: license }),
                )
                .into_element(),
        ]));
        let expanders = Section::titled("Expander Rows").illustration(card([
            Expander {
                title: "Expander Row",
                accessory: ExpanderAccessory::None,
            }
            .into_element(),
            Expander {
                title: "Expander Row With an Action",
                accessory: ExpanderAccessory::Copy,
            }
            .into_element(),
            Expander {
                title: "Toggleable Expander Row",
                accessory: ExpanderAccessory::Switch,
            }
            .into_element(),
        ]));
        let property = Section::titled("Property Rows").illustration(card([HStack::new()
            .width(Size::fill())
            .content(Content::Flex)
            .child(Text::new("Property Row").width(Size::flex(1.0)))
            .child(
                Text::new("Value")
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                    .text_selection(true),
            )
            .into_element()]));
        let with_suffix = Section::new()
            .header(
                HStack::new()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .child(
                        Text::new("Groups With Suffix")
                            .font(FormStyle::tengen().header_font)
                            .width(Size::flex(1.0)),
                    )
                    .child(
                        BorderlessButton::new("Suffix", "plus", move |()| {
                            toasts.show("Suffix pressed");
                        })
                        .title_and_icon(),
                    ),
            )
            .row(Row::new("Groups can have a control in their header"));
        let buttons = Section::titled("Button Rows").illustration(card([button_rows(toasts)]));
        form_page(
            Page::BoxedLists,
            "Form, Section, Row, TextField, SecureField, NumberField, Switch, PopUpButton, DisclosureGroup",
            Some(
                "Text fields keep their label at the side, so there is no floating title. A pop-up menu has no search field, so the searchable list is a popover. The switch that locks a disclosure group is built here.",
            ),
            [
                rows,
                radios,
                bodies,
                entry,
                confirmation,
                suffix,
                password,
                spin,
                switch,
                combos,
                expanders,
                property,
                with_suffix,
                buttons,
            ],
        )
    }
}

fn titled(title: &'static str, subtitle: &'static str) -> VStack {
    VStack::new()
        .cross_align(Alignment::Start)
        .spacing(2.0)
        .child(Text::new(title))
        .child(
            Text::new(subtitle)
                .font(ctdesign::UTILITY_TITLE)
                .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
        )
}

fn button_rows(toasts: crate::toasts::ToastQueue) -> Element {
    let button = move |title: &'static str| {
        Button::new(title)
            .size(ControlSize::ExtraLarge)
            .width(Size::fill())
            .on_press(move |_| toasts.show(format!("{title} pressed")))
    };
    VStack::new()
        .width(Size::fill())
        .spacing(10.0)
        .child(button("Add Input Source").label(|| {
            HStack::new()
                .cross_align(Alignment::Center)
                .spacing(ctdesign::LABEL_GAP + 4.0)
                .child(
                    rect()
                        .width(Size::px(ctdesign::LABEL_ICON_WIDTH))
                        .center()
                        .child(Image::system(Symbol::Named("plus"))),
                )
                .child(Text::new("Add Input Source"))
        }))
        .child(button("Add Calendar").label(|| {
            HStack::new()
                .cross_align(Alignment::Center)
                .spacing(8.0)
                .child(Text::new("Add Calendar"))
                .child(Image::system(Symbol::Named("chevron.forward")))
        }))
        .child(button("Delete Event").role(ButtonRole::Destructive))
        .child(button("Search").style(ButtonStyle::bordered_prominent))
        .into_element()
}

fn body_picker(title: &'static str, selection: State<usize>) -> SegmentedControl {
    ["Toggle 1", "Toggle 2", "Toggle 3"]
        .into_iter()
        .fold(
            SegmentedControl::new(title, selection),
            SegmentedControl::segment,
        )
        .style(|style| SegmentedControlStyle {
            equal_segments: true,
            ..style
        })
}

/// A radio button that fills its row, so a click anywhere in it counts.
#[derive(PartialEq)]
struct RadioRow {
    title: &'static str,
    tag: usize,
    selection: State<usize>,
}

impl Component for RadioRow {
    fn render(&self) -> impl IntoElement {
        let interaction = use_interaction();
        let palette = Palette::current();
        let (mut selection, tag) = (self.selection, self.tag);
        let is_on = *selection.read() == tag;
        let circle = rect()
            .width(Size::px(16.0))
            .height(Size::px(16.0))
            .corner_radius(8.0)
            .center()
            .background(color(if is_on {
                palette.toggle_accent
            } else {
                palette.system_fill
            }))
            .maybe_child(is_on.then(|| {
                rect()
                    .width(Size::px(5.0))
                    .height(Size::px(5.0))
                    .corner_radius(2.5)
                    .background(color(palette.on_accent))
            }));
        interaction
            .attach(rect(), true)
            .width(Size::fill())
            .direction(Direction::Horizontal)
            .cross_align(Alignment::Center)
            .spacing(6.0)
            .a11y_role(AccessibilityRole::RadioButton)
            .a11y_alt(self.title)
            .a11y_builder(move |node| node.set_toggled(is_on.into()))
            .on_press(move |_| selection.set_if_modified(tag))
            .child(interaction.focus_ring(circle, 8.0))
            .child(Text::new(self.title))
    }
}

/// Copies a text and says so.
#[derive(PartialEq)]
struct CopyButton(String);

impl Component for CopyButton {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let text = self.0.clone();
        BorderlessButton::new("Copy", "doc.on.doc", move |()| {
            Pasteboard::general().copy(&text);
            toasts.show("Copied");
        })
        .disabled(self.0.is_empty())
    }
}

/// A field whose change counts only once it is applied, with Return or the button.
#[derive(PartialEq)]
struct ConfirmationRow;

impl Component for ConfirmationRow {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let draft = use_state(String::new);
        let mut applied = use_state(String::new);
        let mut apply = move || {
            let text = draft.peek().clone();
            if text != *applied.peek() {
                applied.set(text);
                toasts.show("Changes applied");
            }
        };
        let button = rect().help("Apply").child(
            Button::new("Apply")
                .label(|| Image::system(Symbol::Named("checkmark")))
                .on_press(move |_| apply()),
        );
        labeled(
            "Entry With Confirmation",
            form_field(draft, "Text").on_submit(move |_| apply()),
            (*draft.read() != *applied.read()).then(|| button.into_element()),
        )
    }
}

#[derive(PartialEq)]
struct PasswordRow;

impl Component for PasswordRow {
    fn render(&self) -> impl IntoElement {
        let password = use_state(PasswordField::default);
        let mut is_revealed = use_state(|| false);
        // The kit's secure field gives no focus handle, so a new one that focuses itself takes its place.
        let mut focus_turn = use_state(|| 0u32);
        let focus = use_focus_state::<()>();
        let title = if *is_revealed.read() {
            "Hide Password"
        } else {
            "Show Password"
        };
        let symbol = if *is_revealed.read() {
            "eye.slash"
        } else {
            "eye"
        };
        let is_empty = password.read().masked().is_empty();
        let palette = Palette::current();
        let turn = *focus_turn.read();
        let secret = SecureField::new(password, "Password Entry")
            .key(turn)
            .revealed(*is_revealed.read())
            .auto_focus(turn > 0)
            .width(Size::Inner)
            .control_style(|style: TextFieldStyle| TextFieldStyle {
                padding_x: 0.0,
                ..style.plain()
            })
            .focused(focus, ());
        let field = rect()
            .width(Size::fill())
            .height(Size::px(16.0))
            .overflow(Overflow::Clip)
            .direction(Direction::Horizontal)
            .main_align(Alignment::End)
            .on_press(move |_| *focus_turn.write() += 1)
            .maybe_child(
                is_empty.then(|| Text::new("Password").color(color(palette.secondary_label))),
            )
            .child(secret)
            .maybe_child(focus.get().is_some().then(|| {
                rect()
                    .width(Size::px(1.0))
                    .height(Size::fill())
                    .background(color(palette.accent))
            }));
        let reveal = BorderlessButton::new(title, symbol, move |()| {
            is_revealed.toggle();
            if focus_turn.peek().gt(&0) {
                *focus_turn.write() += 1;
            }
        });
        labeled("Password Entry", field, Some(reveal.into_element()))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ExpanderAccessory {
    None,
    Copy,
    Switch,
}

/// A disclosure group with a control at the end of its header. A switch there locks it while it is off.
#[derive(PartialEq)]
struct Expander {
    title: &'static str,
    accessory: ExpanderAccessory,
}

const EXPANDER_HEIGHT: f32 = 24.0;

impl Component for Expander {
    fn render(&self) -> impl IntoElement {
        let mut is_expanded = use_state(|| false);
        let is_enabled = use_state(|| true);
        let was_enabled = use_hook(|| Rc::new(Cell::new(true)));
        use_side_effect(move || {
            let (enabled, expanded) = (*is_enabled.read(), *is_expanded.read());
            if was_enabled.replace(enabled) != enabled {
                is_expanded.set_if_modified(enabled);
            } else if expanded && !enabled {
                is_expanded.set(false);
            }
        });
        let accessory = match self.accessory {
            ExpanderAccessory::None => None,
            ExpanderAccessory::Copy => Some(CopyButton(self.title.into()).into_element()),
            ExpanderAccessory::Switch => Some(
                Switch::new(self.title, is_enabled)
                    .size(ControlSize::Mini)
                    .into_element(),
            ),
        };
        let nested = ["A Nested Row", "Another Nested Row"]
            .into_iter()
            .enumerate()
            .map(|(index, title)| {
                rect()
                    .width(Size::fill())
                    .padding((if index == 0 { 6.0 } else { 14.0 }, 0.0, 0.0, 12.0))
                    .child(Text::new(title))
            });
        let group = nested.fold(
            DisclosureGroup::new(self.title)
                .is_expanded(is_expanded)
                .style(|style| DisclosureGroupStyle {
                    row_height: EXPANDER_HEIGHT,
                    ..style
                }),
            DisclosureGroup::child,
        );
        rect()
            .width(Size::fill())
            .child(group)
            // Takes the clicks of a locked header.
            .maybe_child((!*is_enabled.read()).then(|| {
                rect()
                    .position(Position::new_absolute().top(0.0).left(0.0))
                    .width(Size::fill())
                    .height(Size::px(EXPANDER_HEIGHT))
                    .on_press(|_| {})
            }))
            .child(
                rect()
                    .position(Position::new_absolute().top(0.0).right(4.0))
                    .height(Size::px(EXPANDER_HEIGHT))
                    .center()
                    .maybe_child(accessory),
            )
    }
}

const LICENSES: [&str; 19] = [
    "unknown",
    "custom",
    "gpl-2-0",
    "gpl-3-0",
    "lgpl-2-1",
    "lgpl-3-0",
    "bsd",
    "mit-x11",
    "artistic",
    "gpl-2-0-only",
    "gpl-3-0-only",
    "lgpl-2-1-only",
    "lgpl-3-0-only",
    "agpl-3-0",
    "agpl-3-0-only",
    "bsd-3",
    "apache-2-0",
    "mpl-2-0",
    "0bsd",
];

/// The licenses that hold `search`, whatever its case.
fn matching(search: &str) -> Vec<usize> {
    let search = search.to_lowercase();
    (0..LICENSES.len())
        .filter(|index| LICENSES[*index].contains(&search))
        .collect()
}

/// A pop-up list with a search field. The arrow keys move, Return picks.
#[derive(PartialEq)]
struct LicensePicker {
    selection: State<usize>,
}

impl Component for LicensePicker {
    fn render(&self) -> impl IntoElement {
        let mut is_open = use_state(|| false);
        let selection = self.selection;
        let title = LICENSES[*selection.read()];
        rect()
            .popover(is_open, (220.0, 300.0), move || {
                LicenseList { selection, is_open }.into_element()
            })
            .child(
                Button::new("Enumeration Combo Row")
                    .label(move || {
                        HStack::new()
                            .cross_align(Alignment::Center)
                            .spacing(8.0)
                            .child(Text::new(LICENSES[*selection.read()]))
                            .child(
                                Image::system(Symbol::Named("chevron.up.chevron.down"))
                                    .image_scale(ImageScale::Small),
                            )
                    })
                    .accessibility_value(title)
                    .on_press(move |_| is_open.set(true)),
            )
    }
}

#[derive(PartialEq)]
struct LicenseList {
    selection: State<usize>,
    is_open: State<bool>,
}

const LICENSE_HEIGHT: f32 = 24.0;

impl Component for LicenseList {
    fn render(&self) -> impl IntoElement {
        let (mut selection, mut is_open) = (self.selection, self.is_open);
        let search = use_state(String::new);
        let mut highlighted = use_state(|| Some(*selection.peek()));
        let last_search = use_hook(|| Rc::new(std::cell::RefCell::new(String::new())));
        use_side_effect(move || {
            let search = search.read().clone();
            if last_search.replace(search.clone()) != search {
                highlighted.set(matching(&search).first().copied());
            }
        });
        let mut pick = move |license: usize| {
            selection.set_if_modified(license);
            is_open.set(false);
        };
        let scroll = use_scroll_controller();
        let matches = matching(&search.read());
        use_side_effect(move || {
            let matches = matching(&search.peek());
            let index = (*highlighted.read())
                .and_then(|license| matches.iter().position(|item| *item == license));
            if let Some(index) = index {
                let top = 10.0 + index as f32 * LICENSE_HEIGHT;
                // Later, because the effect would follow the scroll state it changes.
                spawn(async move { scroll.reveal_y(top, top + LICENSE_HEIGHT) });
            }
        });
        let palette = Palette::current();
        let is_active = palette.accent == Palette::system().accent;
        let rows = matches.iter().map(|&license| {
            let is_chosen = *selection.read() == license;
            let is_highlighted = is_active && *highlighted.read() == Some(license);
            let (ink, mark) = if is_highlighted {
                (palette.on_accent, palette.on_accent)
            } else {
                (palette.label, palette.accent)
            };
            rect()
                .key(license)
                .width(Size::fill())
                .height(Size::px(LICENSE_HEIGHT))
                .padding((0.0, 5.0))
                .corner_radius(6.0)
                .direction(Direction::Horizontal)
                .maybe(is_highlighted, |row| {
                    row.background(color(palette.selected_content))
                })
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt(LICENSES[license])
                .a11y_builder(move |node| node.set_selected(is_chosen))
                .on_press(move |_| pick(license))
                .child(
                    rect()
                        .width(Size::px(23.0))
                        .height(Size::fill())
                        .main_align(Alignment::Center)
                        .maybe_child(
                            is_chosen
                                .then(|| Image::system(Symbol::Named("checkmark")).color(mark)),
                        ),
                )
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .main_align(Alignment::Center)
                        .child(Text::new(LICENSES[license]).color(color(ink)))
                        .child(
                            rect()
                                .position(Position::new_absolute().bottom(0.0).left(0.0))
                                .width(Size::fill())
                                .height(Size::px(1.0))
                                .background_style(FormStyle::tengen().separator),
                        ),
                )
                .into_element()
        });
        let field = TextField::new(search, "Search")
            .style(|style| TextFieldStyle {
                text_align: TextAlign::End,
                ..style
            })
            .auto_focus(true)
            .on_submit(move |_| {
                if let Some(license) = *highlighted.peek() {
                    pick(license);
                }
            });
        let is_empty = matches.is_empty();
        let list = ScrollView::new()
            .controller(scroll)
            .expanded()
            .child(rect().width(Size::fill()).padding(10.0).children(rows));
        rect()
            .expanded()
            // shortcut: the field keeps the key presses, so the arrows move on release; use its key hook when the kit has one.
            .on_global_key_up(move |event: Event<KeyboardEventData>| {
                let offset = match event.key {
                    Key::Named(NamedKey::ArrowDown) => 1,
                    Key::Named(NamedKey::ArrowUp) => -1,
                    _ => return,
                };
                let matches = matching(&search.peek());
                let index = highlighted
                    .peek()
                    .and_then(|license| matches.iter().position(|item| *item == license))
                    .unwrap_or(0);
                let next = index
                    .saturating_add_signed(offset)
                    .min(matches.len().max(1) - 1);
                if let Some(license) = matches.get(next) {
                    highlighted.set(Some(*license));
                }
            })
            .child(rect().width(Size::fill()).padding(10.0).child(field))
            .child(
                rect()
                    .expanded()
                    .background(color(palette.content_background))
                    .child(if is_empty {
                        ContentUnavailableView::search(&search.read()).into_element()
                    } else {
                        list.into_element()
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use bk::testing::TestWindow;
    use torin::prelude::Size2D;

    use super::*;
    use crate::controls::testing::{release, settle};

    thread_local!(static CHOICE: Cell<(usize, bool)> = const { Cell::new((0, true)) });

    #[test]
    fn the_arrows_move_in_the_found_licenses_and_return_picks() {
        let app = Application::new("local.licenses").window("Licenses", || {
            let (selection, is_open) = (use_state(|| 0), use_state(|| true));
            CHOICE.set((*selection.read(), *is_open.read()));
            LicenseList { selection, is_open }
        });
        let mut window = TestWindow::new(app, Size2D::new(220.0, 300.0));
        settle(&mut window);
        window.runner.write_text("BSD");
        settle(&mut window);
        release(&mut window, NamedKey::ArrowUp);
        release(&mut window, NamedKey::ArrowDown);
        window.runner.press_key(Key::Named(NamedKey::Enter));
        settle(&mut window);
        let (license, is_open) = CHOICE.get();
        assert_eq!((LICENSES[license], is_open), ("bsd-3", false));
    }

    #[test]
    fn the_search_finds_licenses_in_any_case() {
        assert_eq!(matching("").len(), LICENSES.len());
        let found: Vec<_> = matching("BSD")
            .into_iter()
            .map(|index| LICENSES[index])
            .collect();
        assert_eq!(found, ["bsd", "bsd-3", "0bsd"]);
        assert!(matching("zlib").is_empty());
    }
}

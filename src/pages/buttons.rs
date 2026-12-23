use bk::buttons::ComboButton;
use bk::menu::MenuItem;
use bk::prelude::*;
use bk::views::toast::use_toasts;

use crate::layout::form_page;
use crate::page::Page;

#[derive(PartialEq)]
pub struct ButtonsPage;

impl Component for ButtonsPage {
    fn render(&self) -> impl IntoElement {
        form_page(
            Page::Buttons,
            "ComboButton, ComboButtonStyle::borderless",
            Some("A click on the button runs its action, and a click on the arrow opens its menu."),
            [("Regular", true), ("Flat", false)]
                .map(|(title, is_bordered)| Section::titled(title).child(row(is_bordered))),
        )
    }
}

fn row(is_bordered: bool) -> Element {
    let button = |shows_icon, shows_title| SplitButton {
        shows_icon,
        shows_title,
        is_bordered,
    };
    HStack::new()
        .width(Size::fill())
        .main_align(Alignment::Center)
        .spacing(12.0)
        .padding((6.0, 0.0))
        .child(button(true, false))
        .child(button(false, true))
        .child(button(true, true))
        .into_element()
}

/// SwiftUI's `Menu(primaryAction:)` in the button style, large: a button with a menu behind the arrow at its end.
#[derive(PartialEq)]
struct SplitButton {
    shows_icon: bool,
    shows_title: bool,
    is_bordered: bool,
}

impl Component for SplitButton {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let palette = Palette::current();
        let (shows_icon, shows_title, is_bordered) =
            (self.shows_icon, self.shows_title, self.is_bordered);
        let ink = if is_bordered {
            palette.label
        } else {
            palette.secondary_label
        };
        // Measured on SwiftUI's: before and after the label, and the gap after the icon.
        let (lead, trail, gap) = match (is_bordered, shows_title) {
            (true, true) => (14.0, 14.0, 2.0),
            (true, false) => (5.0, 5.0, 0.0),
            (false, true) => (8.0, 9.0, 4.0),
            (false, false) => (9.0, 10.0, 0.0),
        };
        let label = move || {
            HStack::new()
                .spacing(gap)
                .cross_align(Alignment::Center)
                .padding((0.0, trail, 0.0, lead))
                .maybe_child(shows_icon.then(|| Image::system(Symbol::Named("folder")).color(ink)))
                .maybe_child(shows_title.then(|| Text::new("Open")))
        };
        let arrow = move || {
            let part = rect().center();
            if is_bordered {
                let symbol = Image::system(Symbol::Named("chevron.down")).font_size(11.0);
                part.width(Size::px(27.0))
                    .padding((0.0, 1.0, 0.0, 0.0))
                    .child(symbol.color(ink))
            } else {
                let symbol = Image::system(Symbol::Named("chevron.compact.down")).font_size(8.0);
                part.width(Size::px(38.0))
                    .child(symbol.font_weight(SymbolWeight::Bold).color(ink))
            }
        };
        let items = (1..=3)
            .map(|item| MenuItem::action(item.to_string(), format!("Item {item}")))
            .collect();
        let split = ComboButton::new("Open", items)
            .label(label)
            .indicator(arrow)
            .size(ControlSize::Large)
            .style(move |style| {
                let style = ComboButtonStyle {
                    padding_x: 0.0,
                    menu_padding_x: 0.0,
                    separator_size: (1.0, 18.0),
                    separator: StateValue::new(ShapeStyle::Role(Role::SegmentDivider)),
                    ..style
                };
                if is_bordered {
                    style
                } else {
                    style.borderless()
                }
            })
            .on_press(move |()| toasts.show("Open pressed"))
            .on_activate(move |item: String| toasts.show(format!("Item {item} chosen")));
        rect()
            .maybe(!shows_title, |button| button.help("Open"))
            .child(split)
    }
}

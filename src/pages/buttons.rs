use bk::menu::{MenuItem, pop_up};
use bk::prelude::*;
use torin::prelude::Area;

use crate::controls::card;
use crate::layout::form_page;
use crate::page::Page;
use crate::toasts::use_toasts;

#[derive(PartialEq)]
pub struct ButtonsPage;

impl Component for ButtonsPage {
    fn render(&self) -> impl IntoElement {
        form_page(
            Page::Buttons,
            "Button, menu::pop_up, ButtonStyle::borderless",
            Some("A click on the button runs its action, and a click on the arrow opens its menu."),
            [("Regular", true), ("Flat", false)].map(|(title, is_bordered)| {
                Section::titled(title).illustration(card([row(is_bordered)]))
            }),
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
        let mut frame = use_state(Area::default);
        let palette = Palette::current();
        let (shows_icon, shows_title, is_bordered) =
            (self.shows_icon, self.shows_title, self.is_bordered);
        let ink = if is_bordered {
            palette.label
        } else {
            palette.secondary_label
        };
        // Measured on SwiftUI's: before and after the label, the arrow's part, and the gap after the icon.
        let (lead, trail, arrow_width, gap) = match (is_bordered, shows_title) {
            (true, true) => (14.0, 14.0, 28.0, 2.0),
            (true, false) => (5.0, 5.0, 28.0, 0.0),
            (false, true) => (8.0, 9.0, 38.0, 4.0),
            (false, false) => (9.0, 10.0, 38.0, 0.0),
        };
        let half = move |button: Button| {
            button
                .style(ButtonStyle::borderless)
                .style(move |style| ButtonStyle {
                    height: 28.0,
                    padding_x: 0.0,
                    shape: Shape::Rectangle,
                    background: if is_bordered {
                        style.background
                    } else {
                        StateValue::new(ShapeStyle::Clear)
                    },
                    ..style
                })
        };
        let label = move || {
            HStack::new()
                .spacing(gap)
                .cross_align(Alignment::Center)
                .padding((0.0, trail, 0.0, lead))
                .maybe_child(shows_icon.then(|| Image::system(Symbol::Named("folder")).color(ink)))
                .maybe_child(shows_title.then(|| Text::new("Open").color(color(ink))))
        };
        let arrow = move || {
            let symbol = if is_bordered {
                Image::system(Symbol::Named("chevron.down")).font_size(11.0)
            } else {
                Image::system(Symbol::Named("chevron.compact.down"))
                    .font_size(8.0)
                    .font_weight(SymbolWeight::Bold)
            };
            rect()
                .width(Size::px(arrow_width))
                .center()
                .child(symbol.color(ink))
        };
        let open_menu = move |()| {
            let items = (1..=3)
                .map(|item| MenuItem::action(item.to_string(), format!("Item {item}")))
                .collect();
            pop_up(items, *frame.peek(), move |item: String| {
                toasts.show(format!("Item {item} chosen"));
            });
        };
        let split = rect()
            .direction(Direction::Horizontal)
            .cross_align(Alignment::Center)
            .corner_radius(14.0)
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| frame.set_if_modified(event.area))
            .maybe(is_bordered, |split| {
                split.background(color(palette.control_background))
            })
            .child(
                half(Button::new("Open").label(label))
                    .on_press(move |_| toasts.show("Open pressed")),
            )
            .maybe_child(is_bordered.then(|| {
                rect()
                    .width(Size::px(1.0))
                    .height(Size::px(18.0))
                    .margin((0.0, -1.0, 0.0, 0.0))
                    .background(color(palette.segment_divider))
            }))
            .child(half(Button::new("Open Menu").label(arrow)).on_press(open_menu));
        rect()
            .maybe(!shows_title, |button| button.help("Open"))
            .child(split)
    }
}

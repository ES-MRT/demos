use bk::animation::use_reduced_motion;
use bk::prelude::*;
use torin::prelude::{Content, Position};

use crate::controls::{card, form_field, labeled};
use crate::layout::form_page;
use crate::page::Page;
use crate::symbols::SystemImage;
use crate::toasts::use_toasts;

/// SwiftUI's `.smooth`.
const SMOOTH: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.0,
};

#[derive(PartialEq)]
pub struct BannerPage;

impl Component for BannerPage {
    fn render(&self) -> impl IntoElement {
        let toasts = use_toasts();
        let is_shown = use_state(|| true);
        let title = use_state(|| "Metered connection: updates are paused".to_owned());
        let button = use_state(|| "Network Settings".to_owned());
        let has_button = use_state(|| true);
        let is_prominent = use_state(|| false);
        let no_button = !*has_button.read();
        let button_row = labeled(
            "Button",
            form_field(button, "Button").disabled(no_button),
            Some(mini_switch("Show Button", has_button).into_element()),
        );
        let form = form_page(
            Page::Banner,
            "safe_area_bar, Text, Button",
            Some(
                "The kit has no banner control. This one is a bar with a label and a button, held at the top of the page.",
            ),
            [Section::new().illustration(card([
                switch_row("Show Banner", is_shown, false),
                labeled("Title", form_field(title, "Title"), None),
                button_row,
                switch_row("Prominent Button", is_prominent, no_button),
            ]))],
        );
        rect().expanded().child(form).safe_area_bar(
            VerticalEdge::Top,
            Banner {
                is_shown: *is_shown.read(),
                title: title.read().clone(),
                button: if no_button {
                    String::new()
                } else {
                    button.read().clone()
                },
                is_prominent: *is_prominent.read(),
                on_press: Callback::new(move |()| toasts.show("Banner button clicked")),
            },
        )
    }
}

fn mini_switch(title: &'static str, on: State<bool>) -> Switch {
    Switch::new(title, on).size(ControlSize::Mini)
}

fn switch_row(title: &'static str, on: State<bool>, is_disabled: bool) -> Element {
    labeled(
        title,
        rect(),
        Some(mini_switch(title, on).disabled(is_disabled).into_element()),
    )
}

const HEIGHT: f32 = 41.0;

/// A message with a button in a bar that slides in from the top, and out.
#[derive(PartialEq)]
struct Banner {
    is_shown: bool,
    title: String,
    button: String,
    is_prominent: bool,
    on_press: Callback<(), ()>,
}

impl Component for Banner {
    fn render(&self) -> impl IntoElement {
        let target = f32::from(u8::from(self.is_shown));
        let shown = use_animated(target, SMOOTH);
        let opacity = use_animated_opacity(target, SMOOTH).clamp(0.0, 1.0);
        // With less motion the bar only fades, and its room goes once it is gone.
        let shown = match *use_reduced_motion().read() {
            true => f32::from(u8::from(opacity > 0.0)),
            false => shown,
        };
        if !self.is_shown && shown <= 0.0 {
            return rect().width(Size::fill()).into_element();
        }
        let palette = Palette::current();
        let is_prominent = self.is_prominent;
        let button = (!self.button.trim().is_empty()).then(|| {
            Button::new(self.button.clone())
                .style(move |style| match is_prominent {
                    true => style.bordered_prominent(),
                    false => style,
                })
                .on_press(self.on_press.clone())
        });
        let content = HStack::new()
            .width(Size::fill())
            .height(Size::px(HEIGHT - 1.0))
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(12.0)
            .padding((0.0, 16.0))
            .child(
                HStack::new()
                    .width(Size::flex(1.0))
                    .main_align(Alignment::Start)
                    .cross_align(Alignment::Center)
                    .spacing(8.0)
                    .child(SystemImage::new("info.circle"))
                    .child(Text::new(self.title.clone())),
            )
            .maybe_child(button);
        rect()
            .width(Size::fill())
            .height(Size::px(HEIGHT * shown))
            .overflow(Overflow::Clip)
            .child(
                rect()
                    .position(
                        Position::new_absolute()
                            .left(0.0)
                            .top(HEIGHT * (shown - 1.0)),
                    )
                    .width(Size::fill())
                    .height(Size::px(HEIGHT))
                    .opacity(opacity)
                    .interactive(self.is_shown)
                    .a11y_role(AccessibilityRole::Status)
                    .a11y_alt("Banner")
                    .background(color(palette.content_background))
                    .child(content)
                    .child(Divider::new()),
            )
            .into_element()
    }
}

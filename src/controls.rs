//! Controls of SwiftUI's grouped forms that the kit has no element for.

use bk::interaction::use_interaction;
use bk::prelude::*;
use ctdesign::LIST_GROUP;
use torin::prelude::{Content, Gaps};

use crate::symbols::SystemImage;

/// A label and what follows it to the trailing edge, as SwiftUI's `LabeledContent` and labelled `TextField`.
pub fn labeled(title: &'static str, field: impl IntoElement, trailing: Option<Element>) -> Element {
    HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.0)
        .child(Text::new(title))
        .child(rect().width(Size::flex(1.0)).offset_y(-1.0).child(field))
        .maybe_child(trailing)
        .into_element()
}

/// A label and a control that is taller than its text, which gives the row only a little more height.
pub fn control_row(title: &'static str, control: impl IntoElement) -> Element {
    lifted_row(title, -LIST_GROUP.control_overhang, control)
}

/// [`control_row`] for a control that starts `offset` points under the top of the label.
pub fn lifted_row(title: &'static str, offset: f32, control: impl IntoElement) -> Element {
    HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Start)
        .child(Text::new(title).width(Size::flex(1.0)))
        .child(
            rect()
                .margin(Gaps::new(offset, 0.0, 0.0, 0.0))
                .child(control),
        )
        .into_element()
}

/// A text field of a form row: no bezel, and its text at the trailing edge.
pub fn form_field(text: State<String>, prompt: &'static str) -> TextField {
    TextField::new(text, prompt).style(|style| TextFieldStyle {
        text_align: TextAlign::End,
        padding_x: 0.0,
        ..style.plain()
    })
}

/// SwiftUI's `Button(_:systemImage:)` in the borderless style: a grey symbol, with its title only when asked.
#[derive(Clone, PartialEq)]
pub struct BorderlessButton {
    title: &'static str,
    symbol: &'static str,
    shows_title: bool,
    is_disabled: bool,
    on_press: Callback<(), ()>,
}

impl BorderlessButton {
    pub fn new(
        title: &'static str,
        symbol: &'static str,
        on_press: impl Into<Callback<(), ()>>,
    ) -> Self {
        Self {
            title,
            symbol,
            shows_title: false,
            is_disabled: false,
            on_press: on_press.into(),
        }
    }

    pub fn title_and_icon(mut self) -> Self {
        self.shows_title = true;
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

impl Component for BorderlessButton {
    fn render(&self) -> impl IntoElement {
        let interaction = use_interaction();
        let palette = Palette::current();
        let ink = match (self.is_disabled, interaction.pressed()) {
            (true, _) => palette.tertiary_label,
            (false, true) => palette.label,
            (false, false) => palette.secondary_label,
        };
        let on_press = self.on_press.clone();
        let button = interaction
            .attach(rect(), !self.is_disabled)
            .direction(Direction::Horizontal)
            .cross_align(Alignment::Center)
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(self.title)
            .maybe(!self.is_disabled, |button| {
                button.on_press(move |_| on_press.call(()))
            })
            .child(SystemImage::new(self.symbol).color(ink))
            .maybe_child(self.shows_title.then(|| {
                rect()
                    .padding((0.0, 0.0, 0.0, 9.0))
                    .child(Text::new(self.title).color(color(ink)))
            }));
        let button = interaction.focus_ring(button, 4.0);
        rect().help(self.title).child(button)
    }
}

/// Waiting for the tests of the pages.
#[cfg(test)]
pub mod testing {
    use std::time::Duration;

    use bk::testing::TestWindow;

    pub fn settle(window: &mut TestWindow) {
        window.runner.poll_n(Duration::from_millis(1), 5);
    }
}

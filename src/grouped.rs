//! Parts of a grouped form for the windows and sheets that are not a page of the main window.

use bk::prelude::*;
use torin::prelude::Gaps;

use crate::layout::{control_palette, is_window_active};

/// A form with SwiftUI's room over the titles of its sections, which leaves less over the first one.
///
/// Show it with [`Scrolled`].
pub fn grouped_form(starts_with_title: bool) -> Form {
    const EXTRA: f32 = 20.0;
    Form::new().style(move |style| FormStyle {
        padding: [
            20.0 - if starts_with_title { EXTRA } else { 0.0 },
            20.0,
            20.0,
            20.0,
        ],
        header_padding: [
            style.header_padding[0] + EXTRA,
            style.header_padding[1],
            style.header_padding[2],
            style.header_padding[3],
        ],
        chevron: StateValue::new(ShapeStyle::Color(Rgba {
            a: 0.55,
            ..Palette::current().label
        })),
        chevron_size: style.chevron_size + 3.0,
        detail_font: Font {
            line_height: style.detail_font.line_height + 2,
            ..style.detail_font
        },
        ..style
    })
}

/// A form that scrolls. A scroller that is always shown takes its room from the margin, not from the form.
#[derive(PartialEq)]
pub struct Scrolled {
    pub form: Form,
    pub scroller: Option<ScrollController>,
    /// How far under the top the scroll view starts; the form stays where it would be without it.
    pub gap: f32,
}

impl Component for Scrolled {
    fn render(&self) -> impl IntoElement {
        let own = use_scroll_controller();
        let mut width = use_state(|| 0.0f32);
        let mut inner_width = use_state(|| 0.0f32);
        let scroller = *width.read() - *inner_width.read();
        let form = self.form.clone().style(move |style| FormStyle {
            padding: [
                style.padding[0],
                (style.padding[1] - scroller).max(0.0),
                style.padding[2],
                style.padding[3],
            ],
            ..style
        });
        rect()
            .expanded()
            .padding(Gaps::new(self.gap, 0.0, 0.0, 0.0))
            .on_sized(move |event: Event<SizedEventData>| width.set_if_modified(event.area.width()))
            .child(
                ScrollView::new()
                    .controller(self.scroller.unwrap_or(own))
                    .expanded()
                    .child(
                        rect()
                            .width(Size::fill())
                            .margin(Gaps::new(-self.gap, 0.0, 0.0, 0.0))
                            .on_sized(move |event: Event<SizedEventData>| {
                                inner_width.set_if_modified(event.area.width())
                            })
                            .child(form)
                            .environment(control_palette(Palette::system().label)),
                    ),
            )
    }
}

impl From<Form> for Scrolled {
    fn from(form: Form) -> Self {
        Self {
            form,
            scroller: None,
            gap: 0.0,
        }
    }
}

/// The bar of a window with a toolbar. SwiftUI's title fades more than Finder's, which the kit measured, in an
/// inactive window.
pub fn title_bar(title: &'static str) -> Titlebar {
    Titlebar::new()
        .title(title)
        .hairline(true)
        .style(|style| match is_window_active() {
            true => style,
            false => TitlebarStyle {
                title: StateValue::new(ShapeStyle::Role(Role::TertiaryLabel)),
                ..style
            },
        })
}

/// A section's title with a description under it.
pub fn described(title: &'static str, description: &'static str) -> VStack {
    VStack::new()
        .width(Size::fill())
        .cross_align(Alignment::Start)
        .spacing(2.0)
        .child(Text::new(title).font(HEADLINE))
        .child(
            Text::new(description)
                .font(CAPTION)
                .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
        )
}

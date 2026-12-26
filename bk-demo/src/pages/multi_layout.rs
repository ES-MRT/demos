use bk::prelude::*;
use ctdesign::TEXT_FIELD;
use torin::prelude::{Gaps, Position};

use super::split_views::under_bar;
use crate::layout::{StatusPage, is_window_active, run_demo_button};
use crate::page::{DemoWindow, Page};

/// Opens the demo of one tree of views with two layouts.
#[derive(PartialEq)]
pub struct MultiLayoutPage;

impl Component for MultiLayoutPage {
    fn render(&self) -> impl IntoElement {
        let open = use_open_window();
        StatusPage::new(Page::MultiLayout, "Position, Gaps, on_sized, use_animated")
            .note(
                "The kit keeps the state of a component that stays in the same place in the tree, so one \
                layout with two sets of values is enough. Type in the sidebar, then make the window \
                narrow: the text stays.",
            )
            .child(run_demo_button("Run the Demo", move |_| {
                open.open_value(DemoWindow::MultiLayout)
            }))
    }
}

/// A sidebar beside its content that moves under it in a narrow window.
#[derive(PartialEq)]
pub struct MultiLayoutDemo;

impl Component for MultiLayoutDemo {
    fn render(&self) -> impl IntoElement {
        let mut size = use_state(Size2D::default);
        let is_known = size.read().width > 0.0;
        // One tree for both layouts. A branch around the panes would make new ones and lose their state.
        let content = is_known.then(|| Panes { size: *size.read() });
        under_bar(
            Titlebar::new()
                .title("Multi-Layout View Demo")
                .shows_title(false)
                .hairline(true),
            rect()
                .expanded()
                .on_sized(move |event: Event<SizedEventData>| size.set_if_modified(event.area.size))
                .maybe_child(content),
        )
    }
}

#[derive(PartialEq)]
struct Panes {
    size: Size2D,
}

impl Component for Panes {
    fn render(&self) -> impl IntoElement {
        const MARGIN: f32 = 8.0;
        let Size2D { width, height, .. } = self.size;
        let compact = use_animated(
            f32::from(width <= 500.0),
            Animation::Spring {
                duration_ms: 500,
                bounce: 0.15,
            },
        );
        let mix = |wide: f32, narrow: f32| wide + (narrow - wide) * compact;
        rect()
            .expanded()
            .overflow(Overflow::Clip)
            .child(
                rect()
                    .expanded()
                    .padding(Gaps::new(
                        0.0,
                        0.0,
                        mix(0.0, 136.0).max(0.0),
                        mix(236.0, 0.0).max(0.0),
                    ))
                    .child(Pane {
                        is_on_glass: false,
                        title: "Content",
                        prompt: "Text in the content",
                    }),
            )
            .child(
                rect()
                    .position(
                        Position::new_absolute()
                            .left(MARGIN)
                            .top(mix(MARGIN, height - 120.0 - MARGIN)),
                    )
                    .child(
                        rect()
                            .width(Size::px(mix(220.0, width - 2.0 * MARGIN)))
                            .height(Size::px(mix(height - 2.0 * MARGIN, 120.0)))
                            .child(Pane {
                                is_on_glass: true,
                                title: "Sidebar",
                                prompt: "Text in the sidebar",
                            })
                            .glass_effect(
                                Glass::REGULAR,
                                Shape::RoundedRectangle {
                                    radius: 18.0,
                                    style: CornerStyle::Continuous,
                                },
                            ),
                    ),
            )
    }
}

#[derive(PartialEq)]
struct Pane {
    is_on_glass: bool,
    title: &'static str,
    prompt: &'static str,
}

impl Component for Pane {
    fn render(&self) -> impl IntoElement {
        let text = use_state(String::new);
        let focus = use_focus_state::<()>();
        let is_on_glass = self.is_on_glass;
        rect()
            .expanded()
            .center()
            .padding(16.0)
            .spacing(12.0)
            .child(
                Text::new(self.title)
                    .font(LARGE_TITLE)
                    .a11y_role(AccessibilityRole::Heading),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .max_width(Size::px(180.0))
                    // AppKit's ring, which goes away while the window is not in front.
                    .maybe(focus.get().is_some() && is_window_active(), |field| {
                        field.focus_ring(TEXT_FIELD.radius, bk::theme::resolved().focus_ring)
                    })
                    .child(
                        TextField::new(text, self.prompt)
                            .auto_focus(is_on_glass)
                            .style(move |style| TextFieldStyle {
                                // On glass AppKit fills the field instead of framing it.
                                background: match is_on_glass {
                                    true => StateValue::new(ShapeStyle::Color(Rgba {
                                        a: 0.06,
                                        ..Palette::current().label
                                    })),
                                    false => style.background,
                                },
                                border: StateValue::new(match is_on_glass {
                                    true => ShapeStyle::Clear,
                                    false => ShapeStyle::Role(Role::ControlBorder),
                                }),
                                ..style
                            })
                            .focused(focus, ()),
                    ),
            )
    }
}

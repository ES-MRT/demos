use bk::app::Shortcut;
use bk::gesture::{DragGesture, DragValue, use_gesture_state};
use bk::interaction::use_interaction;
use bk::prelude::*;
use torin::prelude::Position;

use super::split_views::cover;
use crate::layout::StatusPage;
use crate::page::Page;
use crate::symbols::SystemImage;

const SNAPPY: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.15,
};

/// A bar at the bottom that opens to a sheet with a click or a drag.
#[derive(PartialEq)]
pub struct BottomSheetPage;

impl Component for BottomSheetPage {
    fn render(&self) -> impl IntoElement {
        let mut is_open = use_state(|| false);
        let drag = use_gesture_state(None::<f32>);
        let mut available = use_state(|| 0.0f32);
        let motion = SheetMotion {
            available: *available.read(),
        };
        let open = *is_open.read();
        // The open part is what springs, not the height, so the sheet follows a window that changes its size at once.
        let progress = use_animated(
            motion.progress(motion.height(open, drag.get().unwrap_or_default())),
            if drag.get().is_some() {
                Animation::None
            } else {
                SNAPPY
            },
        );
        let height = SheetMotion::BAR + progress * (motion.full() - SheetMotion::BAR);
        let shown = progress.clamp(0.0, 1.0);
        let shape = Shape::UnevenRoundedRectangle {
            top_leading: 18.0 * shown,
            top_trailing: 18.0 * shown,
            bottom_leading: 0.0,
            bottom_trailing: 0.0,
            style: CornerStyle::Continuous,
        };
        let palette = Palette::current();
        rect()
            .expanded()
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| {
                available.set_if_modified(event.area.height())
            })
            .child(
                rect()
                    .expanded()
                    .padding((0.0, 0.0, SheetMotion::BAR, 0.0))
                    .interactive(!open)
                    .accessibility_hidden(open)
                    .child(
                        StatusPage::new(
                            Page::BottomSheet,
                            "DragGesture, GestureState, use_animated",
                        )
                        .note(
                            "The kit's sheet drops from the top of a window and cannot be dragged, so \
                            this one is built from a bar, a panel and a drag gesture. Click the bar or \
                            drag it up. Escape, a click outside, the Close button or a drag down \
                            closes it.",
                        ),
                    ),
            )
            .child(
                cover()
                    .layer(Layer::Overlay)
                    .background(Color::from_af32rgb(0.35 * shown, 0, 0, 0))
                    .interactive(open)
                    .on_pointer_press(move |_| is_open.set(false)),
            )
            .child(
                rect()
                    .position(Position::new_absolute().bottom(0.0).left(0.0))
                    .layer(Layer::Overlay)
                    .width(Size::fill())
                    .height(Size::px(height))
                    .background(color(palette.content_background))
                    .clip_shape(shape)
                    .border(
                        Border::new()
                            .width(1.0)
                            .alignment(BorderAlignment::Center)
                            .fill(color(palette.separator)),
                    )
                    .high_priority_gesture(
                        DragGesture::new()
                            .minimum_distance(5.0)
                            .updating(drag, |value, drag| *drag = Some(value.translation.1))
                            .on_ended(move |value: DragValue| {
                                let heading = value.translation.1 + value.velocity.1 * THROW_MS;
                                is_open.set_if_modified(motion.opens(open, heading));
                            }),
                    )
                    .child(
                        rect()
                            .width(Size::fill())
                            .opacity(1.0 - (progress * 3.0).clamp(0.0, 1.0))
                            // A drag that ends on the bar is no click.
                            .interactive(!open && drag.get().is_none())
                            .accessibility_hidden(open)
                            .child(PullUpBar { is_open }),
                    )
                    .maybe_child((shown > 0.0).then(|| {
                        cover()
                            .opacity(shown)
                            .interactive(open)
                            .accessibility_hidden(!open)
                            .child(Sheet { is_open })
                    })),
            )
    }
}

#[derive(PartialEq)]
struct PullUpBar {
    is_open: State<bool>,
}

impl Component for PullUpBar {
    fn render(&self) -> impl IntoElement {
        let mut is_open = self.is_open;
        let interaction = use_interaction();
        interaction.inner_focus_ring(
            interaction
                .attach(rect(), !*is_open.read())
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt("Pull Up Here")
                .accessibility_hint("Opens the bottom sheet")
                .width(Size::fill())
                .height(Size::px(SheetMotion::BAR))
                .center()
                .on_press(move |_| is_open.set(true))
                .child(Text::new("Pull Up Here").font(BODY).line_limit(1)),
        )
    }
}

#[derive(PartialEq)]
struct Sheet {
    is_open: State<bool>,
}

impl Component for Sheet {
    fn render(&self) -> impl IntoElement {
        let mut is_open = self.is_open;
        let palette = Palette::current();
        rect()
            .expanded()
            .center()
            .a11y_role(AccessibilityRole::Dialog)
            .a11y_alt("Bottom Sheet")
            .a11y_builder(|node| node.set_modal())
            .child(
                rect()
                    .a11y_role(AccessibilityRole::Image)
                    .a11y_alt("Pull down to close")
                    .child(
                        SystemImage::new("arrow.down")
                            .font(64.0)
                            .font_weight(SymbolWeight::Light)
                            .color(palette.secondary_label),
                    ),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(8.0).left(0.0))
                    .width(Size::fill())
                    .cross_align(Alignment::Center)
                    .child(
                        rect()
                            .width(Size::px(36.0))
                            .height(Size::px(5.0))
                            .corner_radius(2.5)
                            .background(color(palette.tertiary_label)),
                    ),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(12.0).right(12.0))
                    .child(
                        Button::new("Close")
                            .label(|| SystemImage::new("xmark").centered())
                            .style(ButtonStyle::glass)
                            .size(ControlSize::Large)
                            .style(|style| ButtonStyle {
                                height: 25.0,
                                shape: Shape::Circle,
                                padding_x: 0.0,
                                ..style
                            })
                            .disabled(!*is_open.read())
                            .keyboard_shortcut(Shortcut::CANCEL_ACTION)
                            .on_press(move |_| is_open.set(false))
                            .help("Close"),
                    ),
            )
    }
}

/// How far a drag would go on after its end, at the speed it had: that many milliseconds' worth.
pub const THROW_MS: f32 = 250.0;

/// The height of the panel, from the bar at rest to the open sheet. A drag down is positive.
#[derive(Clone, Copy)]
struct SheetMotion {
    available: f32,
}

impl SheetMotion {
    const BAR: f32 = 46.0;

    fn full(self) -> f32 {
        (self.available - 60.0).max(Self::BAR + 1.0)
    }

    fn height(self, is_open: bool, drag: f32) -> f32 {
        let rest = if is_open { self.full() } else { Self::BAR };
        (rest - drag).clamp(Self::BAR, self.full())
    }

    fn progress(self, height: f32) -> f32 {
        (height - Self::BAR) / (self.full() - Self::BAR)
    }

    /// Whether the sheet ends open when a drag is heading for this distance.
    fn opens(self, is_open: bool, drag: f32) -> bool {
        self.progress(self.height(is_open, drag)) > 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::split_views::driver::{click, drag, label, open, press};

    #[test]
    fn a_drag_moves_the_sheet_between_the_bar_and_its_full_height() {
        let motion = SheetMotion { available: 560.0 };
        assert_eq!(motion.height(false, 0.0), 46.0);
        assert_eq!(motion.height(false, 100.0), 46.0);
        assert_eq!(motion.height(false, -100.0), 146.0);
        assert_eq!(motion.height(true, -100.0), 500.0);
        assert_eq!(motion.progress(500.0), 1.0);
        assert_eq!(SheetMotion { available: 0.0 }.progress(46.0), 0.0);
    }

    #[test]
    fn a_drag_past_the_middle_changes_the_sheet() {
        let motion = SheetMotion { available: 560.0 };
        assert!(!motion.opens(false, -200.0));
        assert!(motion.opens(false, -240.0));
        assert!(motion.opens(true, 200.0));
        assert!(!motion.opens(true, 240.0));
    }

    #[test]
    fn a_click_and_a_drag_open_the_sheet_and_escape_closes_it() {
        let mut window = open(|| BottomSheetPage.into_element(), 700.0);
        let top = |window: &_| label(window, "Pull Up Here").map(|(_, y)| y).unwrap();
        let rest = top(&window);
        assert!(rest > 600.0);
        click(&mut window, "Pull Up Here");
        assert!(top(&window) < 150.0);
        press(&mut window, NamedKey::Escape);
        assert_eq!(top(&window), rest);
        drag(&mut window, (350.0, rest), (0.0, -400.0));
        assert!(top(&window) < 150.0);
        drag(&mut window, (350.0, 300.0), (0.0, 350.0));
        assert_eq!(top(&window), rest);
        // Back on the bar, the end of a drag is no click.
        drag(&mut window, (350.0, rest), (0.0, -30.0));
        assert_eq!(top(&window), rest);
        click(&mut window, "Pull Up Here");
        window.runner.click_cursor((350.0, 60.0));
        crate::pages::split_views::driver::settle(&mut window);
        assert_eq!(top(&window), rest);
    }
}

use bk::interaction::use_interaction;
use bk::prelude::*;
use bk::views::group::GroupBox;
use torin::prelude::Position;

use crate::layout::{PageHeader, PageNote};
use crate::page::Page;
use crate::symbols::SystemImage;

const UNITS: [&str; 3] = ["Points", "Pixels", "Scaled Points"];

/// A form whose width slows down after a threshold instead of stopping at once.
#[derive(PartialEq)]
pub struct ClampPage;

impl Component for ClampPage {
    fn render(&self) -> impl IntoElement {
        let maximum = use_state(|| 400i64);
        let threshold = use_state(|| 300i64);
        let unit = use_state(|| 2usize);
        let mut available = use_state(|| 0.0f32);
        let points_per_unit = match *unit.read() {
            0 => 1.0,
            1 => 1.0 / *Platform::get().current_window().scale_factor.read() as f32,
            _ => bk::theme::resolved().text_size,
        };
        let width = clamped(
            *available.read(),
            *maximum.read() as f32 * points_per_unit,
            *threshold.read() as f32 * points_per_unit,
        );
        let number = |title: &'static str, value: State<i64>| {
            Row::new(title).control(NumberField {
                title,
                value,
                maximum: 10_000,
                step: 10,
                page_step: 100,
            })
        };
        let form = Form::new()
            .section(
                Section::new()
                    .row(number("Maximum Width", maximum))
                    .row(number("Tightening Threshold", threshold))
                    .row(
                        Row::new("Unit").control(
                            UNITS
                                .into_iter()
                                .fold(PopUpButton::new("Unit", unit), PopUpButton::item),
                        ),
                    ),
            )
            .style(|style| FormStyle {
                padding: [20.0, 0.0, 20.0, 0.0],
                ..style
            });
        ScrollView::new().child(
            rect()
                .width(Size::fill())
                .padding(20.0)
                .spacing(20.0)
                .cross_align(Alignment::Center)
                .on_sized(move |event: Event<SizedEventData>| {
                    available.set_if_modified(event.area.width() - 40.0)
                })
                .child(PageHeader(Page::Clamp))
                .child(
                    rect()
                        // Keeps the controls usable when the maximum is tiny.
                        .width(Size::px(width.max(280.0)))
                        .child(form),
                )
                .child(
                    rect()
                        .width(Size::fill())
                        .max_width(Size::px(560.0))
                        .child(GroupBox::new(None).child(rect().padding(6.0).child(PageNote {
                            elements: "Size, Form, TextField",
                            note: Some(
                                "A maximum width of the kit stops at once. This page slows down after the \
                                threshold. macOS does not scale text in apps, so scaled points \
                                are the same as points.",
                            ),
                        }))),
                ),
        )
    }
}

/// The full width up to a threshold, then ever less of it, up to the maximum. A cubic ease-out over three times the
/// remaining distance starts at slope 1, so there is no jump at the threshold.
fn clamped(available: f32, maximum: f32, threshold: f32) -> f32 {
    if threshold >= maximum {
        return available.min(maximum);
    }
    if available <= threshold {
        return available;
    }
    let distance = maximum - threshold;
    let rest = 1.0 - ((available - threshold) / (3.0 * distance)).min(1.0);
    threshold + distance * (1.0 - rest * rest * rest)
}

/// A whole number to type or step. On the arrows Up and Down take one step, Page Up and Page Down a larger one.
// shortcut: the arrow keys work on the arrows, not in the text, whose keys the kit's field keeps to itself, move them when TextField has on_navigate
#[derive(PartialEq)]
struct NumberField {
    title: &'static str,
    value: State<i64>,
    maximum: i64,
    step: i64,
    page_step: i64,
}

impl Component for NumberField {
    fn render(&self) -> impl IntoElement {
        let (mut value, maximum) = (self.value, self.maximum);
        let (step, page_step) = (self.step, self.page_step);
        let mut text = use_state(|| value.peek().to_string());
        use_side_effect(move || text.set_if_modified(value.read().to_string()));
        let focus = use_focus_state::<()>();
        let is_focused = focus.get().is_some();
        // What is no number goes back to the last one.
        let mut commit = move || {
            if let Ok(typed) = text.peek().trim().parse::<i64>() {
                value.set_if_modified(typed.clamp(0, maximum));
            }
            let shown = value.peek().to_string();
            text.set_if_modified(shown);
        };
        use_side_effect_with_deps(&is_focused, move |focused| {
            if !focused {
                commit();
            }
        });
        let by = move |change: i64| {
            let new = (*value.peek() + change).clamp(0, maximum);
            value.set_if_modified(new);
        };
        let palette = Palette::current();
        let arrows = use_interaction();
        let arrow = |symbol: &'static str, label: &'static str, change: i64| {
            let mut by = by;
            rect()
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt(label)
                .width(Size::fill())
                .height(Size::px(12.0))
                .center()
                .on_press(move |_| by(change))
                .child(
                    SystemImage::new(symbol)
                        .font(9.0)
                        .font_weight(SymbolWeight::Semibold)
                        .color(palette.secondary_label)
                        .centered(),
                )
        };
        let mut key_step = by;
        let current = *value.read();
        let field = rect()
            .position(Position::new_absolute().top(-5.0).left(1.0))
            .width(Size::px(82.0))
            .height(Size::px(26.0))
            .corner_radius(6.0)
            .background(color(palette.text_background))
            .border(
                Border::new()
                    .width(if is_focused { 3.0 } else { 1.0 })
                    .alignment(if is_focused {
                        BorderAlignment::Outer
                    } else {
                        BorderAlignment::Inner
                    })
                    .fill(color(if is_focused {
                        palette.ring_accent
                    } else {
                        Rgba {
                            a: 0.08,
                            ..palette.label
                        }
                    })),
            )
            .child(
                TextField::new(text, self.title)
                    .width(Size::px(52.0))
                    .style(|style| TextFieldStyle {
                        height: 26.0,
                        padding_x: 1.0,
                        text_align: TextAlign::End,
                        ..style.plain()
                    })
                    .on_submit(move |_| commit())
                    .focused(focus, ()),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(1.0).right(4.0))
                    .child(
                        arrows.inner_focus_ring(
                            arrows
                                .attach(rect(), true)
                                .a11y_role(AccessibilityRole::SpinButton)
                                .a11y_alt(self.title)
                                .a11y_builder(move |node| node.set_numeric_value(current as f64))
                                .on_key_down(move |event: Event<KeyboardEventData>| {
                                    if let Some(change) = stepped(&event.key, step, page_step) {
                                        event.stop_propagation();
                                        event.prevent_default();
                                        key_step(change);
                                    }
                                })
                                .width(Size::px(14.0))
                                .height(Size::px(24.0))
                                .child(arrow("chevron.up", "increase", step))
                                .child(
                                    rect()
                                        .position(Position::new_absolute().top(12.0).left(0.0))
                                        .width(Size::fill())
                                        .height(Size::px(1.0))
                                        .background(color(palette.separator)),
                                )
                                .child(arrow("chevron.down", "decrease", -step)),
                        ),
                    ),
            );
        // The field reaches past the frame that the row measures, as in SwiftUI.
        rect()
            .width(Size::px(82.0))
            .height(Size::px(20.0))
            .child(field)
    }
}

fn stepped(key: &Key, step: i64, page_step: i64) -> Option<i64> {
    match key {
        Key::Named(NamedKey::ArrowUp) => Some(step),
        Key::Named(NamedKey::ArrowDown) => Some(-step),
        Key::Named(NamedKey::PageUp) => Some(page_step),
        Key::Named(NamedKey::PageDown) => Some(-page_step),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_threshold_past_the_maximum_only_limits() {
        assert_eq!(clamped(350.0, 400.0, 500.0), 350.0);
        assert_eq!(clamped(900.0, 400.0, 500.0), 400.0);
        assert_eq!(clamped(900.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn the_width_follows_then_slows_then_stops() {
        let at = |available| clamped(available, 400.0, 300.0);
        assert_eq!(at(250.0), 250.0);
        assert!((at(301.0) - 301.0).abs() < 0.02);
        assert!(at(400.0) > 350.0 && at(400.0) < 400.0);
        assert_eq!(at(600.0), 400.0);
        assert_eq!(at(5000.0), 400.0);
    }
}

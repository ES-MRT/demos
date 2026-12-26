use bk::prelude::*;
use bk::views::group::GroupBox;

use crate::layout::{PageHeader, PageNote};
use crate::page::Page;

const UNITS: [&str; 3] = ["Points", "Pixels", "Scaled Points"];

/// A form whose width slows down after a threshold instead of stopping at once.
#[derive(PartialEq)]
pub struct ClampPage;

impl Component for ClampPage {
    fn render(&self) -> impl IntoElement {
        let maximum = use_state(|| 400.0f64);
        let threshold = use_state(|| 300.0f64);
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
        let number = |title: &'static str, value: State<f64>| {
            Row::new(title).control(
                rect()
                    .height(Size::px(24.0))
                    .margin((-4.0, 0.0, 0.0, 0.0))
                    .child(
                        NumberField::new(title, value)
                            .range(0.0..=10_000.0)
                            .step(10.0)
                            .page_step(100.0),
                    ),
            )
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

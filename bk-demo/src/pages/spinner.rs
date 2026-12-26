use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

use bk::app::use_timeline;
use bk::canvas::{Canvas, CanvasContext};
use bk::prelude::*;
use skia_safe::{Paint, PaintCap};

use crate::layout::{PageNote, note_box};
use crate::page::Page;

#[derive(PartialEq)]
pub struct SpinnerPage;

impl Component for SpinnerPage {
    fn render(&self) -> impl IntoElement {
        rect().expanded().center().child(
            VStack::new()
                .height(Size::fill())
                .width(Size::fill())
                .max_width(Size::px(600.0))
                .padding(20.0)
                .spacing(24.0)
                .cross_align(Alignment::Center)
                .child(Spacer::new())
                .child(
                    VStack::new()
                        .spacing(8.0)
                        .cross_align(Alignment::Center)
                        .child(LargeSpinner)
                        .child(Text::new(Page::Spinner.title()).font(LARGE_TITLE).bold(true))
                        .child(
                            Text::new(Page::Spinner.summary())
                                .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
                        ),
                )
                .child(Spacer::new())
                .child(note_box(PageNote {
                    elements: "Canvas, use_timeline",
                    note: Some(
                        "The kit has spinners up to 32 points, so this one is drawn here. It keeps turning when Reduce Motion is on, as the system's does.",
                    ),
                })),
        )
    }
}

const SIZE: f32 = 64.0;
const SPOKES: u8 = 8;
/// The steps of one turn.
const FRAMES: u32 = 64;

/// macOS's largest spinner at twice its size. It says that work goes on, so Reduce Motion does not stop it.
#[derive(PartialEq)]
struct LargeSpinner;

impl Component for LargeSpinner {
    fn render(&self) -> impl IntoElement {
        let turn = Duration::from_millis(ctdesign::PROGRESS.spinner_ms);
        let started = use_hook(Instant::now);
        use_timeline(true, turn / FRAMES);
        let turned = started.elapsed().as_secs_f32() / turn.as_secs_f32();
        let frame = (turned * FRAMES as f32) as u32 % FRAMES;
        let phase = (frame * u32::from(SPOKES)) as f32 / FRAMES as f32;
        let ink = Palette::current().label;
        let mut hasher = DefaultHasher::new();
        (frame, [ink.r, ink.g, ink.b].map(f32::to_bits)).hash(&mut hasher);
        rect()
            .width(Size::px(SIZE))
            .height(Size::px(SIZE))
            .a11y_role(AccessibilityRole::ProgressIndicator)
            .a11y_alt("Loading")
            .child(Canvas::new(
                hasher.finish(),
                move |context: &mut CanvasContext| {
                    let canvas = context.canvas;
                    let mut paint = Paint::default();
                    paint
                        .set_anti_alias(true)
                        .set_stroke(true)
                        .set_stroke_width(8.0)
                        .set_stroke_cap(PaintCap::Round);
                    canvas.save();
                    canvas.translate((SIZE / 2.0, SIZE / 2.0));
                    for spoke in 0..SPOKES {
                        let a = opacity(spoke, phase);
                        paint.set_color(color(Rgba { a, ..ink }));
                        canvas.draw_line((0.0, -28.0), (0.0, -16.0), &paint);
                        canvas.rotate(-360.0 / f32::from(SPOKES), None);
                    }
                    canvas.restore();
                },
            ))
    }
}

/// How dark a spoke is: the first one the most, and each one behind it a step less.
fn opacity(spoke: u8, phase: f32) -> f32 {
    let behind = (f32::from(spoke) + phase).rem_euclid(f32::from(SPOKES));
    0.27 - 0.033 * behind
}

#[cfg(test)]
mod tests {
    use super::{SPOKES, opacity};

    #[test]
    fn the_spokes_fade_and_never_vanish() {
        assert_eq!(opacity(0, 0.0), 0.27);
        assert!(opacity(1, 0.0) < opacity(0, 0.0));
        assert!((0..SPOKES).all(|spoke| (0.0..=0.27).contains(&opacity(spoke, 7.9))));
    }
}

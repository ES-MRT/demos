//! A picture that leaves its bubble, fills the window and goes back.

use std::cell::Cell;
use std::rc::Rc;

use bk::canvas::{Canvas as CanvasView, CanvasContext};
use bk::prelude::*;
use skia_safe::{Canvas, Rect as SkRect};

use super::landscape;
use super::motion;
use super::store::{Content, Director};
use crate::ideas::picture::{opacity, rgb, rounded, solid};

/// Where the picture in question belongs in the window, and whether it is on its way back there.
#[derive(Clone)]
pub struct Place {
    pub frame: Rc<Cell<SkRect>>,
    pub returning: State<Option<u64>>,
}

impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.frame, &other.frame) && self.returning == other.returning
    }
}

/// The picture on its way, and how much of it: 1 fills the window.
///
/// The view that stays calls this, since a new view has nowhere to come from.
pub fn use_zoom(director: &Director, mut returning: State<Option<u64>>) -> Option<(u64, f32)> {
    let zoomed = {
        let store = director.store.read();
        store.zoomed.and_then(|id| {
            let messages = &store.current()?.messages;
            match messages.iter().find(|message| message.id == id)?.content {
                Content::Picture(number) => Some((id, number)),
                _ => None,
            }
        })
    };
    let last = use_hook(|| Rc::new(Cell::new(None)));
    if zoomed.is_some() {
        last.set(zoomed);
    }
    let share = use_animated(f32::from(u8::from(zoomed.is_some())), Animation::None);
    let is_moving = zoomed.is_some() || share != 0.0;
    let shown = last.get().filter(|_| is_moving);
    let id = use_reactive(&shown.map(|(id, _)| id));
    use_side_effect(move || returning.set_if_modified(*id.read()));
    shown.map(|(_, number)| (number, share))
}

/// The picture over the conversation, which covers its place in the dark.
#[derive(PartialEq)]
pub struct Zoom {
    pub director: Director,
    pub place: Place,
    pub number: u64,
    pub share: f32,
    /// The title bar, which the dark covers and the picture does not.
    pub top: f32,
}

impl Component for Zoom {
    fn render(&self) -> impl IntoElement {
        let is_open = self.director.store.read().zoomed.is_some();
        let (director, frame) = (self.director.clone(), self.place.frame.clone());
        let (number, share, top) = (self.number, self.share, self.top);
        rect()
            .expanded()
            .maybe(is_open, |view| {
                view.a11y_role(AccessibilityRole::Button)
                    .a11y_alt("Close Picture")
                    .on_press(move |_| {
                        director.animate(motion::ZOOM, |store| store.zoomed = None);
                    })
            })
            .interactive(is_open)
            .child(CanvasView::new(
                u64::from(share.to_bits()),
                move |context: &mut CanvasContext| {
                    // The picture's own place counts from the window's corner.
                    let canvas = context.canvas;
                    let window = canvas.local_to_device_as_3x3().map_point((0.0, 0.0));
                    let home = frame
                        .get()
                        .with_offset((-window.x / context.scale, -window.y / context.scale));
                    draw(
                        canvas,
                        number,
                        share,
                        home,
                        (context.width, context.height),
                        top,
                    );
                },
            ))
    }
}

/// The picture `share` of the way from `home` to the middle of a window of `size` under `top`.
fn draw(
    canvas: &Canvas,
    number: u64,
    share: f32,
    home: SkRect,
    (width, height): (f32, f32),
    top: f32,
) {
    let night = opacity(rgb(0.0, 0.0, 0.0), 0.82 * share.clamp(0.0, 1.0));
    canvas.draw_rect(SkRect::from_wh(width, height), &solid(night));
    let away = fitted(SkRect::new(0.0, top, width, height).with_inset((36.0, 36.0)));
    let between = |from: f32, to: f32| from + (to - from) * share;
    let place = SkRect::new(
        between(home.left, away.left),
        between(home.top, away.top),
        between(home.right, away.right),
        between(home.bottom, away.bottom),
    );
    if place.is_empty() {
        return;
    }
    canvas.save();
    canvas.clip_path(&rounded(place, [16.0; 4]), None, true);
    canvas.translate((place.left, place.top));
    landscape::draw(canvas, number, place.width(), place.height());
    canvas.restore();
}

/// The largest place of 3 by 2 in the middle of `room`.
fn fitted(room: SkRect) -> SkRect {
    let width = room.width().min(room.height() * 1.5).max(0.0);
    let height = width / 1.5;
    SkRect::from_xywh(
        room.center_x() - width / 2.0,
        room.center_y() - height / 2.0,
        width,
        height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ideas::picture::{picture, write_png};

    #[test]
    fn a_picture_goes_from_its_place_to_the_middle() {
        let away = fitted(SkRect::new(36.0, 88.0, 604.0, 604.0));
        assert_eq!((away.left, away.width()), (36.0, 568.0));
        assert!((away.center_y() - 346.0).abs() < 0.01);
        let home = SkRect::from_xywh(20.0, 249.0, 240.0, 160.0);
        std::fs::create_dir_all("build/art/messages").unwrap();
        for share in [0.0, 0.5, 1.0] {
            let image = picture((640.0, 640.0), 1.0, |canvas| {
                canvas.clear(rgb(1.0, 1.0, 1.0));
                draw(canvas, 5, share, home, (640.0, 640.0), 52.0);
            })
            .unwrap();
            write_png(&image, &format!("build/art/messages/zoom-{share}.png"));
            let pixels = image.peek_pixels().unwrap();
            // Beside the picture it is white at first and nearly black in the end.
            let beside = pixels.get_color((10, 630)).r();
            assert_eq!(beside, [255, 150, 46][(share * 2.0) as usize]);
        }
    }
}

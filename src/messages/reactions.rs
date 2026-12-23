//! Six reactions on glass that pop up one after the other.

use bk::animation::use_reduced_motion;
use bk::menu::{MenuIcon, MenuItem};
use bk::prelude::*;
use skia_safe::{Color4f, EncodedImageFormat};
use torin::prelude::{Direction, Position};

use super::bubble::{PINK, draw_symbol, on_glass};
use super::keyframes::{Keyframe, LINEAR, Timeline, Track, use_keyframes};
use super::motion;
use super::store::{Director, Reaction};
use crate::ideas::picture::{Spring, picture};
use crate::symbols::SystemImage;

const SIZE: (f32, f32) = (212.0, 42.0);

#[derive(PartialEq)]
pub struct ReactionPicker {
    pub id: u64,
    pub chosen: Option<Reaction>,
    pub is_mine: bool,
    /// From 0, closed, to 1.
    pub open: f32,
    /// Its room to the side of who wrote the message, and its top.
    pub corner: (f32, f32),
    pub director: Director,
}

impl Component for ReactionPicker {
    fn render(&self) -> impl IntoElement {
        let scale = 0.4 + 0.6 * self.open;
        let (width, height) = (SIZE.0 * scale, SIZE.1 * scale);
        let place = |position: Position, side: f32| match self.is_mine {
            true => position.right(side),
            false => position.left(side),
        };
        let buttons = Reaction::ALL
            .into_iter()
            .enumerate()
            .map(|(index, reaction)| {
                ReactionButton {
                    reaction,
                    is_chosen: self.chosen == Some(reaction),
                    delay: index as f64 * 0.035,
                    id: self.id,
                    director: self.director.clone(),
                }
                .into_element()
            });
        let row = rect()
            .position(place(Position::new_absolute().bottom(0.0), 0.0))
            .width(Size::px(SIZE.0))
            .height(Size::px(SIZE.1))
            .direction(Direction::Horizontal)
            .padding(5.0)
            .spacing(2.0)
            .transform_origin(if self.is_mine {
                TransformOrigin::bottom_right()
            } else {
                TransformOrigin::bottom_left()
            })
            .scale(scale)
            .opacity(self.open.clamp(0.0, 1.0))
            .children(buttons);
        let top = self.corner.1 + SIZE.1 - height;
        rect()
            .position(place(Position::new_absolute().top(top), self.corner.0))
            .layer(Layer::Relative(1))
            .on_press(|event: Event<PressEventData>| event.stop_propagation())
            .child(
                rect()
                    .width(Size::px(width))
                    .height(Size::px(height))
                    .child(row)
                    .glass_effect(Glass::REGULAR, Shape::Capsule),
            )
    }
}

#[derive(PartialEq)]
struct ReactionButton {
    reaction: Reaction,
    is_chosen: bool,
    delay: f64,
    id: u64,
    director: Director,
}

impl Component for ReactionButton {
    fn render(&self) -> impl IntoElement {
        let (reaction, id, delay) = (self.reaction, self.id, self.delay);
        let is_still = *use_reduced_motion().read();
        let mut is_shown = use_state(|| is_still);
        use_side_effect(move || is_shown.set_if_modified(true));
        let mut is_hovered = use_state(|| false);
        let shown = usize::from(*is_shown.read());
        let [share] = use_keyframes(shown, [shown as f64], || {
            // `MessageMotion.pop.delay(delay)`.
            let pop = Spring {
                duration: 0.38,
                bounce: 0.45,
            };
            Timeline([Track::new(
                0.0,
                [
                    Keyframe::Linear(0.0, delay, LINEAR),
                    Keyframe::Spring(1.0, 0.9, pop),
                ],
            )])
        });
        let share = share as f32;
        let size = if *is_hovered.read() && !is_still {
            1.25
        } else {
            1.0
        };
        let size = use_animated(size, Animation::None);
        let ink = match reaction {
            _ if self.is_chosen => Rgba::rgb8(0xff, 0xff, 0xff),
            Reaction::Heart => PINK,
            _ => on_glass(),
        };
        let director = self.director.clone();
        let button = rect()
            .width(Size::px(32.0))
            .height(Size::px(32.0))
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(reaction.title())
            .a11y_focusable(true)
            .on_press(move |event: Event<PressEventData>| {
                event.stop_propagation();
                let name = director.store.peek().selection;
                director.animate(motion::POP, |store| store.react(name, id, reaction));
            })
            .on_hover(move |is_over| {
                with_animation(motion::SNAPPY, || is_hovered.set(is_over));
            })
            .child(
                rect()
                    .width(Size::px(32.0))
                    .height(Size::px(32.0))
                    .corner_radius(16.0)
                    .center()
                    .maybe(self.is_chosen, |button| {
                        button.background(bk::theme::color(Palette::system().accent))
                    })
                    .scale((0.2 + 0.8 * share) * size)
                    .opacity(share.clamp(0.0, 1.0))
                    .child(
                        SystemImage::new(reaction.symbol())
                            .font(15.0)
                            .font_weight(SymbolWeight::Semibold)
                            .color(ink),
                    ),
            );
        // The two take the same events, and on one view the later would replace the other.
        rect().help(reaction.title()).child(button)
    }
}

/// A reaction in the menu of a bubble.
pub fn menu_item(reaction: Reaction) -> MenuItem {
    let item = MenuItem::action(reaction.title(), reaction.title());
    let label = Palette::current().label;
    let color = Color4f::new(label.r, label.g, label.b, label.a);
    // The kit's menus take pictures: the system's symbol, drawn once for a sharp screen.
    let icon = picture((16.0, 16.0), 2.0, |canvas| {
        let symbol = (reaction.symbol(), 13.0, SymbolWeight::Regular);
        draw_symbol(canvas, symbol, (8.0, 8.0).into(), color, 2.0);
    });
    match icon.and_then(|icon| icon.encode(None, EncodedImageFormat::PNG, None)) {
        Some(png) => item.with_icon(MenuIcon::Image(png.as_bytes().to_vec().into())),
        None => item,
    }
}

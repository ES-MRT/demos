//! The bubbles of a conversation over the field to answer in.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use bk::animation::use_reduced_motion;
use bk::app::use_animation_timeline;
use bk::canvas::{Canvas as CanvasView, CanvasContext};
use bk::prelude::*;
use skia_safe::Rect as SkRect;
use torin::prelude::Position;

use super::bubble::{Body, DOTS, Ink, Look, MARGIN, PICTURE, REPLAY, RowPainter, words};
use super::keyframes::use_keyframes;
use super::motion::{self, REST};
use super::phases::use_phases;
use super::reactions::ReactionPicker;
use super::replaced::use_replaced;
use super::store::{Content, Conversation, Director, Message, MessageEffect, Reaction, Receipt};
use super::zoom::Place;

/// The room at the sides of the conversation, and over and under it.
const SIDE: f32 = 20.0;
const EDGE: f32 = 16.0;
/// "Today" and the room under it.
const DAY: f32 = 13.0 + 8.0;
/// Between a bubble, its replay button and its receipt, whose lines are as tall as the button.
const SPACING: f32 = 3.0;

/// Where a message is. `top` counts from the top of the conversation, everything else from there.
#[derive(Clone, Debug, PartialEq)]
struct Placed {
    top: f32,
    height: f32,
    bubble: SkRect,
    replay: f32,
    receipt: f32,
    has_tail: bool,
}

/// Places every message in a conversation of `width`. `measure` gives the size of a text of at most some width.
fn place(
    talk: &Conversation,
    width: f32,
    measure: impl Fn(&str, f32) -> (f32, f32),
) -> (Vec<Placed>, f32) {
    let receipted = receipted(talk);
    let messages = &talk.messages;
    let room = (width - 2.0 * SIDE - 60.0).clamp(27.0, 420.0);
    let mut top = EDGE + DAY;
    let mut rows = Vec::with_capacity(messages.len());
    for (index, message) in messages.iter().enumerate() {
        let is_mine = message.is_mine;
        let is_other = |other: Option<&Message>| other.is_none_or(|other| other.is_mine != is_mine);
        let is_first = is_other(index.checked_sub(1).and_then(|index| messages.get(index)));
        let above = if is_first { 10.0 } else { 2.0 };
        let above = above
            + if message.reaction.is_some() {
                14.0
            } else {
                0.0
            };
        let (wide, tall) = match &message.content {
            Content::Typing => (62.0, 32.0),
            Content::Picture(_) => PICTURE,
            Content::Text(text) => {
                let (wide, tall) = measure(text, room - 26.0);
                (wide + 26.0, tall + 16.0)
            }
        };
        let left = if is_mine { width - SIDE - wide } else { SIDE };
        let replay = above + tall + SPACING;
        let mut bottom = above + tall;
        if message.effect.is_some() && !message.is_typing() {
            bottom += SPACING + REPLAY.1;
        }
        let receipt = bottom + SPACING;
        if receipted == Some(message.id) {
            bottom = receipt + REPLAY.1;
        }
        rows.push(Placed {
            top,
            height: bottom,
            bubble: SkRect::from_xywh(left, above, wide, tall),
            replay,
            receipt,
            has_tail: is_other(messages.get(index + 1)),
        });
        top += bottom;
    }
    (rows, top + EDGE)
}

/// The message with the receipt under it: the last one that is written, if it is yours.
fn receipted(talk: &Conversation) -> Option<u64> {
    let last = talk.last().filter(|_| talk.receipt.is_some())?;
    last.is_mine.then_some(last.id)
}

fn measured(text: &str, width: f32, ink: skia_safe::Color4f) -> (f32, f32) {
    words(text, 14.0, 400, ink, width)
        .map_or((0.0, 17.0), |words| (words.block.width, words.block.height))
}

/// The open conversation, made anew for each person.
#[derive(PartialEq)]
pub struct ConversationView {
    pub director: Director,
    /// Where the picture that fills the window belongs, and which one is still on its way back.
    pub place: Place,
}

impl Component for ConversationView {
    fn render(&self) -> impl IntoElement {
        let director = self.director.clone();
        let store = director.store.read();
        let look = Look::current();
        let bar = use_safe_area_insets().bottom;
        let scroll = use_scroll_controller();
        let mut width = use_state(|| 0.0f32);
        let mut is_at_end = use_state(|| true);
        let seen = use_hook(|| Rc::new(Cell::new(((0.0, 0.0), 0.0))));
        let newest = use_hook(|| {
            store
                .current()
                .and_then(|talk| talk.messages.last()?.id.into())
        });

        let count = use_reactive(&store.current().map_or(0, |talk| talk.messages.len()));
        use_side_effect(move || {
            let _ = *count.read();
            is_at_end.set_if_modified(true);
        });
        // As SwiftUI's `defaultScrollAnchor(.bottom)`: the end stays in view until you scroll away from it.
        use_side_effect(move || {
            let geometry = scroll.geometry();
            let sizes = (geometry.content_size.1, geometry.container_size.1);
            let offset = geometry.content_offset.1;
            let (old, old_offset) = seen.replace((sizes, offset));
            let is_asked = *is_at_end.read();
            let end = (sizes.0 - sizes.1).max(0.0);
            if old == sizes && old_offset != offset {
                is_at_end.set_if_modified(offset >= end - 1.0);
            } else if is_asked && (offset - end).abs() >= 1.0 {
                scroll.scroll_to(ScrollPosition::edge(Edge::Bottom), Animation::None);
            }
        });

        let geometry = scroll.geometry();
        let height = geometry.container_size.1;
        let room = (height - bar).max(0.0);
        let wide = use_animated(*width.read(), Animation::None);
        let talk = store.current();
        let (rows, tall) = talk.map_or((vec![], 0.0), |talk| {
            let ink = |text: &str, width: f32| measured(text, width, look.label);
            place(talk, *width.read(), ink)
        });
        // Where the first row is under the top of the view. It moves with whatever changes, and at once with a scroll.
        let offset = geometry.content_offset.1;
        let start = if *is_at_end.read() {
            room - tall
        } else {
            (room - tall).max(0.0) - offset
        };
        let start = use_animated(start, Animation::None) + offset;

        let slam = store.slam;
        let slammed = talk.and_then(|talk| talk.messages.iter().position(|it| it.id == slam.0));
        let receipted = talk.and_then(receipted);
        let messages = talk.map_or(&[][..], |talk| &talk.messages);
        let views = messages
            .iter()
            .zip(rows)
            .enumerate()
            .map(|(index, (message, placed))| Row {
                message: message.clone(),
                placed,
                start,
                width: wide,
                chat: room,
                distance: slammed.map_or(0, |slammed| slammed.abs_diff(index)),
                slams: slam.1,
                receipt: (talk.and_then(|talk| talk.receipt))
                    .filter(|_| receipted == Some(message.id)),
                is_new: newest.is_none_or(|newest: u64| message.id > newest),
                is_reacting: store.reacting == Some(message.id),
                is_dimmed: store.reacting.is_some_and(|id| id != message.id),
                is_away: store.zoomed == Some(message.id),
                who: if message.is_mine {
                    "You"
                } else {
                    store.selection
                },
                director: director.clone(),
                place: self.place.clone(),
            });
        let day = Text::new("Today")
            .font(Font {
                weight: 500,
                ..super::FOOTNOTE
            })
            .foreground_style(ShapeStyle::Role(Role::SecondaryLabel));
        let closing = self.director.clone();
        let content = rect()
            .width(Size::fill())
            .height(Size::px(tall.max(room)))
            .on_sized(move |event: Event<SizedEventData>| {
                width.set_if_modified(event.area.width());
            })
            // A click beside the reactions closes them.
            .on_press(move |_| {
                if closing.store.peek().reacting.is_some() {
                    closing.animate(motion::POP, |store| store.reacting = None);
                }
            })
            .maybe(*width.read() > 0.0, |content| {
                content
                    .child(
                        rect()
                            .position(Position::new_absolute().top(start + EDGE).left(0.0))
                            .width(Size::fill())
                            .cross_align(Alignment::Center)
                            .child(day),
                    )
                    .children(views.map(|row| {
                        let id = row.message.id;
                        rect().key(id).child(row).into_element()
                    }))
            });
        ScrollView::new().controller(scroll).child(content)
    }
}

/// A message, drawn on one canvas with whatever moves, and under it what a click or a screen reader finds.
#[derive(PartialEq)]
struct Row {
    message: Message,
    placed: Placed,
    /// The top of the conversation in the scrolled view.
    start: f32,
    width: f32,
    /// The height of what is seen of the conversation, over the composer.
    chat: f32,
    distance: usize,
    slams: usize,
    receipt: Option<Receipt>,
    is_new: bool,
    is_reacting: bool,
    is_dimmed: bool,
    is_away: bool,
    who: &'static str,
    director: Director,
    place: Place,
}

impl Component for Row {
    fn render(&self) -> impl IntoElement {
        let (message, placed) = (&self.message, &self.placed);
        let (id, is_mine) = (message.id, message.is_mine);
        let is_still = *use_reduced_motion().read();
        let look = Look::current();
        let backing = *Platform::get().current_window().scale_factor.read() as f32;
        let as_share = |is_so: bool| f32::from(u8::from(is_so));
        let follow = |target: f32| use_animated(target, Animation::None);

        let mut is_here = use_state(|| !self.is_new);
        use_side_effect(move || {
            if !*is_here.peek() {
                with_animation(motion::ARRIVE, || is_here.set(true));
            }
        });
        let arrival = follow(as_share(*is_here.read()));
        let top = self.start + follow(placed.top);
        let (wide, tall) = (
            follow(placed.bubble.width()),
            follow(placed.bubble.height()),
        );
        let above = follow(placed.bubble.top);
        let opacity = use_animated_opacity(if self.is_dimmed { 0.3 } else { 1.0 }, Animation::None);
        let has_replay = message.effect.is_some() && !message.is_typing();
        let replay = (
            follow(placed.replay),
            use_animated_opacity(as_share(has_replay), Animation::None),
        );
        let receipt_top = follow(placed.receipt);
        let receipts = use_replaced(self.receipt);
        let badges = use_replaced(message.reaction);
        let written = follow(as_share(!message.is_typing()));

        let plays = if is_still { 0 } else { message.plays };
        let effect = message.effect;
        let pose = use_keyframes(plays, REST, || motion::keyframes(effect, is_mine));
        let distance = self.distance;
        let slams = if is_still || distance == 0 {
            0
        } else {
            self.slams
        };
        let [push] = use_keyframes(slams, [0.0], || motion::recoil(distance));

        let started = use_hook(|| Rc::new(Cell::new((plays, None::<Instant>))));
        if started.get().0 != plays {
            started.set((plays, Some(Instant::now())));
        }
        let letters = effect
            .filter(|effect| MessageEffect::TEXT.contains(effect))
            .zip(started.get().1.map(|start| start.elapsed().as_secs_f64()))
            .filter(|(effect, time)| *time < motion::duration(*effect));

        let mut is_revealed = use_state(|| false);
        let revealed = follow(as_share(*is_revealed.read()));
        let is_inked = effect == Some(MessageEffect::InvisibleInk);
        let ink = is_inked.then(|| Ink {
            revealed,
            time: ink_time(),
        });
        let dots = use_phases(
            (message.is_typing() || written < 1.0) && !is_still,
            DOTS.0,
            DOTS.1,
            DOTS.2,
        );
        // As in Swift, the dust also glitters under Reduce Motion.
        use_animation_timeline(letters.is_some() || (is_inked && revealed < 1.0));

        let is_away = self.is_away || *self.place.returning.read() == Some(id);
        let sides = (SIDE, self.width - SIDE);
        let bubble = SkRect::from_xywh(
            if is_mine { sides.1 - wide } else { sides.0 },
            above,
            wide,
            tall,
        );
        let body = match &message.content {
            Content::Picture(number) => Body::Picture((!is_away).then_some(*number)),
            Content::Typing => Body::Words {
                text: None,
                dots,
                letters: None,
                ink: None,
            },
            Content::Text(text) => {
                let room = (self.width - 2.0 * SIDE - 60.0).clamp(27.0, 420.0) - 26.0;
                let words = words(text, 14.0, 400, look.ink(is_mine), room);
                Body::Words {
                    text: words.map(|words| (words, written.min(1.0))),
                    dots,
                    letters,
                    ink,
                }
            }
        };
        let painter = RowPainter {
            is_mine,
            has_tail: placed.has_tail,
            bubble,
            body,
            pose,
            badges: badges.clone(),
            replay,
            receipt_top,
            receipts,
            push: push as f32,
            arrival,
            opacity,
            sides,
            height: placed.height,
            chat: (CHAT_TOP, self.chat),
            look,
            backing,
        };
        let revision = use_hook(|| Rc::new(Cell::new(0u64)));
        revision.set(revision.get() + 1);
        let frame = self.place.frame.clone();
        let canvas = CanvasView::new(revision.get(), move |context: &mut CanvasContext| {
            let canvas = context.canvas;
            canvas.translate((0.0, MARGIN));
            if is_away {
                let window = canvas.local_to_device_as_3x3();
                let on_screen = window.map_rect(painter.bubble).0;
                let scale = context.scale.recip();
                frame.set(SkRect::new(
                    on_screen.left * scale,
                    on_screen.top * scale,
                    on_screen.right * scale,
                    on_screen.bottom * scale,
                ));
            }
            painter.draw(canvas);
        });

        let at = |rect: SkRect| {
            freya_core::prelude::rect()
                .position(Position::new_absolute().top(rect.top).left(rect.left))
                .width(Size::px(rect.width()))
                .height(Size::px(rect.height()))
        };
        let director = self.director.clone();
        let target = at(bubble).on_press(|event: Event<PressEventData>| event.stop_propagation());
        let reacts = director.clone();
        let target = match &message.content {
            Content::Picture(_) => target
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt("Picture of a lake at sunset")
                .on_press(move |event: Event<PressEventData>| {
                    event.stop_propagation();
                    director.animate(motion::ZOOM, |store| store.zoomed = Some(id));
                }),
            Content::Typing => target
                .a11y_role(AccessibilityRole::Label)
                .a11y_alt("Typing"),
            Content::Text(text) => target.a11y_role(AccessibilityRole::Label).a11y_alt(spoken(
                self.who,
                text,
                message.reaction,
                is_inked,
            )),
        };
        let menus = self.director.clone();
        let name = self.director.store.peek().selection;
        // The menu's handler would replace the gesture's on the same view.
        let taps = rect().expanded().on_tap_gesture(2, move |()| {
            reacts.animate(motion::POP, |store| store.reacting = Some(id));
        });
        let target = target
            .child(taps)
            .context_menu(
                Reaction::ALL.map(super::reactions::menu_item).to_vec(),
                move |chosen: String| {
                    let reaction = Reaction::ALL.into_iter().find(|it| it.title() == chosen);
                    if let Some(reaction) = reaction {
                        menus.animate(motion::POP, |store| store.react(name, id, reaction));
                    }
                },
            )
            .maybe(is_inked, |target| {
                target.on_hover(move |is_over| {
                    let animation = motion::easing_out(if is_over { 350 } else { 800 });
                    with_animation(animation, || is_revealed.set(is_over));
                })
            });
        let again = self.director.clone();
        let button = has_replay.then(|| {
            let left = if is_mine {
                bubble.right - REPLAY.0
            } else {
                bubble.left
            };
            at(SkRect::from_xywh(left, replay.0, REPLAY.0, REPLAY.1))
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt("Replay")
                .a11y_focusable(true)
                .on_press(move |event: Event<PressEventData>| {
                    event.stop_propagation();
                    again.change(|store| store.play(id));
                })
        });
        let open = follow(as_share(self.is_reacting));
        let picker = (self.is_reacting || open > 0.01).then(|| ReactionPicker {
            id,
            chosen: message.reaction,
            is_mine,
            open,
            corner: (
                if is_mine {
                    self.width - bubble.right
                } else {
                    bubble.left
                },
                bubble.top - 50.0,
            ),
            director: self.director.clone(),
        });
        rect()
            .position(Position::new_absolute().top(top).left(0.0))
            .width(Size::px(self.width))
            .height(Size::px(placed.height))
            .child(
                rect()
                    .position(Position::new_absolute().top(-MARGIN).left(0.0))
                    .width(Size::px(self.width))
                    .height(Size::px(placed.height + 2.0 * MARGIN))
                    .interactive(false)
                    .child(canvas),
            )
            .child(target)
            .maybe_child(button)
            .maybe_child(picker)
    }
}

/// The title bar is over the conversation.
const CHAT_TOP: f32 = 52.0;

/// Seconds that every ink shares and that stay small enough to be exact.
fn ink_time() -> f64 {
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    time.map_or(0.0, |time| time.as_secs_f64() % 1000.0)
}

/// What a screen reader says of a message.
fn spoken(who: &str, text: &str, reaction: Option<Reaction>, is_inked: bool) -> String {
    let mut spoken = format!("{who}: {text}");
    if let Some(reaction) = reaction {
        spoken += &format!(", {}", reaction.title());
    }
    if is_inked {
        spoken += ", Written in invisible ink";
    }
    spoken
}

#[cfg(test)]
mod tests {
    use super::super::store::{Step, Store};
    use super::*;

    /// A letter is 7 wide and a line 17 tall.
    fn measure(text: &str, width: f32) -> (f32, f32) {
        let full = text.chars().count() as f32 * 7.0;
        (full.min(width), (full / width).ceil() * 17.0)
    }

    #[test]
    fn rows_are_as_tall_as_what_they_show() {
        let mut store = Store::new();
        let height = |store: &Store| place(store.current().unwrap(), 640.0, measure).1;
        let (rows, first) = place(store.current().unwrap(), 640.0, measure);
        // The day, seven messages in five turns, one reaction, the edges.
        let bubbles = 33.0 * 6.0 + 160.0;
        assert_eq!(first, 21.0 + bubbles + 5.0 * 10.0 + 2.0 * 2.0 + 14.0 + 32.0);
        assert_eq!(rows[1].bubble.right, 620.0);
        assert_eq!(rows[2].bubble.left, 20.0);
        let tails: Vec<_> = rows.iter().map(|row| row.has_tail).collect();
        assert_eq!(tails, [true, true, false, true, false, true, true]);

        let next = store.send("Happy new year!", None).unwrap();
        // A replay button under it, and once it is delivered a receipt.
        assert_eq!(height(&store), first + 10.0 + 33.0 + 16.0);
        let next = store.run(next.1).unwrap();
        let next = store.run(next.1).unwrap();
        assert_eq!(height(&store), first + 10.0 + 33.0 + 32.0);
        assert!(matches!(next.1, Step::Read(_)));
    }

    #[test]
    fn a_long_text_takes_more_lines_in_a_narrow_window() {
        let store = Store::new();
        let (rows, _) = place(store.current().unwrap(), 300.0, measure);
        let last = rows.last().unwrap().bubble;
        assert!(last.width() <= 200.0 && last.height() > 33.0);
    }

    #[test]
    fn a_reader_hears_who_reacted_with_what() {
        assert_eq!(
            spoken("You", "Hi", Some(Reaction::Stress), true),
            "You: Hi, Emphasis, Written in invisible ink"
        );
    }
}

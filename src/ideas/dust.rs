use bk::canvas::{AnimatedCanvas, Canvas, CanvasContext, use_drawing};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use bk::animation::use_reduced_motion;
use bk::menu::{MenuIcon, MenuItem};
use bk::platform::Timers;
use bk::prelude::*;
use skia_safe::Point;
use torin::prelude::{Gaps, Position};

use super::dust_bubble::{Bubble, Look, MESSAGES, RADIUS, bubble};
use super::dust_scene::DustScene;
use super::picture::{linear, rgb};
use crate::layout::{IdeaPage, Source, Study};
use crate::page::Page;

pub const STUDY: Study = Study {
    page: Page::Dust,
    elements: "ScrollView, bubbles drawn with Skia, Stage, threads",
    steps: &[
        "Every bubble is drawn once into a picture, and the list shows that picture. When you delete a message, the page lays the same picture over the list, at the size and place it has on screen.",
        "The picture is cut into grains of one pixel, up to 250,000 of them. At rest they fit together without a seam, so nobody sees the bubble being swapped for its double.",
        "Each grain has a moment to leave. It depends mostly on how far it is from the open end, a little on smooth noise, which makes the edge ragged, and a little on luck, which sends strays ahead.",
        "In the air a grain rides the wind through a field of whirls. The field is the curl of smooth noise: it turns the dust without heaping it up. Neighbours feel almost the same air, so they move in veils and not like static.",
        "No grain remembers anything. A few threads work out its place from the time alone. Undo just runs the clock backwards, and the dust falls back into place as the message.",
        "The list closes the gap with an ordinary spring. The stage over it lets clicks through and draws only while there is dust.",
    ],
    sources: &[
        Source {
            title: "Telegram for iOS, DustEffect",
            detail: "The original: grains in a buffer, moved by a compute shader and stirred by a small fluid simulation.",
            url: "https://github.com/TelegramMessenger/Telegram-iOS/tree/master/submodules/TelegramUI/Components/DustEffect",
        },
        Source {
            title: "Adding Particle Effects to DOM Elements with Canvas",
            detail: "CSS-Tricks: take a picture of the element, then swap it for particles.",
            url: "https://css-tricks.com/adding-particle-effects-to-dom-elements-with-canvas/",
        },
        Source {
            title: "Thanos Snap Effect Tutorial by Red Stapler",
            detail: "The same idea with a few dozen layers in place of single grains.",
            url: "https://redstapler.co/thanos-snap-effect-javascript-tutorial/",
        },
    ],
};

/// SwiftUI's `.smooth(duration: 0.4)`.
const SMOOTH: Animation = Animation::Spring {
    duration_ms: 400,
    bounce: 0.0,
};
/// `.smooth(duration: 0.5).delay(0.2)`: the gap closes once the dust has begun to fly.
const SMOOTH_LATER: Animation = Animation::Custom {
    duration_ms: 1200,
    curve: |fraction| {
        let turns = (fraction * 1.2 - 0.2).max(0.0) * std::f32::consts::TAU / 0.5;
        1.0 - (1.0 + turns) * (-turns).exp()
    },
};

const MARGIN: f32 = 20.0;
const SPACING: f32 = 10.0;
/// The delete button and the gap between it and the bubble.
const BUTTON: f32 = 28.0;
const BUTTON_GAP: f32 = 8.0;

/// A message's place in the list.
#[derive(Clone, Copy, PartialEq)]
struct Place {
    id: usize,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

/// The messages under each other, mine to the right, in a column `width` points wide.
fn arranged(sizes: impl IntoIterator<Item = (usize, f32, f32)>, width: f32) -> Vec<Place> {
    let mut top = 0.0;
    let place = |(id, across, height)| {
        let place = Place {
            id,
            left: if MESSAGES[id].is_mine {
                width - across
            } else {
                0.0
            },
            top,
            width: across,
            height,
        };
        top += height + SPACING;
        place
    };
    sizes.into_iter().map(place).collect()
}

/// The list, what was taken out of it and the dust. A clone is the same chat.
#[derive(Clone)]
struct Chat {
    /// Always in the order of the chat.
    messages: State<Vec<usize>>,
    /// The last one is the first that Undo brings back.
    deleted: State<Vec<usize>>,
    /// These are in the list but invisible: the dust shows them.
    in_the_air: State<Vec<usize>>,
    has_dust: State<bool>,
    selection: State<Option<usize>>,
    /// What a screen reader is told.
    news: State<&'static str>,
    reduce_motion: State<bool>,
    scroller: ScrollController,
    timers: Timers,
    scene: Rc<RefCell<DustScene>>,
    now: Rc<Now>,
}

/// What changes with every scroll step or redraw. Nothing is drawn again because of it.
struct Now {
    bubbles: RefCell<Vec<Option<Bubble>>>,
    look: Cell<Option<Look>>,
    column: Cell<f32>,
    /// The corners of the stage and of the column, from the window's.
    stage: Cell<Point>,
    list: Cell<Point>,
    user_acted: Cell<bool>,
    is_gone: Cell<bool>,
}

impl Chat {
    fn places(&self) -> Vec<Place> {
        let bubbles = self.now.bubbles.borrow();
        let messages = self.messages.peek();
        let sizes = (messages.iter())
            .filter_map(|&id| (bubbles.get(id)?.as_ref()).map(|it| (id, it.width, it.height)));
        arranged(sizes, self.now.column.get())
    }

    /// Where a message is on the stage once the list has come to rest.
    fn on_stage(&self, place: Place) -> Point {
        self.now.list.get() - self.now.stage.get() + Point::new(place.left, place.top)
    }

    fn add_dust(&self, place: Place, is_returning: bool) -> bool {
        let bubbles = self.now.bubbles.borrow();
        let bubble = bubbles.get(place.id).and_then(Option::as_ref);
        let (Some(bubble), Some(look)) = (bubble, self.now.look.get()) else {
            return false;
        };
        let wind = if MESSAGES[place.id].is_mine {
            -1.0
        } else {
            1.0
        };
        let at = self.on_stage(place);
        let is_added = (self.scene.borrow_mut()).add(
            place.id,
            &bubble.image,
            look.scale,
            at,
            wind,
            is_returning,
        );
        if is_added {
            let mut has_dust = self.has_dust;
            has_dust.set_if_modified(true);
        }
        is_added
    }

    fn delete(&self, id: usize) {
        let places = self.places();
        let Some(index) = places.iter().position(|place| place.id == id) else {
            return;
        };
        self.now.user_acted.set(true);
        let mut selection = self.selection;
        if *selection.peek() == Some(id) {
            // The next message, so Delete can be pressed again.
            let mut rest: Vec<usize> = places.iter().map(|place| place.id).collect();
            rest.remove(index);
            selection.set(rest.get(index).or(rest.last()).copied());
        }
        if *self.reduce_motion.peek()
            || self.scene.borrow_mut().turn(id, false)
            || !self.add_dust(places[index], false)
        {
            return self.remove(id);
        }
        // The dust lies exactly on the bubble at first. Once it is drawn, the bubble can go without a flicker.
        let chat = self.clone();
        self.timers.after(Duration::from_millis(60), move || {
            if !chat.now.is_gone.get() {
                chat.remove(id);
            }
        });
    }

    fn delete_selection(&self) {
        let selection = *self.selection.peek();
        if let Some(id) = selection {
            self.delete(id);
        }
    }

    fn remove(&self, id: usize) {
        let (mut messages, mut deleted) = (self.messages, self.deleted);
        let (mut in_the_air, mut news) = (self.in_the_air, self.news);
        if !messages.peek().contains(&id) {
            return;
        }
        in_the_air.write().push(id);
        with_animation(SMOOTH_LATER, || {
            messages.write().retain(|message| *message != id);
            deleted.write().push(id);
        });
        news.set("Message deleted");
    }

    /// Puts messages back where they were. The numbers are the order of the chat.
    fn restore(&self, ids: &[usize]) {
        let (mut messages, mut deleted) = (self.messages, self.deleted);
        let mut in_the_air = self.in_the_air;
        let Some(&first) = ids.iter().min() else {
            return;
        };
        self.now.user_acted.set(true);
        with_animation(SMOOTH, || {
            deleted.write().retain(|id| !ids.contains(id));
            let mut messages = messages.write();
            messages.extend(ids);
            messages.sort_unstable();
        });
        let places = self.places();
        for &place in places.iter().filter(|place| ids.contains(&place.id)) {
            let is_turned = self.scene.borrow_mut().turn(place.id, true);
            if *self.reduce_motion.peek() || !(is_turned || self.add_dust(place, true)) {
                in_the_air.write().retain(|id| *id != place.id);
            }
        }
        self.land();
        let mut news = self.news;
        news.set("");
        // The list can only scroll as far as it was laid out.
        let (scroller, now) = (self.scroller, self.now.clone());
        if let Some(&place) = places.iter().find(|place| place.id == first) {
            self.timers.after(Duration::from_millis(40), move || {
                if !now.is_gone.get() {
                    reveal(scroller, place);
                }
            });
        }
    }

    /// Tells the dust on its way back where the messages are by now.
    fn land(&self) {
        for place in self.places() {
            self.scene.borrow_mut().land(place.id, self.on_stage(place));
        }
    }

    fn step(&self, is_down: bool) {
        let places = self.places();
        let mut selection = self.selection;
        let index = places
            .iter()
            .position(|place| Some(place.id) == *selection.peek());
        let next = match index {
            None => places.last(),
            Some(index) if is_down => places.get(index + 1).or(places.last()),
            Some(index) => places.get(index.saturating_sub(1)),
        };
        if let Some(&next) = next {
            selection.set(Some(next.id));
            reveal(self.scroller, next);
        }
    }
}

fn reveal(scroller: ScrollController, place: Place) {
    scroller.reveal_y(MARGIN + place.top, MARGIN + place.top + place.height);
}

#[derive(PartialEq)]
pub struct DustPage;

impl Component for DustPage {
    fn render(&self) -> impl IntoElement {
        let mut width = use_state(|| 0.0f32);
        let focus = use_a11y();
        let chat = Chat {
            messages: use_state(|| (0..MESSAGES.len()).collect()),
            deleted: use_state(Vec::new),
            in_the_air: use_state(Vec::new),
            has_dust: use_state(|| false),
            selection: use_state(|| None),
            news: use_state(|| ""),
            reduce_motion: use_reduced_motion(),
            scroller: use_scroll_controller(),
            timers: use_hook(Timers::get),
            scene: use_drawing(DustScene::default),
            now: use_hook(|| {
                Rc::new(Now {
                    bubbles: RefCell::default(),
                    look: Cell::new(None),
                    column: Cell::new(0.0),
                    stage: Cell::default(),
                    list: Cell::default(),
                    user_acted: Cell::new(false),
                    is_gone: Cell::new(false),
                })
            }),
        };
        let is_dark = bk::theme::resolved().scheme.is_dark();
        let scale = *Platform::get().current_window().scale_factor.read() as f32;
        let column = (width.read().min(640.0) - 2.0 * MARGIN).max(1.0);
        let look = Look {
            room: (column - BUTTON - BUTTON_GAP).max(60.0),
            scale,
            is_dark,
        };
        chat.now.column.set(column);
        if chat.now.look.replace(Some(look)) != Some(look) {
            let bubbles = MESSAGES.iter().map(|message| bubble(message, look));
            *chat.now.bubbles.borrow_mut() = bubbles.collect();
        }

        let gone = chat.now.clone();
        use_drop(move || gone.is_gone.set(true));
        use_side_effect(move || focus.request_focus());
        // One message goes by itself, so the page shows what it is about. Starts again if the appearance changes.
        let turn = use_hook(|| Rc::new(Cell::new(0u32)));
        let first = chat.clone();
        use_side_effect_with_deps(&is_dark, move |_| {
            turn.set(turn.get() + 1);
            let (chat, started, turn) = (first.clone(), turn.get(), turn.clone());
            first.timers.after(Duration::from_millis(1900), move || {
                let is_wanted = turn.get() == started && !*chat.reduce_motion.peek();
                if is_wanted && !chat.now.user_acted.get() && !chat.now.is_gone.get() {
                    chat.delete(2);
                }
            });
        });
        // Once a frame while there is dust: a message that is whole again takes the place of its dust.
        let watched = chat.clone();
        let ticker = use_hook(RenderingTicker::get);
        use_side_effect(move || {
            let (mut has_dust, mut in_the_air) = (watched.has_dust, watched.in_the_air);
            if !*has_dust.read() {
                return;
            }
            let (scene, ticker) = (watched.scene.clone(), ticker.clone());
            spawn(async move {
                while *has_dust.peek() {
                    ticker.tick().await;
                    let done = scene.borrow_mut().take_done();
                    for (back, _) in done.iter().filter(|(_, is_back)| *is_back) {
                        in_the_air.write().retain(|id| id != back);
                    }
                    if scene.borrow().is_empty() {
                        has_dust.set(false);
                    }
                }
            });
        });

        let is_empty = chat.messages.read().is_empty();
        let has_deleted = !chat.deleted.read().is_empty();
        let selection = *chat.selection.read();
        let (measured, keys, undo) = (chat.now.clone(), chat.clone(), chat.clone());
        let undo = move || {
            let last = undo.deleted.peek().last().copied();
            undo.restore(last.as_slice());
        };
        let shortcut = undo.clone();
        let list = ScrollView::new()
            .controller(chat.scroller)
            .child(MessageList {
                chat: chat.clone(),
                column,
                width: *width.read(),
                focus,
            });
        let stage = rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| {
                let corner = event.area.origin;
                measured.stage.set(Point::new(corner.x, corner.y));
                width.set_if_modified(event.area.width());
            })
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                let command = match cfg!(target_os = "macos") {
                    true => Modifiers::META,
                    false => Modifiers::CONTROL,
                };
                if event.modifiers == command && event.key == Key::Character("z".into()) {
                    shortcut();
                }
            })
            .child(
                rect()
                    .expanded()
                    .a11y_id(focus)
                    .a11y_focusable(true)
                    .on_key_down(move |event: Event<KeyboardEventData>| {
                        match event.key {
                            Key::Named(NamedKey::ArrowUp) => keys.step(false),
                            Key::Named(NamedKey::ArrowDown) => keys.step(true),
                            Key::Named(NamedKey::Backspace | NamedKey::Delete) => {
                                keys.delete_selection()
                            }
                            _ => return,
                        }
                        event.stop_propagation();
                        event.prevent_default();
                    })
                    .maybe_child((*width.read() > 0.0).then_some(list)),
            )
            .maybe_child(is_empty.then_some(AllGone))
            .child(
                rect()
                    // Filling would take only what the list leaves: nothing.
                    .position(Position::new_absolute().left(0.0).top(0.0))
                    .width(Size::percent(100.0))
                    .height(Size::percent(100.0))
                    // Over the rows, which are more views deep.
                    .layer(Layer::Relative(20))
                    .interactive(false)
                    .child(AnimatedCanvas::new(chat.scene.clone()).paused(!*chat.has_dust.read())),
            )
            .child(
                // Only for screen readers.
                rect()
                    .position(Position::new_absolute().left(0.0).top(0.0))
                    .width(Size::px(1.0))
                    .height(Size::px(1.0))
                    .interactive(false)
                    .a11y_role(AccessibilityRole::Status)
                    .a11y_alt(*chat.news.read()),
            );

        let (deleting, restoring) = (chat.clone(), chat);
        let button = |title, symbol, (height, slack), is_enabled, action| ChatButton {
            title,
            symbol,
            height,
            slack,
            is_enabled,
            action,
        };
        let delete = button(
            "Delete",
            "trash",
            (25.0, 1.0),
            selection.is_some(),
            Callback::new(move |()| deleting.delete_selection()),
        );
        IdeaPage::new()
            .stage(stage)
            .above_controls(background(is_dark))
            .control(
                HStack::new()
                    .child(rect().child(delete).help("Delete the selected message"))
                    .child(button(
                        "Undo",
                        "arrow.uturn.backward",
                        (24.0, 0.0),
                        has_deleted,
                        Callback::new(move |()| undo()),
                    ))
                    .child(button(
                        "Restore All",
                        "arrow.counterclockwise",
                        (25.0, 1.0),
                        has_deleted,
                        Callback::new(move |()| {
                            let all = restoring.deleted.peek().clone();
                            restoring.restore(&all);
                        }),
                    )),
            )
    }
}

fn background(is_dark: bool) -> Rect {
    let [from, to] = match is_dark {
        true => [rgb(0.07, 0.09, 0.16), rgb(0.10, 0.07, 0.14)],
        false => [rgb(0.90, 0.95, 0.99), rgb(0.98, 0.93, 0.92)],
    };
    rect().expanded().child(Canvas::new(
        u64::from(is_dark),
        move |context: &mut CanvasContext| {
            // SwiftUI lets it run on under the sidebar and the title bar: it begins in the window's corner.
            let matrix = context.canvas.local_to_device_as_3x3();
            let before = |place: f32| -place / context.scale;
            let start = (before(matrix.translate_x()), before(matrix.translate_y()));
            let end = (context.width, context.height);
            (context.canvas).draw_paint(&linear(&[from, to], start, end));
        },
    ))
}

/// A button of the bar that greys its symbol with its title.
#[derive(PartialEq)]
struct ChatButton {
    title: &'static str,
    symbol: &'static str,
    height: f32,
    /// What SwiftUI leaves behind the title, more than the kit.
    slack: f32,
    is_enabled: bool,
    action: Callback<(), ()>,
}

impl Component for ChatButton {
    fn render(&self) -> impl IntoElement {
        let palette = Palette::current();
        let ink = match self.is_enabled {
            true => palette.label,
            false => palette.tertiary_label,
        };
        let (title, symbol) = (self.title, self.symbol);
        let (height, slack) = (self.height, self.slack);
        Button::new(title)
            .label(move || {
                HStack::new()
                    .padding(Gaps::new(0.0, slack, 0.0, 0.0))
                    .child(Image::system(Symbol::Named(symbol)).color(ink))
                    .child(Text::new(title).color(bk::theme::color(ink)))
            })
            .style(move |style| ButtonStyle { height, ..style })
            .on_press(self.action.clone())
            .disabled(!self.is_enabled)
    }
}

/// SwiftUI's `ContentUnavailableView`; the kit's has no symbol of wind.
#[derive(PartialEq)]
struct AllGone;

impl Component for AllGone {
    fn render(&self) -> impl IntoElement {
        let palette = Palette::current();
        let style = ContentUnavailableViewStyle::tengen();
        let line = |text: &'static str, font: Font, gap: f32| {
            rect().margin(Gaps::new(gap, 0.0, 0.0, 0.0)).child(
                Text::new(text)
                    .font(font)
                    .color(bk::theme::color(palette.secondary_label)),
            )
        };
        rect()
            .position(Position::new_absolute().left(0.0).top(0.0))
            .width(Size::percent(100.0))
            .height(Size::percent(100.0))
            .center()
            .interactive(false)
            .child(
                Image::system(Symbol::Named("wind"))
                    .font_size(style.symbol_size)
                    .color(palette.secondary_label),
            )
            .child(line("All Gone", style.title_font, style.symbol_gap))
            .child(line(
                "Restore All brings the chat back.",
                style.description_font,
                style.description_gap,
            ))
    }
}

struct MessageList {
    chat: Chat,
    column: f32,
    width: f32,
    focus: AccessibilityId,
}

// Never equal: the chat it shows has no version of its own.
impl PartialEq for MessageList {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl Component for MessageList {
    fn render(&self) -> impl IntoElement {
        let chat = self.chat.clone();
        // Drawn again when these change.
        let _ = chat.messages.read();
        let (in_the_air, selection) = (chat.in_the_air.read(), *chat.selection.read());
        let places = chat.places();
        let target = (places.last()).map_or(0.0, |last| last.top + last.height);
        // A longer list has its room at once, a shorter one gives it up as the gap closes.
        let height = use_animated(target, Animation::None).max(target);
        let bubbles = chat.now.bubbles.borrow();
        let rows = places.into_iter().filter_map(|place| {
            let bubble = bubbles.get(place.id)?.clone()?;
            Some(
                MessageRow {
                    is_selected: selection == Some(place.id),
                    is_hidden: in_the_air.contains(&place.id),
                    chat: chat.clone(),
                    place,
                    bubble,
                    column: self.column,
                    focus: self.focus,
                }
                .into_element(),
            )
        });
        let measured = chat.clone();
        rect()
            .width(Size::px(self.width))
            .cross_align(Alignment::Center)
            .padding((MARGIN, 0.0))
            .child(
                rect()
                    .width(Size::px(self.column))
                    .height(Size::px(height))
                    .on_sized(move |event: Event<SizedEventData>| {
                        let corner = event.area.origin;
                        measured.now.list.set(Point::new(corner.x, corner.y));
                        measured.land();
                    })
                    .children(rows),
            )
    }
}

struct MessageRow {
    chat: Chat,
    place: Place,
    bubble: Bubble,
    column: f32,
    is_selected: bool,
    is_hidden: bool,
    focus: AccessibilityId,
}

impl PartialEq for MessageRow {
    fn eq(&self, other: &Self) -> bool {
        (self.place, self.column, self.is_selected, self.is_hidden)
            == (
                other.place,
                other.column,
                other.is_selected,
                other.is_hidden,
            )
            && self.bubble.image.unique_id() == other.bubble.image.unique_id()
    }
}

impl Component for MessageRow {
    fn render_key(&self) -> DiffKey {
        DiffKey::from(&self.place.id)
    }

    fn render(&self) -> impl IntoElement {
        let mut is_hovered = use_state(|| false);
        let top = use_animated(self.place.top, Animation::None);
        // With Reduce Motion there is no dust, so a message that comes back fades in.
        let mut is_shown = use_state(|| !*self.chat.reduce_motion.peek());
        use_side_effect(move || is_shown.set_if_modified(true));
        let fade = use_animated_opacity(if *is_shown.read() { 1.0 } else { 0.0 }, SMOOTH);

        let Place {
            id,
            left,
            width,
            height,
            ..
        } = self.place;
        let message = &MESSAGES[id];
        let select = {
            let (mut selection, focus) = (self.chat.selection, self.focus);
            move || {
                selection.set(Some(id));
                focus.request_focus();
            }
        };
        let (pressed, menu, button) = (select, self.chat.clone(), self.chat.clone());
        let image = self.bubble.image.clone();
        let picture = Canvas::new(
            u64::from(image.unique_id()),
            move |context: &mut CanvasContext| {
                let canvas = context.canvas;
                // On whole pixels, exactly where the dust will lie.
                let matrix = canvas.local_to_device_as_3x3();
                let off = |place: f32| (place.round() - place) / context.scale;
                canvas.save();
                canvas.translate((off(matrix.translate_x()), off(matrix.translate_y())));
                let place = skia_safe::Rect::from_wh(context.width, context.height);
                canvas.draw_image_rect(&image, None, place, &skia_safe::Paint::default());
                canvas.restore();
            },
        );
        let is_selected = self.is_selected;
        let bubble = rect()
            .position(Position::new_absolute().left(left).top(0.0))
            .width(Size::px(width))
            .height(Size::px(height))
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(message.summary())
            .a11y_builder(move |node| {
                node.set_selected(is_selected);
                node.add_action(AccessibilityAction::Click);
            })
            .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                if event.action == AccessibilityAction::Click {
                    let mut select = select;
                    select();
                }
            })
            .on_press(move |_| {
                let mut select = pressed;
                select();
            })
            .context_menu(
                vec![
                    MenuItem::action("delete", "Delete").with_icon(MenuIcon::System(Symbol::Trash)),
                ],
                move |_: String| menu.delete(id),
            )
            .child(picture);
        let ring = is_selected.then(|| {
            rect()
                .position(Position::new_absolute().left(left - 4.0).top(-4.0))
                .width(Size::px(width + 8.0))
                .height(Size::px(height + 8.0))
                .interactive(false)
                .corner_radius(CornerRadius::new_all(RADIUS + 3.0).with_smoothing(0.6))
                .border(
                    Border::new()
                        .width(2.0)
                        .alignment(BorderAlignment::Inner)
                        .fill(bk::theme::color(Palette::current().accent)),
                )
        });
        let button_left = match message.is_mine {
            true => left - BUTTON_GAP - BUTTON,
            false => left + width + BUTTON_GAP,
        };
        let is_offered = *is_hovered.read() || is_selected;
        let trash = rect()
            .position(
                Position::new_absolute()
                    .left(button_left)
                    .top((height - BUTTON) / 2.0),
            )
            .width(Size::px(BUTTON))
            .height(Size::px(BUTTON))
            .center()
            .opacity(if is_offered { 1.0 } else { 0.0 })
            .child(
                Button::new("Delete Message")
                    .label(|| {
                        Image::system(Symbol::Named("trash"))
                            .color(Palette::current().secondary_label)
                    })
                    .style(ButtonStyle::borderless)
                    .style(|style| ButtonStyle {
                        padding_x: 4.0,
                        ..style
                    })
                    .on_press(move |()| button.delete(id)),
            );
        rect()
            .position(Position::new_absolute().left(0.0).top(top))
            .width(Size::px(self.column))
            .height(Size::px(height))
            .opacity(if self.is_hidden { 0.0 } else { fade })
            .interactive(!self.is_hidden)
            .on_pointer_enter(move |_| is_hovered.set_if_modified(true))
            .on_pointer_leave(move |_| is_hovered.set_if_modified(false))
            .child(bubble)
            .maybe_child(ring)
            .child(trash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mine_lie_to_the_right_and_a_gap_closes() {
        let sizes = [(0, 200.0, 37.0), (1, 300.0, 37.0), (2, 330.0, 227.0)];
        let places = arranged(sizes, 600.0);
        assert_eq!((places[0].left, places[1].left), (0.0, 300.0));
        assert_eq!((places[1].top, places[2].top), (47.0, 94.0));
        assert_eq!(arranged([sizes[0], sizes[2]], 600.0)[1].top, 47.0);
    }

    #[test]
    fn the_gap_waits_and_then_closes() {
        let Animation::Custom { curve, .. } = SMOOTH_LATER else {
            panic!("a curve of its own");
        };
        assert_eq!((curve(0.0), curve(0.16)), (0.0, 0.0));
        assert!(curve(0.5) > 0.8 && curve(1.0) > 0.999);
    }
}

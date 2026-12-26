//! Messages, a mini app: conversations, bubbles, reactions and effects. Everything happens in memory.

use std::cell::Cell;
use std::rc::Rc;

use bk::animation::use_reduced_motion;
use bk::glass_container::GlassContainer;
use bk::prelude::*;
use bk::transition::use_content_transition;
use skia_safe::Rect as SkRect;
use torin::prelude::{Area, Content, Position};

mod bubble;
mod composer;
mod conversation;
mod landscape;
mod motion;
#[cfg(test)]
mod page_tests;
mod reactions;
mod screen_effects;
mod store;
mod zoom;

use crate::launch::argument;
use crate::layout::{SelectableRows, is_window_active};
use crate::main_window::SidebarToggle;
use crate::pages::avatar::Avatar;
use crate::pages::split_views::is_escape;
use composer::Composer;
use conversation::ConversationView;
use screen_effects::ScreenEffect;
use store::{Conversation, Director, INTERRUPTION, MessageEffect, Store};
use zoom::{Place, Zoom, use_zoom};

const TITLE_BAR: f32 = 52.0;
const ROW: f32 = 66.0;

/// `Font.caption` of macOS; the kit's is a point larger.
const FOOTNOTE: Font = Font {
    size: 10,
    line_height: 13,
    ..CAPTION
};

/// The conversations beside the one that is open.
#[derive(PartialEq)]
pub struct MessagesDemo;

impl Component for MessagesDemo {
    fn render(&self) -> impl IntoElement {
        let store = use_state(Store::new);
        let director = use_hook(|| Director::new(store));
        let returning = use_state(|| None);
        let place = use_hook(|| Place {
            frame: Rc::new(Cell::new(SkRect::default())),
            returning,
        });
        let selection = use_state(|| store.peek().selection);
        let selects = director.clone();
        use_side_effect(move || {
            let name = *selection.read();
            if selects.store.peek().selection != name {
                selects.change(|store| store.select(name));
            }
        });
        let starts = director.clone();
        use_hook(move || match argument("play") {
            // `-play slam` sends that effect after launch, to look at it.
            Some(play) => starts.after(1.5, move |director| perform(director, &play)),
            None => starts.after(2.5, |director| {
                if director.store.peek().selection != "Jonas Berg" {
                    director.follow(Some((0.0, INTERRUPTION)));
                }
            }),
        });
        let mut is_narrow = use_state(|| false);
        let mut area_of_detail = use_state(Area::default);

        let name = store.read().selection;
        let is_still = *use_reduced_motion().read();
        let effect = store.read().screen_effect.filter(|_| !is_still);
        let zoom = use_zoom(&director, returning);
        let area = *area_of_detail.read();
        let size = (area.width(), area.height());
        // There all the time: a glass that is made for an effect takes away its first quarter of a second.
        let overlay = {
            let views = rect()
                .position(Position::new_absolute().top(0.0).left(0.0))
                .width(Size::px(size.0))
                .height(Size::px(size.1))
                .interactive(zoom.is_some())
                .maybe_child(zoom.map(|(number, share)| Zoom {
                    director: director.clone(),
                    place: place.clone(),
                    number,
                    share,
                    origin: (area.min_x(), area.min_y()),
                    top: TITLE_BAR,
                }))
                .maybe_child(effect.map(|(effect, play)| {
                    rect()
                        .key(play)
                        .position(Position::new_absolute().top(0.0).left(0.0))
                        .width(Size::px(size.0))
                        .height(Size::px(size.1))
                        .interactive(false)
                        .child(ScreenEffect {
                            effect,
                            play,
                            director: director.clone(),
                        })
                }));
            over_glass(size, views)
        };

        let escapes = director.clone();
        let detail = rect()
            .expanded()
            .content(Content::Flex)
            .on_sized(move |event: Event<SizedEventData>| {
                area_of_detail.set_if_modified(event.area);
            })
            .background(bk::theme::color(Palette::current().content_background))
            .child(TitleBar(store))
            .child(
                rect()
                    .key(name)
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .child(Chat {
                        director: director.clone(),
                        place: place.clone(),
                    }),
            )
            .child(overlay)
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                let is_open = {
                    let store = escapes.store.peek();
                    store.zoomed.is_some() || store.reacting.is_some()
                };
                if is_open && is_escape(&event) {
                    escapes.animate(motion::ZOOM, |store| {
                        store.zoomed = None;
                        store.reacting = None;
                    });
                }
            });

        let sidebar = rect()
            .expanded()
            .child(
                Sidebar::new()
                    .traffic_lights(!cfg!(target_os = "macos"))
                    .child(SelectableRows {
                        selection,
                        items: Callback::new(move |()| {
                            let store = store.peek();
                            store.conversations.iter().map(|talk| talk.name).collect()
                        }),
                        id: Callback::new(|_| ""),
                        rows: vec![People { store, selection }.into_element()],
                    }),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(7.0).right(7.0))
                    .layer(Layer::Overlay)
                    .child(SidebarToggle),
            );
        rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| {
                is_narrow.set_if_modified(event.area.width() <= 600.0)
            })
            .child(
                SplitView::new(sidebar, detail)
                    .sidebar_width(260.0)
                    .sidebar_visible(!*is_narrow.read()),
            )
    }
}

/// Shows `view` over the glass of the composer and the title bar.
///
/// The system draws every glass over the window, so this one is a glass of no size that `view` belongs to.
fn over_glass((width, height): (f32, f32), view: impl IntoElement) -> impl IntoElement {
    rect()
        .position(Position::new_absolute().top(0.0).left(0.0))
        .layer(Layer::Overlay)
        .child(
            GlassContainer::new(0.0)
                .width(Size::px(width))
                .height(Size::px(height))
                .item(
                    "over",
                    0.0,
                    rect()
                        .width(Size::px(0.0))
                        .height(Size::px(0.0))
                        .child(view),
                ),
        )
}

fn perform(director: &Director, play: &str) {
    if let Some(effect) = MessageEffect::named(play) {
        return director.send(effect.sample(), Some(effect));
    }
    match play {
        "send" => director.send("On my way. Save me a dry seat.", None),
        "picture" => director.send_picture(),
        "react" => {
            director.animate(motion::POP, |store| store.reacting = Some(6));
        }
        "zoom" => {
            director.animate(motion::ZOOM, |store| store.zoomed = Some(4));
        }
        _ => {}
    }
}

/// The conversation and the composer over its lower end.
#[derive(PartialEq)]
struct Chat {
    director: Director,
    place: Place,
}

impl Component for Chat {
    fn render(&self) -> impl IntoElement {
        // Not the kit's `safe_area_bar`: its edge is hard, and SwiftUI's lets the bubbles fade out.
        const FADE: f32 = 10.0;
        let mut bar = use_state(|| 0.0f32);
        let ground = Palette::current().content_background;
        let color = bk::theme::color;
        rect()
            .expanded()
            .child(
                ConversationView {
                    director: self.director.clone(),
                    place: self.place.clone(),
                }
                .environment(SafeAreaInsets {
                    bottom: *bar.read(),
                    ..SafeAreaInsets::default()
                }),
            )
            .child(
                rect()
                    .position(Position::new_absolute().bottom(0.0).left(0.0))
                    .width(Size::fill())
                    .layer(Layer::Relative(1000))
                    .on_sized(move |event: Event<SizedEventData>| {
                        bar.set_if_modified(event.area.height())
                    })
                    .background(
                        LinearGradient::new()
                            .stop((color(Rgba { a: 0.0, ..ground }), 0.0))
                            .stop((color(ground), 100.0 * FADE / bar.read().max(FADE))),
                    )
                    .child(Composer(self.director.clone())),
            )
    }
}

#[derive(PartialEq)]
struct TitleBar(State<Store>);

impl Component for TitleBar {
    fn render(&self) -> impl IntoElement {
        let store = self.0.read();
        let is_typing = store.current().is_some_and(Conversation::is_typing);
        let bar = Titlebar::new()
            .title(store.selection)
            .with_sidebar(true)
            .hairline(true)
            .style(|style| match is_window_active() {
                true => style,
                false => TitlebarStyle {
                    title: StateValue::new(ShapeStyle::Role(Role::TertiaryLabel)),
                    ..style
                },
            });
        let bar = match is_typing {
            true => bar.subtitle("Typing…"),
            false => bar,
        };
        match bk::sidebar::sidebar_control() {
            Some(control) if control.occupied() > 0.0 => {
                bar.toolbar_removing(ToolbarDefaultItemKind::SidebarToggle)
            }
            _ => bar,
        }
    }
}

/// Everyone you write with; who wrote last comes to the top.
#[derive(PartialEq)]
struct People {
    store: State<Store>,
    selection: State<&'static str>,
}

impl Component for People {
    fn render(&self) -> impl IntoElement {
        let store = self.store.read();
        let mut people: Vec<_> = store.conversations.iter().enumerate().collect();
        // Always in the same order here, so that a row that moves is the same row.
        people.sort_by_key(|(_, talk)| talk.name);
        rect()
            .width(Size::fill())
            .height(Size::px(ROW * people.len() as f32))
            .children(people.into_iter().map(|(index, talk)| {
                rect()
                    .key(talk.name)
                    .child(ConversationRow {
                        talk: talk.clone(),
                        index,
                        selection: self.selection,
                    })
                    .into_element()
            }))
    }
}

#[derive(PartialEq)]
struct ConversationRow {
    talk: Conversation,
    index: usize,
    selection: State<&'static str>,
}

impl Component for ConversationRow {
    fn render(&self) -> impl IntoElement {
        let talk = &self.talk;
        let top = use_animated(self.index as f32 * ROW, Animation::None);
        let palette = Palette::current();
        // An inactive window writes everything in its sidebar in one grey.
        let is_dark = palette.label.r > 0.5;
        let grey = Rgba {
            a: if is_dark { 0.4 } else { 0.44 },
            ..palette.label
        };
        let (primary, secondary) = match is_window_active() {
            true => (palette.label, palette.secondary_label),
            false => (grey, grey),
        };
        let secondary = || ShapeStyle::Color(secondary);
        let summary = if talk.is_typing() {
            "Typing…"
        } else {
            talk.summary()
        };
        let summary_view = Text::new(summary.to_owned())
            .font(CALLOUT)
            .foreground_style(secondary())
            .line_limit(2)
            .text_overflow(TextOverflow::Ellipsis);
        let badges = use_content_transition((talk.unread > 0).then_some(talk.unread));
        let badge = badges.last().map(|(count, share)| {
            rect()
                .min_width(Size::px(17.0))
                .height(Size::px(17.0))
                .padding((0.0, 5.0))
                .corner_radius(8.5)
                .center()
                .background(bk::theme::color(Palette::system().accent))
                .scale(0.1 + 0.9 * share)
                .opacity(share.clamp(0.0, 1.0))
                .child(
                    Text::new(count.to_string())
                        .font(Font {
                            weight: 700,
                            ..FOOTNOTE
                        })
                        .foreground_style(ShapeStyle::Color(Rgba::rgb8(0xff, 0xff, 0xff))),
                )
        });
        let texts = rect()
            .width(Size::flex(1.0))
            .spacing(2.0)
            .child(
                HStack::new()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::End)
                    .spacing(4.0)
                    .child(
                        Text::new(talk.name)
                            .font(Font {
                                weight: 600,
                                ..BODY
                            })
                            .line_limit(1)
                            .text_overflow(TextOverflow::Ellipsis)
                            .foreground_style(ShapeStyle::Color(primary))
                            .width(Size::flex(1.0)),
                    )
                    .child(
                        Text::new(talk.time)
                            .font(FOOTNOTE)
                            .foreground_style(secondary()),
                    ),
            )
            .child(
                HStack::new()
                    .width(Size::fill())
                    .content(Content::Flex)
                    .cross_align(Alignment::Start)
                    .spacing(4.0)
                    .child(
                        rect()
                            .width(Size::flex(1.0))
                            // SwiftUI's stack keeps its spacing before the empty spacer, too.
                            .padding((0.0, 4.0, 0.0, 0.0))
                            // Always the room of two lines.
                            .height(Size::px(2.0 * CALLOUT.line_height as f32))
                            .child(summary_view.content_transition(ContentTransition::Opacity)),
                    )
                    .maybe_child(badge),
            );
        let mut spoken = format!("{}, {}, {summary}", talk.name, talk.time);
        if talk.unread > 0 {
            spoken += &format!(", {} unread", talk.unread);
        }
        rect()
            .position(Position::new_absolute().top(top).left(0.0))
            .width(Size::fill())
            .height(Size::px(ROW))
            .child(
                // The kit's row holds one line of text. This one pushes it out of the window and draws over the room.
                SidebarItem::new(spoken)
                    .tag(self.selection, talk.name)
                    .style(|style| SidebarItemStyle {
                        height: ROW,
                        text_padding_x: 9999.0,
                        ..style
                    }),
            )
            .child(
                rect()
                    .position(Position::new_absolute().top(0.0).left(0.0))
                    .width(Size::fill())
                    .height(Size::px(ROW))
                    .padding((5.0, 6.0))
                    .direction(Direction::Horizontal)
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .spacing(10.0)
                    .interactive(false)
                    .child(Avatar {
                        name: talk.name.into(),
                        shows_initials: true,
                        picture: None,
                        size: 40.0,
                    })
                    .child(texts),
            )
    }
}

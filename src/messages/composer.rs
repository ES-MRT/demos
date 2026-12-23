//! The field to answer in, between a button for pictures and the menu of effects.

use bk::buttons::MenuButton;
use bk::menu::MenuItem;
use bk::prelude::*;
use bk::views::text_view::{KeyPress, TextView};
use torin::prelude::{Alignment, Content, Direction, Gaps, Position};

use super::bubble::{on_glass, words};
use super::motion;
use super::store::{Director, MessageEffect};
use skia_safe::Color4f;

const BUTTON: f32 = 34.0;
const LINE: f32 = 17.0;
/// Around the text: over and under it, before it and behind it.
const PADDING: (f32, f32, f32) = (9.5, 14.0, 4.0);

#[derive(PartialEq)]
pub struct Composer(pub Director);

/// In a component of its own, since `help` is a hook and the button comes and goes.
#[derive(PartialEq)]
struct SendButton(Callback<(), ()>);

impl Component for SendButton {
    fn render(&self) -> impl IntoElement {
        let press = self.0.clone();
        rect()
            .width(Size::px(26.0))
            .height(Size::px(26.0))
            .corner_radius(13.0)
            .center()
            .background(bk::theme::color(Palette::system().accent))
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt("Send")
            .a11y_focusable(true)
            .on_press(move |_| press.call(()))
            .help("Send")
            .child(
                Image::system(Symbol::Named("arrow.up"))
                    .font_size(13.0)
                    .font_weight(SymbolWeight::Bold)
                    .color(Rgba::rgb8(0xff, 0xff, 0xff)),
            )
    }
}

/// The height of a field of one to five lines, `width` wide.
fn field_height(text: &str, width: f32) -> f32 {
    let black = Color4f::new(0.0, 0.0, 0.0, 1.0);
    let lines = words(text, 14.0, 400, black, width).map_or(1.0, |words| words.block.height / LINE);
    lines.max(1.0) * LINE
}

impl Component for Composer {
    fn render(&self) -> impl IntoElement {
        let director = self.0.clone();
        let draft = use_state(String::new);
        let mut width = use_state(|| 0.0f32);
        let mut has_text = use_state(|| false);
        use_side_effect(move || {
            let is_written = !draft.read().trim().is_empty();
            if *has_text.peek() != is_written {
                with_animation(motion::POP, || has_text.set(is_written));
            }
        });
        let send = {
            let director = director.clone();
            move |effect: Option<MessageEffect>| {
                let mut draft = draft;
                let text = draft.peek().clone();
                let sample = effect.map_or("", MessageEffect::sample);
                let is_empty = text.trim().is_empty();
                director.send(if is_empty { sample } else { &text }, effect);
                draft.set(String::new());
            }
        };

        let palette = Palette::current();
        let color = bk::theme::color;
        let field = (*width.read() - 2.0 * 16.0 - 2.0 * (BUTTON + 8.0)).max(60.0);
        let button_room = if *has_text.read() { 34.0 } else { 0.0 };
        let room = field - PADDING.1 - PADDING.2 - button_room;
        let tall = field_height(&draft.read(), room);
        let shown = tall.min(5.0 * LINE);
        let submit = send.clone();
        let input = TextView::new(draft, BODY.family, 14.0, LINE, color(on_glass()))
            .auto_focus(true)
            .cursor(color(palette.accent))
            .height(Size::px(tall))
            .on_key(move |press: KeyPress| match press.key {
                // Option and Return start a new line, as in every text field of the Mac.
                Key::Named(NamedKey::Enter) if press.modifiers.is_empty() => {
                    submit(None);
                    true
                }
                // Escape closes what is open and leaves the keyboard here.
                Key::Named(NamedKey::Escape) => true,
                _ => false,
            });
        let prompt = draft.read().is_empty().then(|| {
            rect()
                .position(Position::new_absolute().top(PADDING.0).left(PADDING.1))
                .interactive(false)
                .child(
                    Text::new("Message")
                        .font(Font { size: 14, ..BODY })
                        .foreground_style(ShapeStyle::Color(Rgba {
                            a: if palette.label.r > 0.5 { 0.58 } else { 0.52 },
                            ..on_glass()
                        })),
                )
        });
        let press = send.clone();
        let arrow = has_text.read().then(|| {
            let press = press.clone();
            SendButton(Callback::new(move |()| press(None)))
        });
        let text = rect()
            .width(Size::px(field))
            .height(Size::px(shown + LINE))
            .child(
                rect()
                    .width(Size::px(room + PADDING.1))
                    .height(Size::px(shown + LINE))
                    .padding(Gaps::new(PADDING.0, PADDING.2, LINE - PADDING.0, PADDING.1))
                    .a11y_alt("Message")
                    .child(if tall > shown {
                        ScrollView::new().child(input).into_element()
                    } else {
                        input.into_element()
                    }),
            )
            .maybe_child(prompt)
            .child(
                rect()
                    .position(Position::new_absolute().bottom(4.0).right(4.0))
                    .child(
                        Presence::new(arrow)
                            .transition(Transition::scale(0.2).combined(Transition::OPACITY)),
                    ),
            )
            .glass_effect(
                Glass::REGULAR,
                Shape::RoundedRectangle {
                    radius: BUTTON / 2.0,
                    style: CornerStyle::Continuous,
                },
            );

        rect()
            .width(Size::fill())
            .direction(Direction::Horizontal)
            .content(Content::Normal)
            .cross_align(Alignment::End)
            .spacing(8.0)
            .padding((12.0, 16.0))
            .on_sized(move |event: Event<SizedEventData>| {
                width.set_if_modified(event.area.width());
            })
            .child(
                symbol_button("photo", "Send a Picture")
                    .on_press(move |_| director.send_picture())
                    .help("Send a Picture")
                    .glass_effect(Glass::REGULAR, Shape::Circle),
            )
            .child(text)
            .child(
                rect()
                    .width(Size::px(BUTTON))
                    .height(Size::px(BUTTON))
                    .help("Send With Effect")
                    .child(
                        MenuButton::system_image(
                            "Send With Effect",
                            Symbol::Ellipsis,
                            effects_menu(),
                        )
                        // The kit has no such symbol: the button leaves it out, and it is drawn over it.
                        .style(|style| MenuButtonStyle {
                            height: BUTTON,
                            icon_only_size: (BUTTON, BUTTON),
                            shape: Shape::Circle,
                            chevron: StateValue::new(ShapeStyle::Clear),
                            ..style
                        })
                        .on_activate(move |name: String| {
                            if let Some(effect) = MessageEffect::named(&name) {
                                send(Some(effect));
                            }
                        }),
                    )
                    .child(
                        symbol_face("sparkles")
                            .position(Position::new_absolute().top(0.0).left(0.0))
                            .interactive(false),
                    )
                    .glass_effect(Glass::REGULAR, Shape::Circle),
            )
    }
}

fn symbol_face(symbol: &'static str) -> Rect {
    rect()
        .width(Size::px(BUTTON))
        .height(Size::px(BUTTON))
        .center()
        .child(
            Image::system(Symbol::Named(symbol))
                .font_size(14.0)
                .font_weight(SymbolWeight::Medium)
                .color(on_glass()),
        )
}

fn symbol_button(symbol: &'static str, title: &'static str) -> Rect {
    symbol_face(symbol)
        .a11y_role(AccessibilityRole::Button)
        .a11y_alt(title)
        .a11y_focusable(true)
}

fn effects_menu() -> Vec<MenuItem> {
    let section = |title: &'static str, effects: &[MessageEffect]| {
        let items = effects
            .iter()
            .map(|effect| MenuItem::action(effect.name(), effect.title()));
        std::iter::once(MenuItem::header(title))
            .chain(items)
            .collect::<Vec<_>>()
    };
    [
        section("Bubble", &MessageEffect::BUBBLE),
        section("Text", &MessageEffect::TEXT),
        section("Screen", &MessageEffect::SCREEN),
    ]
    .join(&MenuItem::Separator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_grows_with_its_text() {
        assert_eq!(field_height("", 200.0), LINE);
        assert_eq!(field_height("Hello", 200.0), LINE);
        assert_eq!(field_height("Hello\n", 200.0), 2.0 * LINE);
        assert!(field_height(&"many words ".repeat(20), 200.0) > 5.0 * LINE);
    }
}

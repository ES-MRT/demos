//! Controls of SwiftUI's grouped forms that the kit has no element for.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use bk::interaction::use_interaction;
use bk::platform::{Timer, Timers};
use bk::prelude::*;
use ctdesign::LIST_GROUP;
use torin::prelude::{Content, Gaps, Position};

use crate::symbols::SystemImage;

/// Rows drawn by a page inside the card of a section, for what a `Row` cannot hold.
pub fn card(rows: impl IntoIterator<Item = Element>) -> Element {
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        let line = (index > 0).then(|| {
            rect()
                .width(Size::fill())
                .padding(Gaps::new(
                    0.0,
                    LIST_GROUP.row_padding_x,
                    0.0,
                    LIST_GROUP.separator_inset,
                ))
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::px(1.0))
                        .background_style(FormStyle::tengen().separator),
                )
        });
        rect().width(Size::fill()).maybe_child(line).child(
            rect()
                .width(Size::fill())
                .padding((LIST_GROUP.row_padding_y, LIST_GROUP.row_padding_x))
                .child(row),
        )
    });
    rect().width(Size::fill()).children(rows).into_element()
}

/// A label and what follows it to the trailing edge, as SwiftUI's `LabeledContent` and labelled `TextField`.
pub fn labeled(title: &'static str, field: impl IntoElement, trailing: Option<Element>) -> Element {
    HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(8.0)
        .child(Text::new(title))
        .child(rect().width(Size::flex(1.0)).offset_y(-1.0).child(field))
        .maybe_child(trailing)
        .into_element()
}

/// A label and a control that is taller than its text, which gives the row only a little more height.
pub fn control_row(title: &'static str, control: impl IntoElement) -> Element {
    lifted_row(title, -LIST_GROUP.control_overhang, control)
}

/// [`control_row`] for a control that starts `offset` points under the top of the label.
pub fn lifted_row(title: &'static str, offset: f32, control: impl IntoElement) -> Element {
    HStack::new()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Start)
        .child(Text::new(title).width(Size::flex(1.0)))
        .child(
            rect()
                .margin(Gaps::new(offset, 0.0, 0.0, 0.0))
                .child(control),
        )
        .into_element()
}

/// A text field of a form row: no bezel, and its text at the trailing edge.
pub fn form_field(text: State<String>, prompt: &'static str) -> TextField {
    TextField::new(text, prompt).style(|style| TextFieldStyle {
        text_align: TextAlign::End,
        padding_x: 0.0,
        ..style.plain()
    })
}

/// SwiftUI's `Button(_:systemImage:)` in the borderless style: a grey symbol, with its title only when asked.
#[derive(Clone, PartialEq)]
pub struct BorderlessButton {
    title: &'static str,
    symbol: &'static str,
    shows_title: bool,
    is_disabled: bool,
    on_press: Callback<(), ()>,
}

impl BorderlessButton {
    pub fn new(
        title: &'static str,
        symbol: &'static str,
        on_press: impl Into<Callback<(), ()>>,
    ) -> Self {
        Self {
            title,
            symbol,
            shows_title: false,
            is_disabled: false,
            on_press: on_press.into(),
        }
    }

    pub fn title_and_icon(mut self) -> Self {
        self.shows_title = true;
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

impl Component for BorderlessButton {
    fn render(&self) -> impl IntoElement {
        let interaction = use_interaction();
        let palette = Palette::current();
        let ink = match (self.is_disabled, interaction.pressed()) {
            (true, _) => palette.tertiary_label,
            (false, true) => palette.label,
            (false, false) => palette.secondary_label,
        };
        let on_press = self.on_press.clone();
        let button = interaction
            .attach(rect(), !self.is_disabled)
            .direction(Direction::Horizontal)
            .cross_align(Alignment::Center)
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(self.title)
            .maybe(!self.is_disabled, |button| {
                button.on_press(move |_| on_press.call(()))
            })
            .child(SystemImage::new(self.symbol).color(ink))
            .maybe_child(self.shows_title.then(|| {
                rect()
                    .padding((0.0, 0.0, 0.0, 9.0))
                    .child(Text::new(self.title).color(color(ink)))
            }));
        let button = interaction.focus_ring(button, 4.0);
        rect().help(self.title).child(button)
    }
}

/// SwiftUI's `Stepper(value:in:step:format:)`: a field with a stepper at its end. The arrow and page keys step too.
#[derive(Clone, PartialEq)]
pub struct NumberField {
    title: &'static str,
    value: State<f64>,
    range: (f64, f64),
    step: f64,
    page_step: f64,
    fraction_digits: usize,
}

impl NumberField {
    pub fn new(title: &'static str, value: State<f64>, range: (f64, f64)) -> Self {
        Self {
            title,
            value,
            range,
            step: 1.0,
            page_step: 1.0,
            fraction_digits: 0,
        }
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn page_step(mut self, step: f64) -> Self {
        self.page_step = step;
        self
    }

    pub fn fraction_digits(mut self, digits: usize) -> Self {
        self.fraction_digits = digits;
        self
    }
}

/// The number typed in `text`, rounded to `digits` after the point and held inside `range`.
fn parsed(text: &str, digits: usize, (low, high): (f64, f64)) -> Option<f64> {
    let number: f64 = text.trim().parse().ok()?;
    let scale = 10f64.powi(digits as i32);
    number
        .is_finite()
        .then(|| ((number * scale).round() / scale).clamp(low, high))
}

/// `value` with at most `digits` digits after the point.
fn formatted(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    match digits {
        0 => text,
        _ => text.trim_end_matches('0').trim_end_matches('.').to_string(),
    }
}

impl Component for NumberField {
    fn render(&self) -> impl IntoElement {
        let (mut value, range, digits) = (self.value, self.range, self.fraction_digits);
        let current = *value.read();
        let mut text = use_state(|| formatted(current, digits));
        use_side_effect(move || text.set_if_modified(formatted(*value.read(), digits)));
        let focus = use_focus_state::<()>();
        let mut commit = move || {
            // An untouched text would round the value.
            if *text.peek() != formatted(*value.peek(), digits)
                && let Some(number) = parsed(&text.peek(), digits, range)
            {
                value.set_if_modified(number);
            }
            let shown = formatted(*value.peek(), digits);
            text.set_if_modified(shown);
        };
        use_side_effect(move || {
            if focus.get().is_none() {
                commit();
            }
        });
        let mut change = move |by: f64| {
            commit();
            let stepped = *value.peek() + by;
            value.set_if_modified(stepped.clamp(range.0, range.1));
        };
        let (step, page) = (self.step, self.page_step);
        let palette = Palette::current();
        let is_focused = focus.get().is_some();
        rect()
            .width(Size::px(80.0))
            .height(Size::px(24.0))
            .corner_radius(6.0)
            .direction(Direction::Horizontal)
            .background(color(palette.text_background))
            .border(
                Border::new()
                    .width(if is_focused { 3.0 } else { 1.0 })
                    .alignment(BorderAlignment::Outer)
                    .fill(color(if is_focused {
                        palette.ring_accent
                    } else {
                        palette.control_border
                    })),
            )
            .a11y_role(AccessibilityRole::SpinButton)
            .a11y_alt(self.title)
            .a11y_builder(move |node| node.set_numeric_value(current as f64))
            // shortcut: the kit's field keeps the key presses, so a held arrow steps once, on release; use
            // its key hook when it has one.
            .on_global_key_up(move |event: Event<KeyboardEventData>| {
                if focus.get().is_none() {
                    return;
                }
                match event.key {
                    Key::Named(NamedKey::ArrowUp) => change(step),
                    Key::Named(NamedKey::ArrowDown) => change(-step),
                    Key::Named(NamedKey::PageUp) => change(page),
                    Key::Named(NamedKey::PageDown) => change(-page),
                    _ => {}
                }
            })
            .child(
                rect()
                    .width(Size::px(60.0))
                    .padding((4.0, 10.0, 0.0, 6.0))
                    .child(
                        form_field(text, self.title)
                            .autocorrection_disabled(true)
                            .on_submit(move |_| commit())
                            .focused(focus, ()),
                    ),
            )
            .child(
                rect()
                    .width(Size::px(20.0))
                    .height(Size::fill())
                    .child(StepArrow {
                        is_up: true,
                        on_step: Callback::new(move |()| change(step)),
                    })
                    .child(
                        rect()
                            .position(Position::new_absolute().top(11.5).left(3.0))
                            .width(Size::px(14.0))
                            .height(Size::px(1.0))
                            .background(color(palette.separator_strong)),
                    )
                    .child(StepArrow {
                        is_up: false,
                        on_step: Callback::new(move |()| change(-step)),
                    }),
            )
    }
}

/// One half of a stepper. It steps on the press and goes on while it is held.
#[derive(PartialEq)]
struct StepArrow {
    is_up: bool,
    on_step: Callback<(), ()>,
}

impl Component for StepArrow {
    fn render(&self) -> impl IntoElement {
        let turn = use_hook(|| Rc::new(Cell::new(0u32)));
        let repeating = use_hook(|| Rc::new(Cell::new(None::<Timer>)));
        let release = {
            let (turn, repeating) = (turn.clone(), repeating.clone());
            move || {
                turn.set(turn.get() + 1);
                if let Some(timer) = repeating.take() {
                    timer.invalidate();
                }
            }
        };
        use_drop({
            let release = release.clone();
            move || release()
        });
        let leave = release.clone();
        let on_step = self.on_step.clone();
        let pressed = on_step.clone();
        rect()
            .width(Size::fill())
            .height(Size::px(12.0))
            .center()
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(if self.is_up { "Increment" } else { "Decrement" })
            .on_pointer_down(move |event: Event<PointerEventData>| {
                if !event.is_primary() {
                    return;
                }
                on_step.call(());
                let (started, turn) = (turn.get(), turn.clone());
                let (repeating, on_step) = (repeating.clone(), on_step.clone());
                Timers::get().after(Duration::from_millis(500), move || {
                    if turn.get() == started {
                        let on_step = on_step.clone();
                        repeating.set(Some(
                            Timers::get()
                                .every(Duration::from_millis(75), move || on_step.call(())),
                        ));
                    }
                });
            })
            .on_press(move |event: Event<PressEventData>| {
                if let PressEventData::Accessibility(_) = event.data() {
                    pressed.call(());
                }
            })
            .on_pointer_leave(move |_| leave())
            .on_global_pointer_up(move |_| release())
            .child(
                SystemImage::new(if self.is_up {
                    "chevron.up"
                } else {
                    "chevron.down"
                })
                .font(10.0)
                .font_weight(SymbolWeight::Semibold)
                .color(Palette::current().secondary_label),
            )
    }
}

/// Keys and clicks for the tests of the pages.
#[cfg(test)]
pub mod testing {
    use std::time::Duration;

    use bk::prelude::*;
    use bk::testing::TestWindow;
    use freya_core::events::platform::{KeyboardEventName, PlatformEvent};

    pub fn release(window: &mut TestWindow, key: NamedKey) {
        window.runner.send_event(PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyUp,
            key: Key::Named(key),
            code: Code::Unidentified,
            modifiers: Modifiers::default(),
        });
        settle(window);
    }

    pub fn click(window: &mut TestWindow, at: (f64, f64)) {
        window.runner.move_cursor(at);
        settle(window);
        window.runner.press_cursor(at);
        window.runner.release_cursor(at);
        settle(window);
    }

    pub fn settle(window: &mut TestWindow) {
        window.runner.poll_n(Duration::from_millis(1), 5);
    }
}

#[cfg(test)]
mod tests {
    use bk::testing::TestWindow;
    use torin::prelude::Size2D;

    use super::testing::{click, release};
    use super::*;

    thread_local! {
        static VALUE: Cell<f64> = const { Cell::new(0.0) };
        static ORIGIN: Cell<(f64, f64)> = const { Cell::new((0.0, 0.0)) };
    }

    fn field() -> impl IntoElement {
        let value = use_state(|| 50.0);
        VALUE.set(*value.read());
        rect()
            .on_sized(|event: Event<SizedEventData>| {
                ORIGIN.set((event.area.min_x().into(), event.area.min_y().into()))
            })
            .child(NumberField::new("Number", value, (0.0, 100.0)).page_step(10.0))
    }

    #[test]
    fn the_keys_and_the_arrows_step_a_number_inside_its_range() {
        let app = Application::new("local.number").window("Number", field);
        let mut window = TestWindow::new(app, Size2D::new(300.0, 100.0));
        release(&mut window, NamedKey::ArrowUp);
        let (x, y) = ORIGIN.get();
        assert_eq!(VALUE.get(), 50.0, "a field without the focus takes no keys");
        click(&mut window, (x + 30.0, y + 12.0));
        release(&mut window, NamedKey::ArrowUp);
        assert_eq!(VALUE.get(), 51.0);
        release(&mut window, NamedKey::PageDown);
        assert_eq!(VALUE.get(), 41.0);
        for _ in 0..5 {
            release(&mut window, NamedKey::PageDown);
        }
        assert_eq!(VALUE.get(), 0.0);
        click(&mut window, (x + 70.0, y + 6.0));
        assert_eq!(VALUE.get(), 1.0);
    }

    #[test]
    fn typed_numbers_are_rounded_and_held_in_range() {
        assert_eq!(parsed(" 49.6 ", 0, (0.0, 100.0)), Some(50.0));
        assert_eq!(parsed("0.00126", 4, (0.0001, 0.01)), Some(0.0013));
        assert_eq!(parsed("-3", 0, (0.0, 100.0)), Some(0.0));
        assert_eq!(formatted(0.0013, 5), "0.0013");
        assert_eq!(parsed("ten", 0, (0.0, 100.0)), None);
        assert_eq!(parsed("inf", 0, (0.0, 100.0)), None);
    }
}

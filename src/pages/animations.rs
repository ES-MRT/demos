use std::time::Instant;

use bk::prelude::*;

use crate::animation_player::{AnimationPlayer, Easing, Phase, SpringSettings, TimedSettings};
use crate::layout::{form_page, is_window_active};
use crate::page::Page;
use crate::symbols::SystemImage;

const TIMED: usize = 0;
const BALL: f32 = 30.0;

/// Curves and springs with their parameters, and a player for them.
#[derive(PartialEq)]
pub struct AnimationsPage;

/// The settings of both modes, each in a state of its own because its control writes it.
#[derive(Clone, Copy, PartialEq)]
struct Settings {
    mode: State<usize>,
    easing: State<usize>,
    milliseconds: State<f64>,
    repeat_count: State<f64>,
    reverse: State<bool>,
    alternate: State<bool>,
    velocity: State<f64>,
    damping: State<f64>,
    mass: State<f64>,
    stiffness: State<f64>,
    epsilon: State<f64>,
    clamp: State<bool>,
}

impl Settings {
    fn is_timed(self) -> bool {
        *self.mode.read() == TIMED
    }

    fn timed(self) -> TimedSettings {
        TimedSettings {
            easing: Easing::groups()
                .concat()
                .get(*self.easing.read())
                .copied()
                .unwrap_or(Easing::Linear),
            milliseconds: *self.milliseconds.read(),
            repeat_count: self.repeat_count.read().round(),
            reverse: *self.reverse.read(),
            alternate: *self.alternate.read(),
        }
    }

    fn spring(self) -> SpringSettings {
        SpringSettings {
            velocity: *self.velocity.read(),
            damping: *self.damping.read(),
            mass: *self.mass.read(),
            stiffness: *self.stiffness.read(),
            epsilon: *self.epsilon.read(),
            clamp: *self.clamp.read(),
        }
    }

    fn total_duration(self) -> f64 {
        if self.is_timed() {
            self.timed().total_duration()
        } else {
            self.spring().total_duration()
        }
    }
}

impl Component for AnimationsPage {
    fn render(&self) -> impl IntoElement {
        let settings = Settings {
            mode: use_state(|| TIMED),
            easing: use_state(|| {
                let title = "Ease-In-Out (Cubic)";
                let easings = Easing::groups().concat();
                easings
                    .iter()
                    .position(|easing| easing.title() == title)
                    .unwrap_or(0)
            }),
            milliseconds: use_state(|| 500.0),
            repeat_count: use_state(|| 1.0),
            reverse: use_state(|| false),
            alternate: use_state(|| false),
            velocity: use_state(|| 0.0),
            damping: use_state(|| 10.0),
            mass: use_state(|| 1.0),
            stiffness: use_state(|| 100.0),
            epsilon: use_state(|| 0.001),
            clamp: use_state(|| false),
        };
        let mut player = use_state(AnimationPlayer::default);
        let mode = *settings.mode.read();
        use_side_effect_with_deps(&mode, move |_| player.write().reset());

        let sample = VStack::new()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(24.0)
            .padding((26.0, 10.0))
            .child(Sample { settings, player })
            .child(PlaybackButtons(player));
        let picker = rect().width(Size::fill()).center().padding(10.0).child(
            SegmentedControl::new("Animation", settings.mode)
                .segment("Timed")
                .segment("Spring")
                .style(|style| SegmentedControlStyle {
                    equal_segments: true,
                    ..style
                })
                .width(Size::px(250.0)),
        );
        let parameters = match mode {
            TIMED => timed_settings(settings),
            _ => spring_settings(settings),
        };
        form_page(
            Page::Animations,
            "use_animation_timeline, AnimationPlayer, Easing",
            Some(
                "Animations of the kit cannot be paused or skipped, so a timeline asks the curve or the spring for \
                its value on every frame. The kit has only a few of these curves; the others are short formulas of \
                this app, and so are the springs. The sample also plays with Reduce Motion on, because only you can \
                start it.",
            ),
            [
                Section::new().illustration(sample),
                Section::new().illustration(picker),
                parameters,
            ],
        )
    }
}

fn number_row(title: &'static str, field: NumberField) -> Row {
    Row::new(title).control(
        rect()
            .height(Size::px(24.0))
            .margin((-4.0, 0.0, 0.0, 0.0))
            .child(field),
    )
}

fn timed_settings(settings: Settings) -> Section {
    let easing = Easing::groups().into_iter().enumerate().fold(
        PopUpButton::new("Easing", settings.easing),
        |button, (index, group)| {
            let button = match index {
                0 => button,
                _ => button.separator(),
            };
            group
                .into_iter()
                .fold(button, |button, easing| button.item(easing.title()))
        },
    );
    Section::new()
        .row(Row::new("Easing").control(easing))
        .row(number_row(
            "Duration (ms)",
            NumberField::new("Duration (ms)", settings.milliseconds)
                .range(100.0..=4000.0)
                .step(50.0)
                .page_step(100.0),
        ))
        .row(number_row(
            "Repeat Count",
            NumberField::new("Repeat Count", settings.repeat_count)
                .range(0.0..=10.0)
                .page_step(1.0),
        ))
        .row(Row::toggle("Reverse", settings.reverse))
        .row(Row::toggle("Alternate", settings.alternate))
        .footer("A repeat count of 0 repeats forever.")
}

fn spring_settings(settings: Settings) -> Section {
    Section::new()
        .row(number_row("Initial Velocity", NumberField::new("Initial Velocity", settings.velocity).range(-1000.0..=1000.0).page_step(10.0)))
        .row(number_row("Damping", NumberField::new("Damping", settings.damping).range(0.0..=1000.0).page_step(10.0)))
        .row(number_row("Mass", NumberField::new("Mass", settings.mass).range(0.0..=100.0).page_step(10.0)))
        .row(number_row("Stiffness", NumberField::new("Stiffness", settings.stiffness).range(0.0..=1000.0).page_step(10.0)))
        .row(number_row("Epsilon", NumberField::new("Epsilon", settings.epsilon).range(0.0001..=0.01).step(0.001).page_step(0.001).fraction_digits(5)))
        .row(Row::toggle("Clamp", settings.clamp))
        .footer(
            "Epsilon is how close to the end the spring counts as settled. Without damping it never settles.",
        )
}

/// The ball in its lane. A view of its own, so that only it is made again on every frame.
#[derive(PartialEq)]
struct Sample {
    settings: Settings,
    player: State<AnimationPlayer>,
}

impl Component for Sample {
    fn render(&self) -> impl IntoElement {
        let (settings, mut player) = (self.settings, self.player);
        let phase = player.read().phase();
        use_animation_timeline(phase == Phase::Playing);
        let mut lane = use_state(|| 0.0f32);
        let elapsed = player.read().elapsed(Instant::now());
        let has_ended = phase == Phase::Finished || elapsed >= settings.total_duration();
        let is_over = phase == Phase::Playing && has_ended;
        use_side_effect_with_deps(&is_over, move |is_over| {
            if *is_over {
                player.write().finish();
            }
        });
        let value = match (phase, settings.is_timed()) {
            (Phase::Idle, _) => 0.0,
            (_, true) if has_ended => settings.timed().end_value(),
            (_, true) => settings.timed().value(elapsed),
            (_, false) if has_ended => 1.0,
            (_, false) => settings.spring().value(elapsed),
        };
        rect()
            .width(Size::fill())
            .max_width(Size::px(400.0))
            .height(Size::px(BALL))
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Sample")
            .a11y_builder(move |node| node.set_value(format!("{phase:?}")))
            .on_sized(move |event: Event<SizedEventData>| lane.set_if_modified(event.area.width()))
            .child(
                rect()
                    .width(Size::px(BALL))
                    .height(Size::px(BALL))
                    .corner_radius(BALL / 2.0)
                    .offset_x(value as f32 * (*lane.read() - BALL))
                    .background_style(ShapeStyle::System(SystemColor::Green))
                    // The light from above of SwiftUI's `Color.gradient`.
                    .child(
                        rect().expanded().corner_radius(BALL / 2.0).background(
                            LinearGradient::new()
                                .angle(0.0)
                                .stop((Color::from_argb(60, 255, 255, 255), 0.0))
                                .stop((Color::from_argb(0, 255, 255, 255), 100.0)),
                        ),
                    ),
            )
    }
}

#[derive(PartialEq)]
struct PlaybackButtons(State<AnimationPlayer>);

impl Component for PlaybackButtons {
    fn render(&self) -> impl IntoElement {
        let mut player = self.0;
        let phase = player.read().phase();
        let is_active = is_window_active();
        let label = Palette::current().label;
        let round = |title: &'static str, symbol: &'static str, size: f32, enabled: bool| {
            let is_prominent = size > 24.0;
            let ink = match (enabled, is_prominent && is_active) {
                (_, true) => Palette::current().on_accent,
                (true, _) => label,
                (false, _) => Rgba {
                    a: label.a * 0.3,
                    ..label
                },
            };
            Button::new(title)
                .label(move || {
                    SystemImage::new(symbol)
                        .font(if is_prominent { 15.0 } else { 13.0 })
                        .color(ink)
                        .centered()
                })
                .disabled(!enabled)
                .style(move |style| ButtonStyle {
                    height: size,
                    ..style.circular()
                })
        };
        // One button for both, so it keeps the keyboard focus.
        let is_playing = phase == Phase::Playing;
        let (title, symbol) = match is_playing {
            true => ("Pause", "pause.fill"),
            false => ("Play", "play.fill"),
        };
        HStack::new()
            .cross_align(Alignment::Center)
            .spacing(18.0)
            .child(
                round("Reset", "backward.end.fill", 24.0, phase != Phase::Idle)
                    .on_press(move |_| player.write().reset()),
            )
            .child(
                round(title, symbol, 32.0, true)
                    .style(move |style| match is_active {
                        true => style.bordered_prominent(),
                        false => style,
                    })
                    .on_press(move |_| {
                        let now = Instant::now();
                        if is_playing {
                            player.write().pause(now);
                        } else {
                            player.write().play(now);
                        }
                    }),
            )
            .child(
                round(
                    "Skip to End",
                    "forward.end.fill",
                    24.0,
                    phase != Phase::Finished,
                )
                .on_press(move |_| player.write().finish()),
            )
    }
}

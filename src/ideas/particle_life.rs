use bk::canvas::{AnimatedCanvas, use_drawing};
use std::cell::Cell;
use std::rc::Rc;

use bk::animation::use_reduced_motion;
use bk::interaction::use_interaction;
use bk::menu::MenuItem;
use bk::prelude::*;
use skia_safe::Point;
use torin::prelude::Position;

use super::fluid_ink::titled_button;
use super::particle_life_scene::{Attractions, KINDS, ParticleLifeScene, Preset};
use crate::layout::{IdeaPage, Source, Study, labeled};
use crate::page::Page;
use crate::stage_drag::{Press, location};

pub const STUDY: Study = Study {
    page: Page::ParticleLife,
    elements: "Stage, threads and a grid, Skia vertices with SkSL, a grid of buttons",
    steps: &[
        "Every dot has one of six colours. A table says how much each colour is drawn to each other colour. The row is who feels it, the column is whom it feels it for.",
        "The table need not be fair. If red likes blue and blue flees from red, red hunts blue for ever. In real physics each push has an equal push back; here it does not, and that is where the life comes from.",
        "Each frame, every dot adds up the pulls of all dots within reach. Very close dots always push apart, so nothing falls into one point. Further out the pull grows, is strongest halfway, and fades to nothing.",
        "Friction eats half of the speed every twentieth of a second. Without it the unfair forces would heat everything up until it is only noise.",
        "The dots are sorted into squares one reach wide, so each of the 7,168 is compared only with the dots around it. A few threads share the work, eight pairs at a time. They read a copy of the old places, so the order does not matter.",
        "A dot is a small square with a round picture on it. The glow is a second, larger and faint one: added up as light in dark mode, laid on like watercolour in light mode.",
    ],
    sources: &[
        Source {
            title: "Particle Life by Hunar Ahmad",
            detail: "The table of random rules, in a page of JavaScript and in C++.",
            url: "https://github.com/hunar4321/particle-life",
        },
        Source {
            title: "Clusters by Jeffrey Ventrella",
            detail: "The older system that inspired Particle Life.",
            url: "https://ventrella.com/Clusters/",
        },
        Source {
            title: "Particle Life Framework by Tom Mohr",
            detail: "Forces as a function of distance and rule, dots sorted into containers.",
            url: "https://github.com/tom-mohr/particle-life",
        },
        Source {
            title: "Particle Life in WebGPU by Nikita Lisitsa",
            detail: "Friction that does not depend on the frame rate, and a grid for far more dots.",
            url: "https://lisyarus.github.io/blog/posts/particle-life-simulation-in-browser-using-webgpu.html",
        },
    ],
};

const PUSH: usize = 1;

/// SwiftUI's `.snappy`.
const SNAPPY: Animation = Animation::Spring {
    duration_ms: 500,
    bounce: 0.15,
};

#[derive(PartialEq)]
pub struct ParticleLifePage;

impl Component for ParticleLifePage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(ParticleLifeScene::new);
        let mut attractions = use_state(|| Preset::Worms.attractions());
        let pointer = use_state(|| 0usize);
        let mut shows_rules = use_state(|| true);
        let mut is_paused = use_state(|| false);
        let size = use_hook(|| Rc::new(Cell::new((1.0f32, 1.0f32))));
        let press = use_hook(Press::default);
        let reduce_motion = use_reduced_motion();
        // With Reduce Motion the page opens as a still picture; Play is the user's choice.
        use_side_effect(move || {
            if *reduce_motion.read() {
                is_paused.set_if_modified(true);
            }
        });
        {
            let mut scene = scene.borrow_mut();
            scene.attractions = *attractions.read();
            scene.pull = if *pointer.read() == PUSH { -1.0 } else { 1.0 };
            scene.is_dark = bk::theme::resolved().scheme.is_dark();
        }

        let follow = {
            let (scene, size) = (scene.clone(), size.clone());
            move |place: Point| {
                let (width, height) = size.get();
                scene.borrow_mut().pointer = Some(Point::new(place.x / width, place.y / height));
            }
        };
        let (hovered, left, lifted, pulsed) =
            (follow.clone(), scene.clone(), scene.clone(), scene.clone());
        let stage = press
            .attach(
                rect().expanded(),
                move |drag| follow(drag.location),
                move |_| {
                    // Let go outside: no pointer is over the dots.
                    let mut scene = lifted.borrow_mut();
                    let inside = |at: f32| (0.0..=1.0).contains(&at);
                    scene.pointer = (scene.pointer).filter(|at| inside(at.x) && inside(at.y));
                },
            )
            .on_pointer_move(move |event: Event<PointerEventData>| hovered(location(&event)))
            .on_pointer_leave(move |_| {
                if !press.is_held() {
                    left.borrow_mut().pointer = None;
                }
            })
            .on_sized(move |event: Event<SizedEventData>| {
                size.set((event.area.width().max(1.0), event.area.height().max(1.0)));
            })
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Coloured dots that chase and avoid each other")
            .child(AnimatedCanvas::new(scene).paused(*is_paused.read()));
        let transition = match *reduce_motion.read() {
            true => Transition::OPACITY,
            false => Transition::move_edge(Edge::Trailing).combined(Transition::OPACITY),
        };
        let editor = (*shows_rules.read()).then_some(AttractionEditor(attractions));
        let stage = rect().expanded().child(stage).child(
            rect()
                .position(Position::new_absolute().top(12.0).right(12.0))
                .child(Presence::new(editor).transition(transition)),
        );

        let (play, play_symbol) = match *is_paused.read() {
            true => ("Play", "play.fill"),
            false => ("Pause", "pause.fill"),
        };
        IdeaPage::new()
            .stage(stage)
            .control(
                HStack::new()
                    .child(labeled("Preset", PresetPicker(attractions)))
                    .child(
                        titled_button("Randomize", "dice", 24.0)
                            .on_press(move |()| attractions.set(Attractions::random())),
                    ),
            )
            .control(labeled(
                "Pointer",
                SegmentedControl::new("Pointer", pointer)
                    .segment("Attract")
                    .segment("Push")
                    .style(|style| SegmentedControlStyle {
                        equal_segments: true,
                        ..style
                    }),
            ))
            .control(
                HStack::new()
                    .child(
                        rect()
                            .child(titled_button("Pulse", "burst", 26.0).on_press(move |()| {
                                is_paused.set_if_modified(false);
                                pulsed.borrow_mut().send_pulse();
                            }))
                            .help("Push everything away from the middle"),
                    )
                    .child(
                        titled_button("Rules", "square.grid.3x3.fill", 24.0)
                            .toggled(*shows_rules.read())
                            .on_press(move |()| with_animation(SNAPPY, || shows_rules.toggle())),
                    )
                    .child(
                        Button::new(play)
                            .label(move || Image::system(Symbol::Named(play_symbol)))
                            .style(|style| ButtonStyle {
                                height: 21.0,
                                ..style
                            })
                            .on_press(move |()| is_paused.toggle())
                            .help(play),
                    ),
            )
    }
}

/// The presets, with "Custom" before them once the user has changed a rule.
#[derive(PartialEq)]
struct PresetPicker(State<Attractions>);

impl Component for PresetPicker {
    fn render(&self) -> impl IntoElement {
        let mut attractions = self.0;
        let shown = |attractions: Attractions| {
            Preset::ALL
                .iter()
                .position(|preset| preset.attractions() == attractions)
        };
        // The rules that `choice` was set for.
        let seen = use_hook(|| Rc::new(Cell::new(*attractions.peek())));
        let mut choice = use_state(|| shown(*attractions.peek()).unwrap_or(0));
        use_side_effect(move || {
            let (current, chosen) = (*attractions.read(), *choice.read());
            if seen.replace(current) != current {
                choice.set_if_modified(shown(current).unwrap_or(0));
                return;
            }
            let customs = usize::from(shown(current).is_none());
            if let Some(preset) = chosen.checked_sub(customs).map(|index| Preset::ALL[index]) {
                attractions.set_if_modified(preset.attractions());
            }
        });
        let picker = PopUpButton::new("Preset", choice);
        let picker = match shown(*attractions.read()) {
            Some(_) => picker,
            None => picker.item("Custom"),
        };
        (Preset::ALL.iter())
            .fold(picker, |picker, preset| picker.item(preset.name()))
            .width(Size::px(98.0))
    }
}

const NAMES: [&str; KINDS] = ["red", "orange", "yellow", "green", "blue", "purple"];

/// The system's colour of each kind, in the order of [`NAMES`], as text and shapes on glass show it: stronger than
/// elsewhere, here as far as sRGB goes.
const LIGHT_COLORS: [(u8, u8, u8); KINDS] = [
    (255, 0, 29),
    (255, 104, 0),
    (255, 179, 0),
    (0, 193, 41),
    (0, 120, 244),
    (210, 0, 199),
];
const DARK_COLORS: [(u8, u8, u8); KINDS] = [
    (255, 0, 84),
    (255, 172, 33),
    (255, 254, 0),
    (0, 255, 113),
    (0, 187, 255),
    (255, 36, 255),
];

fn kind_color(kind: usize) -> Rgba {
    let (r, g, b) = match bk::theme::resolved().scheme.is_dark() {
        true => DARK_COLORS[kind],
        false => LIGHT_COLORS[kind],
    };
    Rgba::rgba8(r, g, b, 1.0)
}

/// Text on glass: all black or white, without the label's transparency.
fn ink() -> Rgba {
    match bk::theme::resolved().scheme.is_dark() {
        true => Rgba::rgba8(255, 255, 255, 1.0),
        false => Rgba::rgba8(0, 0, 0, 1.0),
    }
}

/// The table of rules. A click makes a cell friendlier; from the top it starts again at the bottom.
#[derive(PartialEq)]
struct AttractionEditor(State<Attractions>);

impl Component for AttractionEditor {
    fn render(&self) -> impl IntoElement {
        let dot = |kind: usize, width: f32, height: f32| {
            rect()
                .width(Size::px(width))
                .height(Size::px(height))
                .center()
                .child(
                    rect()
                        .width(Size::px(10.0))
                        .height(Size::px(10.0))
                        .corner_radius(5.0)
                        .background(bk::theme::color(kind_color(kind))),
                )
        };
        let line = || rect().direction(Direction::Horizontal).spacing(3.0);
        let heads = line()
            .child(rect().width(Size::px(12.0)).height(Size::px(12.0)))
            .children((0..KINDS).map(|kind| dot(kind, 24.0, 12.0).into_element()));
        let rows = (0..KINDS).map(|row| {
            line()
                .child(dot(row, 12.0, 24.0))
                .children((0..KINDS).map(|column| {
                    AttractionCell {
                        attractions: self.0,
                        row,
                        column,
                    }
                    .into_element()
                }))
                .into_element()
        });
        let legend = |symbol: &'static str, title: &'static str, kind: usize| {
            let ink = kind_color(kind);
            rect()
                .direction(Direction::Horizontal)
                .cross_align(Alignment::Center)
                .child(
                    rect().width(Size::px(19.0)).child(
                        Image::system(Symbol::Named(symbol))
                            .font_size(10.0)
                            .color(ink),
                    ),
                )
                .child(
                    Text::new(title)
                        .font_size(10.0)
                        .color(bk::theme::color(ink)),
                )
        };
        rect()
            .padding(12.0)
            .spacing(8.0)
            .child(
                Text::new("Who Likes Whom")
                    .font(HEADLINE)
                    .color(bk::theme::color(ink())),
            )
            .child(rect().spacing(3.0).child(heads).children(rows))
            .child(
                rect()
                    .direction(Direction::Horizontal)
                    .spacing(10.0)
                    .offset_y(-1.0)
                    .child(legend("plus", "Drawn", BLUE))
                    .child(legend("minus", "Avoids", ORANGE)),
            )
            .glass_effect(
                Glass::REGULAR,
                Shape::RoundedRectangle {
                    radius: 18.0,
                    style: CornerStyle::Continuous,
                },
            )
    }
}

const ORANGE: usize = 1;
const BLUE: usize = 4;

#[derive(PartialEq)]
struct AttractionCell {
    attractions: State<Attractions>,
    row: usize,
    column: usize,
}

/// A rule as a percentage; `+` for a positive one if `has_sign`.
fn percent(value: f32, has_sign: bool) -> String {
    let sign = if has_sign && value > 0.0 { "+" } else { "" };
    format!("{sign}{:.0}%", value * 100.0)
}

impl Component for AttractionCell {
    fn render(&self) -> impl IntoElement {
        let interaction = use_interaction();
        let (attractions, row, column) = (self.attractions, self.row, self.column);
        let value = attractions.read().get(row, column);
        let set = move |value: f32| {
            let mut attractions = attractions;
            attractions.write().set(row, column, value);
        };
        let step = move |by: f32| set(attractions.peek().get(row, column) + by);
        let tint = kind_color(if value > 0.0 { BLUE } else { ORANGE });
        // The colour over the faint grey of an empty cell.
        let (tint_a, base_a) = (value.abs() * 0.9, 0.1 * (1.0 - value.abs() * 0.9));
        let ink = ink();
        let mix = |tint: f32, ink: f32| (tint * tint_a + ink * base_a) / (tint_a + base_a);
        let fill = Rgba {
            r: mix(tint.r, ink.r),
            g: mix(tint.g, ink.g),
            b: mix(tint.b, ink.b),
            a: tint_a + base_a,
        };
        let symbol = (value != 0.0).then(|| {
            Image::system(Symbol::Named(if value > 0.0 { "plus" } else { "minus" }))
                .font_size(9.0)
                .font_weight(SymbolWeight::Bold)
                .color(match value.abs() > 0.5 {
                    true => Rgba::rgba8(255, 255, 255, 1.0),
                    false => ink,
                })
        });
        let text = percent(value, true);
        let label = format!("{} to {}", NAMES[row], NAMES[column]);
        let help = format!("{}{}: {text}", label[..1].to_uppercase(), &label[1..]);
        let choices = [1.0, 0.5, 0.0, -0.5, -1.0];
        let items = choices
            .map(|choice| MenuItem::action(choice.to_string(), percent(choice, false)))
            .to_vec();
        let button = interaction
            .attach(rect(), true)
            .width(Size::px(24.0))
            .height(Size::px(24.0))
            .center()
            .corner_radius(CornerRadius::new_all(5.0).with_smoothing(0.6))
            .background(bk::theme::color(fill))
            .opacity(if interaction.pressed() { 0.75 } else { 1.0 })
            .a11y_role(AccessibilityRole::Button)
            .a11y_alt(help.clone())
            // The rule is in the name: AccessKit shows a button's value in place of its name.
            .a11y_builder(|node| {
                node.add_action(AccessibilityAction::Increment);
                node.add_action(AccessibilityAction::Decrement);
            })
            .on_accessibility_action(
                move |event: Event<AccessibilityActionEventData>| match event.action {
                    AccessibilityAction::Increment => step(0.25),
                    AccessibilityAction::Decrement => step(-0.25),
                    _ => {}
                },
            )
            .on_press(move |_| set(if value >= 1.0 { -1.0 } else { value + 0.25 }))
            .on_key_down(move |event: Event<KeyboardEventData>| {
                match event.key {
                    Key::Named(NamedKey::ArrowUp) => step(0.25),
                    Key::Named(NamedKey::ArrowDown) => step(-0.25),
                    _ => return,
                }
                event.stop_propagation();
                event.prevent_default();
            })
            .context_menu(items, move |choice: String| {
                if let Ok(value) = choice.parse() {
                    set(value);
                }
            })
            .maybe_child(symbol);
        // Around the button: the tooltip's handlers would take the place of its own.
        rect().child(interaction.focus_ring(button, 5.0)).help(help)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_is_read_as_a_percentage() {
        assert_eq!(percent(0.25, true), "+25%");
        assert_eq!(percent(-1.0, true), "-100%");
        assert_eq!(
            (percent(0.0, true), percent(0.5, false)),
            ("0%".into(), "50%".into())
        );
    }
}

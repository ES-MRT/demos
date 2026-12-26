use std::cell::Cell;
use std::rc::Rc;

use bk::animation::use_reduced_motion;
use bk::canvas::{AnimatedCanvas, use_drawing};
use bk::gesture::{DragGesture, DragValue, HoverPhase};
use bk::prelude::*;
use skia_safe::Point;
use torin::prelude::Position;

use super::light_table_scene::LightTableScene;
use crate::layout::{IdeaPage, Source, Study, labeled};
use crate::page::Page;
use crate::swatch_picker::SwatchPicker;

pub const STUDY: Study = Study {
    page: Page::LightTable,
    elements: "Stage, SkSL passes over textures, DragGesture, SwatchPicker",
    steps: &[
        "Everything you paint is a texture: lamps have a colour, walls are solid and dark. Jump flooding turns it into a map of distances, so a ray can leap over empty space.",
        "Near a wall, light changes from pixel to pixel but a few directions are enough. Far away it is the other way round. Radiance cascades build on this trade.",
        "The first cascade has a probe at every cell, 4 directions and very short rays. Each next one has a quarter of the probes, four times the directions and rays four times as long. So all six cost the same.",
        "They are merged from far to near. A ray that hits something keeps that light. A ray that passes asks the next cascade what lies further on.",
        "Blending the four probes around a point too early draws rings around lamps. Here every ray is aimed at each of the four in turn, and only the finished answers are blended.",
        "Walls also throw back a part of the light they received in the last frame, so light goes around corners. Nothing is random, so there is no noise to clean up.",
    ],
    sources: &[
        Source {
            title: "Radiance Cascades for GameMaker",
            detail: "Yaazarai. Compact shaders with several cures for the rings, among them the bilinear fix.",
            url: "https://github.com/Yaazarai/GMShaders-Radiance-Cascades",
        },
        Source {
            title: "Shaders_RadianceCascades",
            detail: "SimonDev. The same idea step by step, each in its own pass.",
            url: "https://github.com/simondevyoutube/Shaders_RadianceCascades",
        },
        Source {
            title: "Building Real-Time Global Illumination",
            detail: "Jason McGhee. An article you can paint in.",
            url: "https://jason.today/rc",
        },
        Source {
            title: "Holographic Radiance Cascades",
            detail: "Freeman, Sannikov and Margel, 2025. A sharper successor for small lamps and hard shadows.",
            url: "https://arxiv.org/abs/2505.02041",
        },
    ],
};

/// The light each colour emits, linear, and its swatch.
const LIGHTS: [(&str, [f32; 3], [f32; 3]); 6] = [
    ("Amber", [9.0, 4.2, 1.1], [1.0, 0.72, 0.3]),
    ("Rose", [9.0, 0.8, 2.8], [1.0, 0.3, 0.52]),
    ("Violet", [4.2, 1.1, 9.5], [0.62, 0.36, 1.0]),
    ("Azure", [0.5, 2.6, 9.5], [0.25, 0.6, 1.0]),
    ("Mint", [0.6, 7.0, 3.4], [0.28, 0.9, 0.66]),
    ("White", [6.0, 6.0, 6.0], [1.0, 1.0, 1.0]),
];

const LIGHT: usize = 0;
const WALL: usize = 1;

#[derive(PartialEq)]
pub struct LightTablePage;

impl Component for LightTablePage {
    fn render(&self) -> impl IntoElement {
        let scene = use_drawing(LightTableScene::new);
        let mut tool = use_state(|| LIGHT);
        let color = use_state(|| 3usize);
        // Diameter of the brush in points.
        let brush = use_state(|| 14.0f32);
        let mut cursor = use_state(|| None::<Point>);
        let mut can_undo = use_state(|| false);
        let size = use_hook(|| Rc::new(Cell::new((0.0f32, 0.0f32))));
        let last = use_hook(|| Rc::new(Cell::new(None::<Point>)));
        let focus = use_a11y();
        {
            let mut scene = scene.borrow_mut();
            scene.is_moving = !*use_reduced_motion().read();
            // By day some light comes in from outside, and walls darken the table next to them.
            scene.set_sky(match bk::theme::resolved().scheme.is_dark() {
                true => [0.004, 0.005, 0.009],
                false => [0.06, 0.075, 0.11],
            });
        }
        let middle = {
            let size = size.clone();
            move || Point::new(size.get().0 / 2.0, size.get().1 / 2.0)
        };
        use_side_effect({
            let middle = middle.clone();
            move || {
                if focus.is_focused() && cursor.peek().is_none() {
                    cursor.set(Some(middle()));
                }
            }
        });

        let begin = {
            let scene = scene.clone();
            move || {
                scene.borrow_mut().begin_stroke();
                let mut can_undo = can_undo;
                can_undo.set_if_modified(true);
            }
        };
        let paint = {
            let (scene, size) = (scene.clone(), size.clone());
            move |from: Point, to: Point| {
                let light = match *tool.peek() {
                    LIGHT => Some(LIGHTS[*color.peek()].1),
                    WALL => Some([0.0; 3]),
                    _ => None,
                };
                (scene.borrow_mut()).paint([from, to], size.get(), *brush.peek() / 2.0, light);
            }
        };
        let dab = {
            let (begin, paint, middle) = (begin.clone(), paint.clone(), middle.clone());
            move || {
                let mut cursor = cursor;
                let place = cursor.peek().unwrap_or_else(&middle);
                cursor.set(Some(place));
                begin();
                paint(place, place);
            }
        };
        let step = {
            let size = size.clone();
            move |x: f32, y: f32| {
                let mut cursor = cursor;
                let place = cursor.peek().unwrap_or_else(&middle) + Point::new(x, y);
                let (width, height) = size.get();
                cursor.set(Some(Point::new(
                    place.x.clamp(0.0, width),
                    place.y.clamp(0.0, height),
                )));
            }
        };

        let (lifted, dabbed) = (last.clone(), dab.clone());
        let stage = rect()
            .expanded()
            .a11y_id(focus)
            .gesture(
                DragGesture::new()
                    .minimum_distance(0.0)
                    .on_changed(move |drag: DragValue| {
                        let mut cursor = cursor;
                        let place = Point::from(drag.location);
                        let from = last.replace(Some(place));
                        if from.is_none() {
                            focus.request_focus();
                            begin();
                        }
                        cursor.set(Some(place));
                        paint(from.unwrap_or(place), place);
                    })
                    .on_ended(move |_: DragValue| lifted.set(None)),
            )
            .on_continuous_hover(move |phase| match phase {
                HoverPhase::Active(place) => cursor.set_if_modified(Some(place.into())),
                HoverPhase::Ended if !focus.is_focused() => cursor.set(None),
                HoverPhase::Ended => {}
            })
            .on_sized(move |event: Event<SizedEventData>| {
                size.set((event.area.width(), event.area.height()));
            })
            .a11y_focusable(true)
            .on_key_down(move |event: Event<KeyboardEventData>| {
                match &event.key {
                    Key::Named(NamedKey::ArrowLeft) => step(-12.0, 0.0),
                    Key::Named(NamedKey::ArrowRight) => step(12.0, 0.0),
                    Key::Named(NamedKey::ArrowUp) => step(0.0, -12.0),
                    Key::Named(NamedKey::ArrowDown) => step(0.0, 12.0),
                    Key::Character(key) if key == " " => dab(),
                    _ => return,
                }
                event.stop_propagation();
                event.prevent_default();
            })
            .a11y_role(AccessibilityRole::Image)
            .a11y_alt("Light table with lamps, walls and their shadows")
            // A screen reader's press paints at the brush.
            .a11y_builder(|node| {
                node.set_description("Arrow keys move the brush, Space paints");
                node.add_action(AccessibilityAction::Click);
            })
            .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                if event.action == AccessibilityAction::Click {
                    dabbed();
                }
            })
            .child(AnimatedCanvas::new(scene.clone()))
            .child(BrushRing { cursor, brush });

        let swatches = SwatchPicker::new("Light Color", color)
            // Choosing a colour means painting with it.
            .on_select(move |()| tool.set(LIGHT));
        let change = move |change: fn(&mut LightTableScene)| {
            let scene = scene.clone();
            move |()| {
                let mut scene = scene.borrow_mut();
                change(&mut scene);
                can_undo.set_if_modified(scene.can_undo());
            }
        };
        IdeaPage::new()
            .stage(stage)
            .control(ToolPicker(tool))
            .control(
                LIGHTS
                    .iter()
                    .fold(swatches, |swatches, &(name, _, [r, g, b])| {
                        swatches.swatch(name, bk::theme::color(Rgba { r, g, b, a: 1.0 }))
                    }),
            )
            .control(labeled(
                "Size",
                Slider::new("Brush Size", brush)
                    .range(6.0..=60.0)
                    .style(|style| SliderStyle {
                        width: 80.0,
                        ..style
                    }),
            ))
            .control(
                HStack::new()
                    .child(UndoButton {
                        is_enabled: can_undo,
                        undo: Callback::new(change(LightTableScene::undo)),
                    })
                    .child(Button::new("Clear").on_press(change(LightTableScene::clear)))
                    .child(Button::new("Start Over").on_press(change(LightTableScene::reset))),
            )
    }
}

/// The outline of the brush under the pointer.
#[derive(PartialEq)]
struct BrushRing {
    cursor: State<Option<Point>>,
    brush: State<f32>,
}

impl Component for BrushRing {
    fn render(&self) -> impl IntoElement {
        let brush = *self.brush.read();
        let ring = |width: f32, shade: Rgba| {
            Border::new()
                .width(width)
                .alignment(BorderAlignment::Inner)
                .fill(bk::theme::color(shade))
        };
        let circle = |place: Point| {
            rect()
                .position(
                    Position::new_absolute()
                        .left(place.x - brush / 2.0)
                        .top(place.y - brush / 2.0),
                )
                .interactive(false)
                .width(Size::px(brush))
                .height(Size::px(brush))
                .corner_radius(brush / 2.0)
        };
        rect()
            .position(Position::new_absolute().left(0.0).top(0.0))
            .interactive(false)
            .maybe_child((*self.cursor.read()).map(|place| {
                circle(place)
                    .border(ring(2.0, Rgba::rgba8(0, 0, 0, 0.4)))
                    .into_element()
            }))
            .maybe_child((*self.cursor.read()).map(|place| {
                circle(place)
                    .border(ring(1.0, Rgba::rgba8(255, 255, 255, 0.8)))
                    .into_element()
            }))
    }
}

/// The kit's segments hold only its own symbols, so these are drawn over segments without ink.
#[derive(PartialEq)]
struct ToolPicker(State<usize>);

const TOOL_WIDTH: f32 = 26.0;

impl Component for ToolPicker {
    fn render(&self) -> impl IntoElement {
        let chosen = *self.0.read();
        let palette = Palette::current();
        let symbols = ["lightbulb", "square.fill", "eraser"];
        let control = ["Light", "Wall", "Eraser"]
            .into_iter()
            .fold(SegmentedControl::new("Tool", self.0), |control, name| {
                control.segment_image(Symbol::Circle, name)
            })
            .style(|style| SegmentedControlStyle {
                label: StateValue::new(ShapeStyle::Clear),
                selected_label: StateValue::new(ShapeStyle::Clear),
                ..style
            })
            .width(Size::px(3.0 * TOOL_WIDTH));
        rect().child(control).child(
            rect()
                .position(Position::new_absolute().left(0.0).top(0.0))
                .interactive(false)
                .direction(Direction::Horizontal)
                .children(symbols.into_iter().enumerate().map(|(index, symbol)| {
                    let ink = if index == chosen {
                        palette.on_accent
                    } else {
                        palette.label
                    };
                    rect()
                        .width(Size::px(TOOL_WIDTH))
                        .height(Size::px(24.0))
                        .center()
                        .child(Image::system(Symbol::Named(symbol)).color(ink))
                        .into_element()
                })),
        )
    }
}

#[derive(PartialEq)]
struct UndoButton {
    is_enabled: State<bool>,
    undo: Callback<(), ()>,
}

impl Component for UndoButton {
    fn render(&self) -> impl IntoElement {
        let is_enabled = *self.is_enabled.read();
        let palette = Palette::current();
        let ink = if is_enabled {
            palette.label
        } else {
            palette.tertiary_label
        };
        Button::new("Undo")
            .label(move || Image::system(Symbol::Named("arrow.uturn.backward")).color(ink))
            // SwiftUI's button is as tall as its symbol asks for.
            .style(|style| ButtonStyle {
                height: 22.0,
                ..style
            })
            .on_press(self.undo.clone())
            .disabled(!is_enabled)
            .help("Undo")
    }
}

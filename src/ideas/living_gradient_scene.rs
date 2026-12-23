use bk::canvas::{CanvasContext, Drawing};
use bk::prelude::{GradientStop, LinearGradient, Rgba};
use bk::shader::{ShaderFunction, sampler};
use skia_safe::vertices::{VertexMode, Vertices};
use skia_safe::{
    AlphaType, BlendMode, Color4f, ColorType, Data, FilterMode, Image, ImageInfo, Matrix, Paint,
    Path, PathBuilder, Point, Rect, Shader, TileMode, images,
};

use super::picture::{Design, Line, circle, line, opacity, rgb, solid};

const COLUMNS: usize = 5;
const ROWS: usize = 4;
const POINTS: usize = COLUMNS * ROWS;
/// A patch between four points is drawn as this many squares a side.
const STEPS: usize = 16;

type Pair = (f32, f32);

#[derive(Clone, Copy, PartialEq)]
pub enum Lean {
    Away,
    Towards,
}

/// The points of the gradient, each on its own spring, and their colours.
pub struct LivingMesh {
    pub lean: Lean,
    pub drifts: bool,
    /// A part of the stage, from (0, 0) to (1, 1).
    pub pointer: Option<Pair>,
    positions: [Pair; POINTS],
    velocities: [Pair; POINTS],
    time: f32,
    /// 0 to 1: how much the pointer counts. It eases, so that leaving the window lets go softly.
    pull: f32,
    place: Pair,
    from: [OklabColor; POINTS],
    target: [OklabColor; POINTS],
    delays: [f32; POINTS],
    fade_time: f32,
}

impl LivingMesh {
    fn new() -> Self {
        let colors = PALETTES[0].grid();
        let mut mesh = Self {
            lean: Lean::Away,
            drifts: true,
            pointer: None,
            positions: [(0.0, 0.0); POINTS],
            velocities: [(0.0, 0.0); POINTS],
            time: 40.0, // Not zero: there every wave starts at the same place.
            pull: 0.0,
            place: (0.5, 0.5),
            from: colors,
            target: colors,
            delays: [0.0; POINTS],
            fade_time: 100.0,
        };
        mesh.positions = std::array::from_fn(|index| mesh.goal(index));
        mesh
    }

    fn home(index: usize) -> Pair {
        (
            (index % COLUMNS) as f32 / (COLUMNS - 1) as f32,
            (index / COLUMNS) as f32 / (ROWS - 1) as f32,
        )
    }

    fn advance(&mut self, delta: f32) {
        self.fade_time += delta;
        let mut rest = delta;
        // Short fixed steps keep the springs the same at any frame rate.
        while rest > 0.0 {
            let step = rest.min(1.0 / 120.0);
            rest -= step;
            if self.drifts {
                self.time += step;
            }
            if let Some(next) = self.pointer {
                let part = if self.pull < 0.02 {
                    1.0
                } else {
                    1.0 - (-14.0 * step).exp()
                };
                self.place.0 += (next.0 - self.place.0) * part;
                self.place.1 += (next.1 - self.place.1) * part;
            }
            let wish = if self.pointer.is_some() { 1.0 } else { 0.0 };
            self.pull += (wish - self.pull) * (1.0 - (-4.0 * step).exp());
            for index in 0..POINTS {
                let frequency = 6.5 + 2.5 * (index * 7 % 5) as f32 / 4.0;
                let goal = self.goal(index);
                let (position, velocity) =
                    (&mut self.positions[index], &mut self.velocities[index]);
                for (at, speed, goal) in [
                    (&mut position.0, &mut velocity.0, goal.0),
                    (&mut position.1, &mut velocity.1, goal.1),
                ] {
                    let force = (goal - *at) * frequency * frequency;
                    *speed += (force - *speed * 2.0 * 0.7 * frequency) * step;
                    *at += *speed * step;
                }
            }
        }
    }

    /// Where a point should be now: home, plus its drift, plus the lean.
    fn goal(&self, index: usize) -> Pair {
        let home = Self::home(index);
        let phase = index as f32;
        let wave = |base: f32, step: f32, count: usize, shift: f32| {
            (self.time * (base + step * (index % count) as f32) + phase * shift).sin()
        };
        let mut goal = (
            home.0 + 0.055 * wave(0.41, 0.05, 3, 2.4),
            home.1 + 0.075 * wave(0.33, 0.04, 4, 1.7),
        );
        let offset = (goal.0 - self.place.0, goal.1 - self.place.1);
        // x + k x exp(-x²) rises everywhere for -1 < k < 2.2: points never pass each other.
        let strength = if self.lean == Lean::Away { 0.8 } else { -0.6 };
        let far = (offset.0 * offset.0 + offset.1 * offset.1) / (0.3 * 0.3);
        let push = strength * self.pull * (-far).exp();
        goal = (goal.0 + offset.0 * push, goal.1 + offset.1 * push);
        // The rim stays on the rim, or the background would show.
        if home.0 == 0.0 || home.0 == 1.0 {
            goal.0 = home.0;
        }
        if home.1 == 0.0 || home.1 == 1.0 {
            goal.1 = home.1;
        }
        goal
    }

    /// The points with handles that continue the line through their neighbours (Catmull-Rom).
    fn handles(&self, width: f32, height: f32) -> [Handled; POINTS] {
        let at = |index: usize| {
            let (x, y) = self.positions[index];
            Point::new(x * width, y * height)
        };
        std::array::from_fn(|index| {
            let point = at(index);
            let column = index % COLUMNS;
            let slope = |before: Option<usize>, after: Option<usize>| {
                let part = if before.is_none() || after.is_none() {
                    3.0
                } else {
                    6.0
                };
                (after.map_or(point, at) - before.map_or(point, at)) * (1.0 / part)
            };
            Handled {
                point,
                across: slope(
                    (column > 0).then(|| index - 1),
                    (column < COLUMNS - 1).then_some(index + 1),
                ),
                down: slope(
                    index.checked_sub(COLUMNS),
                    (index + COLUMNS < POINTS).then_some(index + COLUMNS),
                ),
            }
        })
    }

    pub fn fade(&mut self, palette: usize) {
        let origin = self.pointer.unwrap_or((0.5, 0.5));
        self.from = self.colors();
        self.target = PALETTES[palette].grid();
        self.delays = self
            .positions
            .map(|(x, y)| 0.8 * (x - origin.0).hypot(y - origin.1));
        self.fade_time = 0.0;
    }

    fn colors(&self) -> [OklabColor; POINTS] {
        std::array::from_fn(|index| {
            let part = ((self.fade_time - self.delays[index]) / 1.1).clamp(0.0, 1.0);
            self.from[index].mixed(self.target[index], part * part * (3.0 - 2.0 * part))
        })
    }
}

/// A point of the mesh and the way to its handles on the right and below. Those on the other sides mirror them.
#[derive(Clone, Copy)]
struct Handled {
    point: Point,
    across: Point,
    down: Point,
}

fn bezier(a: Point, b: Point, c: Point, d: Point, t: f32) -> Point {
    let s = 1.0 - t;
    a * (s * s * s) + b * (3.0 * s * s * t) + c * (3.0 * s * t * t) + d * (t * t * t)
}

/// A colour by lightness, chroma and hue in Oklab.
#[derive(Clone, Copy)]
struct OklabColor {
    lightness: f32,
    chroma: f32,
    /// Degrees.
    hue: f32,
}

const fn oklab(lightness: f32, chroma: f32, hue: f32) -> OklabColor {
    OklabColor {
        lightness,
        chroma,
        hue,
    }
}

impl OklabColor {
    /// Mixes around the hue circle, the short way. A straight line would cross the grey centre.
    fn mixed(self, other: Self, part: f32) -> Self {
        let turn = other.hue - self.hue;
        let turn = turn - 360.0 * (turn / 360.0).round();
        oklab(
            self.lightness + (other.lightness - self.lightness) * part,
            self.chroma + (other.chroma - self.chroma) * part,
            self.hue + turn * part,
        )
    }

    /// The answer of the eye's three cones. SwiftUI mixes these: colours blend as in Oklab, but where a slope is held
    /// back the hue bends less.
    fn cones(self) -> [f32; 3] {
        let (sine, cosine) = self.hue.to_radians().sin_cos();
        let (a, b) = (self.chroma * cosine, self.chroma * sine);
        [
            self.lightness + 0.396_337_78 * a + 0.215_803_76 * b,
            self.lightness - 0.105_561_346 * a - 0.063_854_17 * b,
            self.lightness - 0.089_484_18 * a - 1.291_485_5 * b,
        ]
    }

    /// Ottosson's matrices, then the curve of sRGB. Colours of wider displays are cut off.
    fn srgb(self) -> Color4f {
        let light = self.cones().map(|cone| cone * cone * cone);
        let channel = |weights: [f32; 3]| {
            let linear: f32 = light
                .iter()
                .zip(weights)
                .map(|(part, weight)| part * weight)
                .sum();
            let linear = linear.clamp(0.0, 1.0);
            if linear < 0.003_130_8 {
                linear * 12.92
            } else {
                1.055 * linear.powf(1.0 / 2.4) - 0.055
            }
        };
        rgb(
            channel([4.076_741_7, -3.307_711_6, 0.230_969_94]),
            channel([-1.268_438, 2.609_757_4, -0.341_319_4]),
            channel([-0.004_196_086_3, -0.703_418_6, 1.707_614_7]),
        )
    }
}

/// Six colours from dark to bright and their places on the grid. Neighbours are close in hue or one of them is nearly
/// white, so that no patch turns grey.
pub struct MeshPalette {
    pub name: &'static str,
    colors: [OklabColor; 6],
    layout: [usize; POINTS],
}

impl MeshPalette {
    /// All colours but the darkest, for a swatch.
    pub fn swatch(&self) -> LinearGradient {
        let step = 100.0 / (self.colors.len() - 2) as f32;
        let stops = self.colors[1..].iter().enumerate().map(|(index, color)| {
            let Color4f { r, g, b, a } = color.srgb();
            GradientStop::new(bk::theme::color(Rgba { r, g, b, a }), index as f32 * step)
        });
        LinearGradient::new().angle(-45.0).stops(stops)
    }

    fn grid(&self) -> [OklabColor; POINTS] {
        self.layout.map(|index| self.colors[index])
    }
}

/// Mixes the colours of the grid at a place counted in points of the mesh. Under the 4 rows of colours lie their slopes
/// along the rows, then those along the columns.
const PATCHES: &str = r#"
uniform shader grid;

// The weights of two colours and of the slopes there on a cubic curve.
float4 weights(float t) {
    float s = 1.0 - t;
    return float4(s * s * (1.0 + 2.0 * t), t * t * (3.0 - 2.0 * t), s * s * t, -t * t * s);
}

half4 main(float2 p) {
    float2 cell = clamp(floor(p), float2(0), float2(3, 2));
    float2 part = saturate(p - cell), at = cell + 0.5;
    float2 right = float2(1, 0), below = float2(0, 1), rows = float2(0, 4), columns = float2(0, 8);
    float4 u = weights(part.x), v = weights(part.y);
    float3 top = u.x * grid.eval(at).rgb + u.y * grid.eval(at + right).rgb
        + u.z * grid.eval(at + rows).rgb + u.w * grid.eval(at + rows + right).rgb;
    float3 bottom = u.x * grid.eval(at + below).rgb + u.y * grid.eval(at + below + right).rgb
        + u.z * grid.eval(at + below + rows).rgb + u.w * grid.eval(at + below + rows + right).rgb;
    float3 leaving = u.x * grid.eval(at + columns).rgb + u.y * grid.eval(at + columns + right).rgb;
    float3 arriving = u.x * grid.eval(at + columns + below).rgb + u.y * grid.eval(at + columns + below + right).rgb;
    float3 cones = v.x * top + v.y * bottom + v.z * leaving + v.w * arriving;
    float3 light = cones * cones * cones;
    float3 linear = saturate(float3(dot(light, float3(4.0767416621, -3.3077115913, 0.2309699292)),
                                    dot(light, float3(-1.2684380046, 2.6097574011, -0.3413193965)),
                                    dot(light, float3(-0.0041960863, -0.7034186147, 1.7076147010))));
    float3 color = mix(1.055 * pow(linear, float3(1.0 / 2.4)) - 0.055, linear * 12.92, step(linear, float3(0.0031308)));
    return half4(half3(color), 1);
}
"#;

/// The slope of a smooth curve at `at`, between two neighbours: their mean, but never so steep that the curve passes a
/// colour it should reach. At an end and at a peak it is flat.
fn slope(before: Option<f32>, at: f32, after: Option<f32>) -> f32 {
    let (Some(before), Some(after)) = (before, after) else {
        return 0.0;
    };
    let (rise, next) = (at - before, after - at);
    if rise * next <= 0.0 {
        return 0.0;
    }
    let steepest = 3.0 * rise.abs().min(next.abs());
    ((rise + next) / 2.0).clamp(-steepest, steepest)
}

/// The colours and their slopes along the rows and the columns, as the shader reads them.
fn color_grid(colors: &[OklabColor; POINTS]) -> Vec<[f32; 4]> {
    let parts = colors.map(OklabColor::cones);
    let slopes = |step: usize, has_before: fn(usize) -> bool, has_after: fn(usize) -> bool| {
        (0..POINTS).map(move |index| {
            let [long, medium, short] = std::array::from_fn(|part| {
                let before = has_before(index).then(|| parts[index - step][part]);
                let after = has_after(index).then(|| parts[index + step][part]);
                slope(before, parts[index][part], after)
            });
            [long, medium, short, 1.0]
        })
    };
    let rows = slopes(
        1,
        |index| index % COLUMNS > 0,
        |index| (index + 1) % COLUMNS > 0,
    );
    let columns = slopes(
        COLUMNS,
        |index| index >= COLUMNS,
        |index| index + COLUMNS < POINTS,
    );
    let values = parts
        .iter()
        .map(|&[long, medium, short]| [long, medium, short, 1.0]);
    values.chain(rows).chain(columns).collect()
}

pub struct LivingGradientScene {
    pub mesh: LivingMesh,
    pub grain: f32,
    pub shows_mesh: bool,
    /// Whether the pointer that shows was moved with the keys.
    pub marks_pointer: bool,
    pub palette: usize,
    old_palette: usize,
    title_time: f32,
    clock: f32,
    size: Pair,
    program: Option<ShaderFunction>,
    film: Option<Image>,
}

impl LivingGradientScene {
    pub fn new() -> Self {
        let program = ShaderFunction::new(PATCHES)
            .inspect_err(|error| eprintln!("the gradient does not compile: {error}"))
            .ok();
        Self {
            mesh: LivingMesh::new(),
            grain: 0.35,
            shows_mesh: false,
            marks_pointer: false,
            palette: 0,
            old_palette: 0,
            title_time: 10.0,
            clock: 0.0,
            size: (1.0, 1.0),
            program,
            film: film(),
        }
    }

    pub fn show(&mut self, palette: usize) {
        if palette != self.palette {
            self.old_palette = std::mem::replace(&mut self.palette, palette);
            self.title_time = 0.0;
            self.mesh.fade(palette);
        }
    }

    /// The pointer is at `place`, in points, or has left.
    pub fn point_at(&mut self, place: Option<bk::gesture::Point>) {
        let part = |at: f32, size: f32| at / size.max(1.0);
        self.mesh.pointer = place.map(|(x, y)| (part(x, self.size.0), part(y, self.size.1)));
    }

    /// Moves the point that the pointer moves otherwise, for the arrow keys.
    pub fn nudge(&mut self, right: f64, down: f64) {
        let (x, y) = self.mesh.pointer.unwrap_or((0.5, 0.5));
        self.mesh.pointer = Some((
            (x + right as f32 * 0.05).clamp(0.0, 1.0),
            (y + down as f32 * 0.05).clamp(0.0, 1.0),
        ));
    }

    fn draw_patches(
        &self,
        canvas: &skia_safe::Canvas,
        points: &[Handled; POINTS],
        colors: &[OklabColor; POINTS],
    ) {
        let Some(shader) = self.patches(colors) else {
            return;
        };
        let (mut places, mut grid) = (Vec::new(), Vec::new());
        let mut indices: Vec<u16> = Vec::new();
        for cell in 0..(ROWS - 1) * (COLUMNS - 1) {
            let (row, column) = (cell / (COLUMNS - 1), cell % (COLUMNS - 1));
            let index = row * COLUMNS + column;
            let (a, b) = (points[index], points[index + 1]);
            let (c, d) = (points[index + COLUMNS], points[index + COLUMNS + 1]);
            let across = |from: Handled, to: Handled, t: f32| {
                bezier(
                    from.point,
                    from.point + from.across,
                    to.point - to.across,
                    to.point,
                    t,
                )
            };
            let down = |from: Handled, to: Handled, t: f32| {
                bezier(
                    from.point,
                    from.point + from.down,
                    to.point - to.down,
                    to.point,
                    t,
                )
            };
            let first = places.len() as u16;
            for step in 0..(STEPS + 1) * (STEPS + 1) {
                let part = |step: usize| step as f32 / STEPS as f32;
                let (u, v) = (part(step % (STEPS + 1)), part(step / (STEPS + 1)));
                // A Coons patch: both pairs of opposite edges, less what they have in common.
                let edges = across(a, b, u) * (1.0 - v)
                    + across(c, d, u) * v
                    + down(a, c, v) * (1.0 - u)
                    + down(b, d, v) * u;
                let common = (a.point * (1.0 - u) + b.point * u) * (1.0 - v)
                    + (c.point * (1.0 - u) + d.point * u) * v;
                places.push(edges - common);
                grid.push(Point::new(column as f32 + u, row as f32 + v));
            }
            let line = STEPS as u16 + 1;
            for step in 0..(STEPS * STEPS) as u16 {
                let corner = first + step / STEPS as u16 * line + step % STEPS as u16;
                indices.extend([
                    corner,
                    corner + 1,
                    corner + line,
                    corner + 1,
                    corner + line + 1,
                    corner + line,
                ]);
            }
        }
        let mut paint = Paint::default();
        paint.set_shader(shader);
        let clear = vec![skia_safe::Color::WHITE; places.len()];
        let mesh = Vertices::new_copy(
            VertexMode::Triangles,
            &places,
            &grid,
            &clear,
            Some(&indices),
        );
        canvas.draw_vertices(&mesh, BlendMode::Src, &paint);
    }

    fn patches(&self, colors: &[OklabColor; POINTS]) -> Option<Shader> {
        let grid = color_grid(colors);
        let bytes: Vec<u8> = grid
            .iter()
            .flatten()
            .flat_map(|part| part.to_ne_bytes())
            .collect();
        let size = (COLUMNS as i32, ROWS as i32 * 3);
        let info = ImageInfo::new(size, ColorType::RGBAF32, AlphaType::Unpremul, None);
        let image = images::raster_from_data(&info, Data::new_copy(&bytes), COLUMNS * 16)?;
        let grid = sampler(&image, FilterMode::Nearest, TileMode::Clamp, None)?;
        self.program.as_ref()?.shader(&[], &[grid])
    }

    /// One tile of noise, moved to a new place 12 times a second like the frames of a film.
    fn draw_grain(&self, canvas: &skia_safe::Canvas) {
        let frame = (self.clock * 12.0) as i32;
        let (x, y) = (frame.wrapping_mul(53) % 128, frame.wrapping_mul(97) % 128);
        let mut place = Matrix::translate((x as f32, y as f32));
        place.pre_scale((0.5, 0.5), None);
        let film = self
            .film
            .as_ref()
            .and_then(|film| sampler(film, FilterMode::Nearest, TileMode::Repeat, Some(&place)));
        let mut paint = Paint::default();
        paint
            .set_shader(film)
            .set_alpha_f(self.grain * 0.7)
            .set_blend_mode(BlendMode::Overlay);
        if paint.shader().is_some() {
            canvas.draw_paint(&paint);
        }
    }

    fn draw_title(&self, canvas: &skia_safe::Canvas) {
        let title = |palette: usize, alpha: f32| {
            let name = PALETTES[palette].name;
            let line = |size: f32| Line {
                design: Design::Serif,
                size,
                weight: 400,
                is_italic: false,
                tracking: size * -0.0205,
            };
            let room = (self.size.0 - 60.0).max(1.0);
            let size = 60.0 * (room / line(60.0).width(name)).clamp(0.5, 1.0);
            line(size).draw(
                canvas,
                name,
                30.0,
                22.0 + size * 0.95,
                &solid(opacity(rgb(1.0, 1.0, 1.0), alpha)),
            );
        };
        let part = ease_in_out(self.title_time / 0.9);
        if part < 1.0 {
            title(self.old_palette, 1.0 - part);
        }
        title(self.palette, part);
    }
}

/// SwiftUI's `easeInOut`: a cubic curve with its handles at 0.42 and 0.58.
fn ease_in_out(time: f32) -> f32 {
    let time = time.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..20 {
        let middle: f32 = (low + high) / 2.0;
        let rest = 1.0 - middle;
        let at = 3.0 * rest * rest * middle * 0.42
            + 3.0 * rest * middle * middle * 0.58
            + middle.powi(3);
        if at < time {
            low = middle
        } else {
            high = middle
        }
    }
    low * low * (3.0 - 2.0 * low)
}

fn film() -> Option<Image> {
    const SIDE: usize = 256;
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut die = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 32) & 255
    };
    // The sum of two dice is closer to film than flat noise.
    let bytes: Vec<u8> = (0..SIDE * SIDE)
        .map(|_| ((die() + die()) / 2) as u8)
        .collect();
    let info = ImageInfo::new(
        (SIDE as i32, SIDE as i32),
        ColorType::Gray8,
        AlphaType::Opaque,
        None,
    );
    images::raster_from_data(&info, Data::new_copy(&bytes), SIDE)
}

/// The points and the curves between them, exactly those that the patches are made of.
fn draw_lines(
    canvas: &skia_safe::Canvas,
    points: &[Handled; POINTS],
    colors: &[OklabColor; POINTS],
) {
    let mut path = PathBuilder::new();
    for (index, from) in points.iter().enumerate() {
        if (index + 1) % COLUMNS != 0 {
            let to = points[index + 1];
            path.move_to(from.point).cubic_to(
                from.point + from.across,
                to.point - to.across,
                to.point,
            );
        }
        if let Some(to) = points.get(index + COLUMNS) {
            path.move_to(from.point)
                .cubic_to(from.point + from.down, to.point - to.down, to.point);
        }
    }
    let path: Path = path.detach();
    canvas.draw_path(&path, &line(solid(opacity(rgb(0.0, 0.0, 0.0), 0.25)), 3.0));
    canvas.draw_path(&path, &line(solid(opacity(rgb(1.0, 1.0, 1.0), 0.85)), 1.0));
    for (handled, color) in points.iter().zip(colors) {
        circle(
            canvas,
            handled.point.x,
            handled.point.y,
            8.0,
            &solid(color.srgb()),
        );
        circle(
            canvas,
            handled.point.x,
            handled.point.y,
            8.0,
            &line(solid(rgb(1.0, 1.0, 1.0)), 2.0),
        );
    }
}

impl Drawing for LivingGradientScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        self.size = (context.width, context.height);
        self.mesh.advance(delta);
        self.title_time += delta;
        if self.mesh.drifts {
            self.clock += delta;
        }
        let canvas = context.canvas;
        let points = self.mesh.handles(context.width, context.height);
        let colors = self.mesh.colors();
        canvas.draw_rect(
            Rect::from_wh(context.width, context.height),
            &solid(rgb(0.0, 0.0, 0.0)),
        );
        self.draw_patches(canvas, &points, &colors);
        if self.grain > 0.0 {
            self.draw_grain(canvas);
        }
        if self.shows_mesh {
            draw_lines(canvas, &points, &colors);
        }
        self.draw_title(canvas);
        if let Some((x, y)) = self.mesh.pointer.filter(|_| self.marks_pointer) {
            let mut ring = line(solid(rgb(1.0, 1.0, 1.0)), 2.0);
            let shade = opacity(rgb(0.0, 0.0, 0.0), 0.33);
            ring.set_image_filter(skia_safe::image_filters::drop_shadow(
                (0.0, 0.0),
                (2.0, 2.0),
                shade,
                None,
                None,
                None,
            ));
            circle(canvas, x * context.width, y * context.height, 10.0, &ring);
        }
    }
}

pub static PALETTES: [MeshPalette; 5] = [
    MeshPalette {
        name: "Last Light",
        colors: [
            oklab(0.27, 0.13, 282.0),
            oklab(0.45, 0.22, 300.0),
            oklab(0.61, 0.25, 350.0),
            oklab(0.71, 0.19, 32.0),
            oklab(0.84, 0.14, 70.0),
            oklab(0.94, 0.07, 92.0),
        ],
        layout: [0, 0, 1, 0, 0, 0, 1, 2, 3, 1, 1, 2, 4, 5, 3, 2, 3, 3, 4, 2],
    },
    MeshPalette {
        name: "Reef",
        colors: [
            oklab(0.27, 0.09, 250.0),
            oklab(0.47, 0.18, 258.0),
            oklab(0.72, 0.14, 218.0),
            oklab(0.88, 0.13, 172.0),
            oklab(0.96, 0.07, 110.0),
            oklab(0.80, 0.14, 48.0),
        ],
        layout: [0, 0, 0, 1, 1, 0, 1, 2, 3, 2, 1, 2, 4, 4, 3, 2, 3, 4, 5, 4],
    },
    MeshPalette {
        name: "Orchid House",
        colors: [
            oklab(0.29, 0.13, 345.0),
            oklab(0.55, 0.24, 356.0),
            oklab(0.74, 0.18, 350.0),
            oklab(0.95, 0.04, 40.0),
            oklab(0.90, 0.18, 118.0),
            oklab(0.70, 0.19, 142.0),
        ],
        layout: [0, 0, 1, 1, 0, 0, 1, 2, 3, 2, 1, 2, 3, 4, 3, 1, 2, 3, 5, 4],
    },
    MeshPalette {
        name: "Furnace",
        colors: [
            oklab(0.18, 0.05, 20.0),
            oklab(0.36, 0.15, 26.0),
            oklab(0.62, 0.24, 32.0),
            oklab(0.75, 0.18, 56.0),
            oklab(0.90, 0.17, 94.0),
            oklab(0.98, 0.05, 100.0),
        ],
        layout: [0, 0, 0, 1, 0, 0, 1, 2, 1, 0, 1, 3, 5, 3, 1, 2, 4, 3, 2, 1],
    },
    MeshPalette {
        name: "Polar Night",
        colors: [
            oklab(0.19, 0.07, 275.0),
            oklab(0.40, 0.20, 272.0),
            oklab(0.61, 0.21, 290.0),
            oklab(0.74, 0.14, 205.0),
            oklab(0.88, 0.19, 158.0),
            oklab(0.95, 0.10, 135.0),
        ],
        layout: [0, 0, 0, 0, 1, 0, 0, 3, 4, 3, 1, 3, 4, 5, 3, 2, 1, 2, 1, 0],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(scene: &mut LivingGradientScene, name: &str) {
        let mut stage = skia_safe::surfaces::raster_n32_premul((770, 668)).unwrap();
        scene.draw(
            &mut CanvasContext {
                canvas: stage.canvas(),
                width: 770.0,
                height: 668.0,
                scale: 1.0,
                fonts: &mut skia_safe::textlayout::FontCollection::new(),
            },
            0.0,
        );
        std::fs::create_dir_all("build/art/bk").unwrap();
        super::super::picture::write_png(
            &stage.image_snapshot(),
            &format!("build/art/bk/{name}.png"),
        );
    }

    #[test]
    fn the_mesh_never_folds() {
        let mut mesh = LivingMesh::new();
        for step in 0..1200 {
            mesh.lean = if step < 600 {
                Lean::Away
            } else {
                Lean::Towards
            };
            mesh.pointer = Some(((step % 90) as f32 / 90.0, (step % 130) as f32 / 130.0));
            mesh.advance(1.0 / 60.0);
            for index in 0..POINTS {
                if (index + 1) % COLUMNS != 0 {
                    assert!(mesh.positions[index].0 < mesh.positions[index + 1].0);
                }
            }
        }
    }

    #[test]
    fn a_palette_goes_around_the_hue_circle() {
        let middle = oklab(0.5, 0.2, 350.0).mixed(oklab(0.5, 0.2, 20.0), 0.5);
        assert!((middle.hue - 365.0).abs() < 1e-3 && middle.chroma == 0.2);
        let white = oklab(1.0, 0.0, 0.0).srgb();
        assert!((white.r - 1.0).abs() < 1e-3 && (white.b - 1.0).abs() < 1e-3);
        assert_eq!(slope(Some(0.2), 0.22, Some(0.6)), 3.0 * (0.22 - 0.2));
        assert_eq!(slope(Some(0.2), 0.8, Some(0.3)), 0.0);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn the_shader_compiles() {
        ShaderFunction::new(PATCHES).unwrap();
    }

    /// Writes some moments to `build/art/bk`, to look at.
    #[test]
    #[ignore]
    fn write_the_moments() {
        let mut scene = LivingGradientScene::new();
        for _ in 0..210 {
            scene.mesh.advance(1.0 / 60.0);
        }
        shot(&mut scene, "gradient");
        scene.grain = 0.0;
        shot(&mut scene, "gradient-smooth");
        scene.grain = 0.35;
        scene.shows_mesh = true;
        scene.marks_pointer = true;
        scene.mesh.pointer = Some((0.6, 0.4));
        scene.show(4);
        for _ in 0..40 {
            scene.mesh.advance(1.0 / 60.0);
            scene.title_time += 1.0 / 60.0;
        }
        shot(&mut scene, "gradient-mesh");
    }
}

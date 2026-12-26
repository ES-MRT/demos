//! 2D global illumination with radiance cascades, after Alexander Sannikov.
//! Coordinates of the drawing: (0, 0) is the middle, and a box of 1.6 by 1 always fits the view.

use std::f32::consts::TAU;
use std::ops::RangeInclusive;

use bk::canvas::{CanvasContext, Drawing};
use bk::shader::{ShaderFunction, Texture};
use skia_safe::{BlendMode, Canvas as SkCanvas, Color, ColorType, FilterMode, Paint, Point, Rect};

/// A thick line with round ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Stamp {
    pub from: Point,
    pub to: Point,
    pub radius: f32,
    /// Emitted light. A wall emits nothing.
    pub light: [f32; 3],
    pub erases: bool,
}

const WALL: [f32; 3] = [0.0; 3];

impl Stamp {
    fn line(from: (f32, f32), to: (f32, f32), radius: f32, light: [f32; 3]) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            radius,
            light,
            erases: false,
        }
    }

    fn dot(at: (f32, f32), radius: f32, light: [f32; 3]) -> Self {
        Self::line(at, at, radius, light)
    }
}

fn arc(
    center: (f32, f32),
    radius: f32,
    degrees: RangeInclusive<f32>,
    width: f32,
    light: [f32; 3],
) -> impl Iterator<Item = Stamp> {
    const COUNT: usize = 18;
    let point = move |index: usize| {
        let share = index as f32 / COUNT as f32;
        let angle = (degrees.start() + (degrees.end() - degrees.start()) * share).to_radians();
        (
            center.0 + radius * angle.cos(),
            center.1 + radius * angle.sin(),
        )
    };
    (0..COUNT).map(move |index| Stamp::line(point(index), point(index + 1), width, light))
}

fn preset() -> Vec<Stamp> {
    // A lantern: slats around a lamp, turned a little like the blades of a shutter.
    let mut stamps: Vec<Stamp> = (0..16)
        .map(|index| {
            let angle = index as f32 / 16.0 * TAU;
            let end = angle + 0.16;
            Stamp::line(
                (0.185 * angle.cos(), 0.185 * angle.sin()),
                (0.265 * end.cos(), 0.265 * end.sin()),
                0.0075,
                WALL,
            )
        })
        .collect();
    // A blue neon crescent behind columns.
    stamps.extend(arc(
        (-0.60, -0.10),
        0.13,
        100.0..=290.0,
        0.008,
        [0.05, 0.45, 2.6],
    ));
    for place in [
        (-0.44, -0.24),
        (-0.40, -0.15),
        (-0.39, -0.05),
        (-0.41, 0.05),
    ] {
        stamps.push(Stamp::dot(place, 0.015, WALL));
    }
    // A colonnade that a red lamp walks behind.
    for index in 0..7 {
        let y = -0.33 + 0.11 * index as f32;
        stamps.push(Stamp::line((0.50, y), (0.50, y + 0.035), 0.011, WALL));
    }
    // Two shelters, and a green lamp under one of them.
    stamps.extend(arc((-0.34, 0.36), 0.13, 195.0..=345.0, 0.009, WALL));
    stamps.push(Stamp::line(
        (-0.36, 0.34),
        (-0.32, 0.34),
        0.010,
        [0.1, 3.6, 1.5],
    ));
    stamps.extend(arc((0.22, -0.52), 0.16, 35.0..=145.0, 0.009, WALL));
    stamps
}

/// The two lights that wander through the preset.
fn wanderers(time: f32) -> [Stamp; 2] {
    let lamp = (0.075 * (time * 0.37).cos(), 0.075 * (time * 0.53).sin());
    let walker = (
        0.66 + 0.03 * (time * 0.31).sin(),
        0.02 + 0.27 * (time * 0.23).sin(),
    );
    [
        Stamp::dot(lamp, 0.026, [9.0, 3.6, 0.8]),
        Stamp::dot(walker, 0.021, [8.0, 0.35, 1.7]),
    ]
}

/// 4^6 / 3 = 1365 probes: longer than any diagonal below.
const CASCADES: i32 = 6;
const MOST_PROBES: f32 = 260_000.0;
const FRAMES_TO_SETTLE: u32 = 24;

/// The probe grid and its probes for one pixel: a whole number of the widest probes, with a cap that keeps the cost even.
fn probes(width: f32, height: f32, backing: f32) -> ([f32; 2], f32) {
    let density = (MOST_PROBES / (width * height)).sqrt().min(1.0 / backing);
    let block = (1 << (CASCADES - 1)) as f32;
    (
        [width, height].map(|side| (side * density / block).ceil() * block),
        density,
    )
}

/// Points of the view, or pixels, for one unit of the drawing.
fn scale(width: f32, height: f32) -> f32 {
    (width / 1.6).min(height).max(1.0)
}

struct Snapshot {
    stamps: Vec<Stamp>,
    has_wanderers: bool,
}

pub struct LightTableScene {
    pub is_moving: bool,
    stamps: Vec<Stamp>,
    has_wanderers: bool,
    history: Vec<Snapshot>,
    /// Light from outside the picture.
    sky: [f32; 3],
    programs: Option<Programs>,
    textures: Option<Textures>,
    /// How many stamps the canvas holds; `None` if it has to be drawn anew.
    drawn_stamps: Option<usize>,
    frames_to_settle: u32,
    is_odd_frame: bool,
    time: f32,
}

struct Programs {
    stamp: ShaderFunction,
    seed: ShaderFunction,
    flood: ShaderFunction,
    distance: ShaderFunction,
    gather: ShaderFunction,
    composite: ShaderFunction,
}

struct Textures {
    /// What is painted, and the same with the wanderers.
    canvas: Texture,
    scene: Texture,
    seeds: Texture,
    distance: Texture,
    cascade: Texture,
    light: Texture,
    view: [f32; 2],
    grid: [f32; 2],
    /// Probes for one pixel.
    density: f32,
    /// Pixels for one unit of the drawing.
    scale: f32,
}

impl LightTableScene {
    pub fn new() -> Self {
        Self {
            is_moving: true,
            stamps: preset(),
            has_wanderers: true,
            history: Vec::new(),
            sky: [0.0; 3],
            programs: Programs::new()
                .inspect_err(|error| eprintln!("{error}"))
                .ok(),
            textures: None,
            drawn_stamps: None,
            frames_to_settle: FRAMES_TO_SETTLE,
            is_odd_frame: false,
            time: 2.2,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn set_sky(&mut self, sky: [f32; 3]) {
        if self.sky != sky {
            self.sky = sky;
            self.frames_to_settle = FRAMES_TO_SETTLE;
        }
    }

    pub fn begin_stroke(&mut self) {
        self.history.push(Snapshot {
            stamps: self.stamps.clone(),
            has_wanderers: self.has_wanderers,
        });
        if self.history.len() > 50 {
            self.history.remove(0);
        }
    }

    /// Paints a line between two points of a view of `size` points. `light` is `None` for the eraser.
    pub fn paint(
        &mut self,
        [from, to]: [Point; 2],
        size: (f32, f32),
        radius: f32,
        light: Option<[f32; 3]>,
    ) {
        let unit = 1.0 / scale(size.0, size.1);
        let place = |point: Point| (point - Point::new(size.0 / 2.0, size.1 / 2.0)) * unit;
        self.stamps.push(Stamp {
            from: place(from),
            to: place(to),
            radius: radius * unit,
            light: light.unwrap_or(WALL),
            erases: light.is_none(),
        });
        self.frames_to_settle = FRAMES_TO_SETTLE;
    }

    pub fn undo(&mut self) {
        if let Some(last) = self.history.pop() {
            self.replace(last.stamps, last.has_wanderers);
        }
    }

    pub fn clear(&mut self) {
        self.begin_stroke();
        self.replace(Vec::new(), false);
    }

    pub fn reset(&mut self) {
        self.begin_stroke();
        self.replace(preset(), true);
    }

    fn replace(&mut self, stamps: Vec<Stamp>, has_wanderers: bool) {
        self.stamps = stamps;
        self.has_wanderers = has_wanderers;
        self.drawn_stamps = None;
    }
}

impl Drawing for LightTableScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        let backing = context.scale;
        let view = [context.width, context.height].map(|side| (side * backing).round().max(1.0));
        if (self.textures.as_ref()).is_none_or(|textures| textures.view != view) {
            self.textures = Textures::new(context.canvas, view, backing);
            self.drawn_stamps = None;
        }
        let (Some(programs), Some(textures)) = (&self.programs, &mut self.textures) else {
            return;
        };
        if self.is_moving {
            self.time += delta;
        }
        if self.drawn_stamps.is_none() {
            self.frames_to_settle = FRAMES_TO_SETTLE;
        }

        // Light only has to be gathered again when something changed, plus some frames for its bounces.
        // The lamps wander so slowly that every other frame is enough for them.
        self.is_odd_frame = !self.is_odd_frame;
        let wander = self.has_wanderers && self.is_moving && self.is_odd_frame;
        if self.frames_to_settle > 0 || wander {
            self.frames_to_settle = self.frames_to_settle.saturating_sub(1);
            let (view, scale) = (textures.view, textures.scale);
            let is_new = self.drawn_stamps.is_none();
            let added = &self.stamps[self.drawn_stamps.unwrap_or(0)..];
            textures.canvas.draw(|canvas| {
                if is_new {
                    canvas.clear(Color::TRANSPARENT);
                }
                programs.paint(canvas, added, view, scale);
            });
            self.drawn_stamps = Some(self.stamps.len());
            let painted = textures.canvas.image();
            textures.scene.draw(|canvas| {
                let mut paint = Paint::default();
                paint.set_blend_mode(BlendMode::Src);
                canvas.draw_image(&painted, (0, 0), Some(&paint));
                if self.has_wanderers {
                    programs.paint(canvas, &wanderers(self.time), view, scale);
                }
            });
            // `None` only when the graphics processor is gone.
            let _ = textures.illuminate(programs, self.sky);
        }

        let mut paint = Paint::default();
        paint.set_shader(textures.composite(programs, backing));
        context.canvas.draw_paint(&paint);
    }
}

impl Textures {
    fn new(canvas: &SkCanvas, view: [f32; 2], backing: f32) -> Option<Self> {
        let (grid, density) = probes(view[0], view[1], backing);
        let texture = |[width, height]: [f32; 2]| {
            Texture::new(canvas, width as i32, height as i32, ColorType::RGBAF16)
        };
        Some(Self {
            canvas: texture(view)?,
            scene: texture(view)?,
            seeds: texture(grid)?,
            distance: texture(grid)?,
            cascade: texture(grid)?,
            light: texture(grid)?,
            view,
            grid,
            density,
            scale: scale(view[0], view[1]),
        })
    }

    fn illuminate(&mut self, programs: &Programs, sky: [f32; 3]) -> Option<()> {
        let (view, grid, density) = (self.view, self.grid, [self.density]);
        let scene = self.scene.sampler(FilterMode::Linear)?;
        self.seeds.pass(programs.seed.shader(
            &[("view", &view), ("density", &density)],
            std::slice::from_ref(&scene),
        ));
        let mut jump = (grid[0].max(grid[1]) as u32).next_power_of_two() / 2;
        while jump > 0 {
            let seeds = self.seeds.sampler(FilterMode::Nearest)?;
            self.seeds.pass(
                (programs.flood).shader(&[("grid", &grid), ("jump", &[jump as f32])], &[seeds]),
            );
            jump /= 2;
        }
        let seeds = self.seeds.sampler(FilterMode::Nearest)?;
        self.distance.pass(programs.distance.shader(&[], &[seeds]));
        let field = self.distance.sampler(FilterMode::Linear)?;
        let before = self.light.sampler(FilterMode::Linear)?;
        // From the far light to the near one. The last pass writes the picture's light.
        for index in (0..CASCADES).rev() {
            let above = self.cascade.sampler(FilterMode::Nearest)?;
            let uniforms = [
                ("grid", &grid[..]),
                ("density", &density),
                ("sky", &sky),
                ("tiles", &[(1 << index) as f32]),
                ("is_last", &[if index == CASCADES - 1 { 1.0 } else { 0.0 }]),
            ];
            let shader = programs.gather.shader(
                &uniforms,
                &[scene.clone(), field.clone(), above, before.clone()],
            );
            let output = match index {
                0 => &mut self.light,
                _ => &mut self.cascade,
            };
            output.pass(shader);
        }
        Some(())
    }

    fn composite(&mut self, programs: &Programs, backing: f32) -> Option<skia_safe::Shader> {
        let scene = self.scene.sampler(FilterMode::Linear)?;
        let light = self.light.sampler(FilterMode::Linear)?;
        programs.composite.shader(
            &[
                ("view", &self.view),
                ("density", &[self.density]),
                ("backing", &[backing]),
            ],
            &[scene, light],
        )
    }
}

impl Programs {
    fn new() -> Result<Self, String> {
        Ok(Self {
            stamp: ShaderFunction::new(STAMP)?,
            seed: ShaderFunction::new(SEED)?,
            flood: ShaderFunction::new(FLOOD)?,
            distance: ShaderFunction::new(DISTANCE)?,
            gather: ShaderFunction::new(&format!("{HEADING}{GATHER}"))?,
            composite: ShaderFunction::new(&format!("{HEADING}{COMPOSITE}"))?,
        })
    }

    /// Each stamp is a rectangle around a capsule.
    fn paint(&self, canvas: &SkCanvas, stamps: &[Stamp], view: [f32; 2], scale: f32) {
        let middle = Point::new(view[0] / 2.0, view[1] / 2.0);
        for stamp in stamps {
            let (from, to) = (stamp.from * scale + middle, stamp.to * scale + middle);
            let radius = (stamp.radius * scale).max(2.0);
            let shader = self.stamp.shader(
                &[
                    ("ends", &[from.x, from.y, to.x, to.y]),
                    ("radius", &[radius]),
                    ("light", &stamp.light),
                ],
                &[],
            );
            let Some(shader) = shader else { continue };
            let mut paint = Paint::default();
            paint.set_shader(shader).set_blend_mode(match stamp.erases {
                true => BlendMode::DstOut,
                false => BlendMode::SrcOver,
            });
            let around = Rect::new(
                from.x.min(to.x),
                from.y.min(to.y),
                from.x.max(to.x),
                from.y.max(to.y),
            );
            canvas.draw_rect(around.with_outset((radius + 1.0, radius + 1.0)), &paint);
        }
    }
}

const STAMP: &str = "
uniform float4 ends; uniform float radius; uniform float3 light;
half4 main(float2 p) {
    float2 line = ends.zw - ends.xy, offset = p - ends.xy;
    float along = saturate(dot(offset, line) / max(dot(line, line), 1e-4));
    float depth = radius - length(offset - line * along);
    // Hotter in the middle, like a tube.
    return half4(float4(light * mix(0.55, 1.35, saturate(depth / radius)), 1) * saturate(depth + 0.5));
}
";

// Distance to the nearest thing, by jump flooding. A cell holds the place of the nearest seed, and 1 if it knows one.

const SEED: &str = "
uniform shader scene; uniform float2 view; uniform float density;
half4 main(float2 p) {
    float2 pixel = p / density;
    bool solid = pixel.x < view.x && pixel.y < view.y && scene.eval(pixel).a > 0.5;
    return solid ? half4(floor(p), 0, 1) : half4(0);
}
";

const FLOOD: &str = "
uniform shader seeds; uniform float2 grid; uniform float jump;
half4 main(float2 p) {
    float4 best = float4(0);
    float nearest = 1e9;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            float2 place = p + float2(float(x), float(y)) * jump;
            if (place.x < 0 || place.y < 0 || place.x > grid.x || place.y > grid.y) continue;
            float4 seed = seeds.eval(place);
            if (seed.a == 0) continue;
            float2 way = seed.xy - floor(p);
            float away = dot(way, way);
            if (away < nearest) { nearest = away; best = seed; }
        }
    }
    return half4(best);
}
";

const DISTANCE: &str = "
uniform shader seeds;
half4 main(float2 p) {
    float4 seed = seeds.eval(p);
    return half4(seed.a == 0 ? 4000.0 : distance(seed.xy, floor(p)), 0, 0, 1);
}
";

const HEADING: &str = "
float2 heading(float index, float count) {
    float angle = (index + 0.5) * 6.28318530718 / count;
    return float2(cos(angle), sin(angle));
}
";

/// Radiance cascades. Cascade n has a probe every 2^n cells, 4^(n + 1) directions, and looks from (4^n - 1) / 3 to
/// (4^(n + 1) - 1) / 3 cells away. The texture is split into 2^n by 2^n `tiles`. A tile holds all probes for one
/// direction of the cascade below, as the average of the 4 directions that split it.
const GATHER: &str = "
uniform shader scene; uniform shader field; uniform shader above; uniform shader before;
uniform float2 grid; uniform float density; uniform float3 sky;
uniform float tiles; uniform float is_last;

// The light a ray meets, and 1 if it meets nothing.
float4 march(float2 start, float2 end) {
    float far = distance(start, end);
    float2 way = (end - start) / max(far, 1e-4);
    float gone = 0;
    for (int i = 0; i < 40; i++) {
        if (gone >= far) break;
        float2 place = start + way * gone;
        if (place.x < 0 || place.y < 0 || place.x > grid.x || place.y > grid.y) return float4(sky, 0);
        float space = field.eval(place).r;
        if (space < 0.6) {
            float4 thing = scene.eval(place / density);
            // What this spot received in the last frame, just in front of it, bounces off.
            float3 received = before.eval(place - way * 2.5).rgb;
            return float4(thing.rgb / max(thing.a, 0.05) + received * 0.5, 0);
        }
        gone += max(space - 0.4, 0.5);
    }
    return float4(0, 0, 0, 1);
}

half4 main(float2 p) {
    float2 probes = grid / tiles;
    float2 tile = floor(p / probes), probe = floor(p) - tile * probes;
    float parent = tile.x + tile.y * tiles, parents = tiles * tiles;
    float near = (parents - 1) / 3, far = (4 * parents - 1) / 3;
    // All four rays leave from where the ray of the cascade below ended: no gaps, no leaks.
    float2 start = (probe + 0.5) * tiles;
    if (tiles > 1) start += heading(parent, parents) * near;

    // The four probes above that surround this one.
    float2 inside = (probe + 0.5) / 2 - 0.5;
    float2 corner = floor(inside), widest = probes / 2 - 1, share = inside - corner;

    float3 sum = float3(0);
    for (int i = 0; i < 4; i++) {
        float direction = parent * 4 + float(i);
        float2 ahead = heading(direction, parents * 4);
        float row = floor(direction / (tiles * 2));
        float2 tile_above = float2(direction - row * tiles * 2, row) * (probes / 2);
        // The bilinear fix: do not blend the four probes and then guess. Aim one ray at where each of
        // them starts to look, ask that probe alone, and blend the four finished answers.
        for (int y = 0; y < 2; y++) {
            for (int x = 0; x < 2; x++) {
                float2 side = float2(float(x), float(y));
                float2 other = clamp(corner + side, float2(0), widest);
                float2 weight = mix(1 - share, share, side);
                float4 ray = march(start, (other + 0.5) * tiles * 2 + ahead * far);
                if (ray.a == 1) ray.rgb = is_last == 1 ? sky : float3(above.eval(tile_above + other + 0.5).rgb);
                sum += ray.rgb * weight.x * weight.y;
            }
        }
    }
    return half4(sum / 4, 1);
}
";

const COMPOSITE: &str = "
uniform shader scene; uniform shader light;
uniform float2 view; uniform float density; uniform float backing;
float hash(float2 p) {
    float3 q = fract(float3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
half4 main(float2 p) {
    float2 pixel = floor(p * backing) + 0.5, place = pixel * density;
    float4 thing = scene.eval(pixel);
    float3 received = light.eval(place).rgb;

    // The table: fine paper with a lattice of pin holes.
    float2 cell = abs(fract((pixel - view / 2) / backing / 26) - 0.5) * 26;
    float hole = 1 - smoothstep(0.7, 1.3, length(cell - 13));
    float3 table = received * (0.92 + 0.08 * hash(floor(pixel))) * (1 - 0.45 * hole);

    // Walls catch the light at their rim.
    float3 rim = float3(0);
    for (int i = 0; i < 6; i++) {
        float index = float(i) * 2;
        rim += light.eval(place + heading(index, 12) * 5.0).rgb / 12;
        rim += light.eval(place + heading(index + 1, 12) * 2.5).rgb / 12;
    }
    float3 solid = thing.rgb + (0.55 * rim + 0.004) * thing.a;

    float3 color = (table * (1 - thing.a) + solid) * 1.7;
    color = mix(color, float3(dot(color, float3(0.21, 0.72, 0.07))), 0.06);
    // A toe, as film has: shadows go deep and mixed light keeps its colour.
    color *= color / (color + 0.10);
    color = 1 - exp(-color);
    color = mix(12.92 * color, 1.055 * pow(max(color, 0.0031), float3(1 / 2.4)) - 0.055, step(0.0031308, color));
    return half4(color + (hash(pixel + 7) - 0.5) / 255, 1);
}
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shaders_compile() {
        assert_eq!(Programs::new().err(), None);
    }

    #[test]
    fn probes_fill_whole_blocks_and_the_rays_cross_the_picture() {
        for (width, height, backing) in [
            (720.0, 720.0, 2.0),
            (1800.0, 1300.0, 2.0),
            (5120.0, 1400.0, 1.0),
        ] {
            let ([columns, rows], density) = probes(width, height, backing);
            let block = (1 << (CASCADES - 1)) as f32;
            assert_eq!((columns % block, rows % block), (0.0, 0.0));
            assert!(columns >= width * density && rows >= height * density);
            let reach = ((1 << (2 * CASCADES)) / 3) as f32;
            assert!(reach > columns.hypot(rows));
        }
    }

    #[test]
    fn undo_brings_back_a_cleared_table() {
        let mut scene = LightTableScene::new();
        let before = scene.stamps.clone();
        scene.clear();
        assert!(scene.stamps.is_empty() && !scene.has_wanderers);
        scene.undo();
        assert!(scene.stamps == before && scene.has_wanderers && !scene.can_undo());
    }
}

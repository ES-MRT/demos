//! Thousands of dots that push and pull each other by [`Attractions`].
//! Lengths are in reaches: 1 is as far as a dot can feel another. The world is a torus: what leaves on the right comes
//! back on the left.

use bk::canvas::{CanvasContext, Drawing};
use bk::shader::ShaderFunction;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::thread;

use skia_safe::{BlendMode, Color, Paint, Point, Vertices, vertices::VertexMode};

pub const KINDS: usize = 6;

/// Who likes whom. Row by row: how much a dot of that kind is drawn to each other kind, -1 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attractions([[f32; KINDS]; KINDS]);

impl Attractions {
    /// `rule` gets the row and how many kinds further round the circle the column is, 0 to 5.
    fn new(rule: impl Fn(usize, usize) -> f32) -> Self {
        Self(std::array::from_fn(|row| {
            std::array::from_fn(|column| rule(row, (column + KINDS - row) % KINDS))
        }))
    }

    /// Steps of a quarter, so the editor can show and reach every value.
    pub fn random() -> Self {
        // The standard library's only source of chance.
        let chance = RandomState::new();
        Self::new(|row, ahead| (chance.hash_one((row, ahead)) % 9) as f32 / 4.0 - 1.0)
    }

    pub fn get(&self, row: usize, column: usize) -> f32 {
        self.0[row][column]
    }

    pub fn set(&mut self, row: usize, column: usize, value: f32) {
        self.0[row][column] = value.clamp(-1.0, 1.0);
    }
}

/// Rules that reliably grow into something with a name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preset {
    Cells,
    Worms,
    Chasers,
    Strands,
    Crystals,
}

impl Preset {
    pub const ALL: [Self; 5] = [
        Self::Cells,
        Self::Worms,
        Self::Chasers,
        Self::Strands,
        Self::Crystals,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cells => "Cells",
            Self::Worms => "Worms",
            Self::Chasers => "Chasers",
            Self::Strands => "Strands",
            Self::Crystals => "Crystals",
        }
    }

    pub fn attractions(self) -> Attractions {
        let ring = |rule: [f32; KINDS]| Attractions::new(move |_, ahead| rule[ahead]);
        match self {
            // Three pairs of a core and a skin. The skin wants its core more than the core wants it.
            Self::Cells => Attractions::new(|row, ahead| {
                if row % 2 == 0 {
                    [1.0, 0.5, -1.0, -0.5, -1.0, -0.5][ahead]
                } else {
                    [0.25, -0.5, -0.5, -0.75, -0.5, 0.75][ahead]
                }
            }),
            Self::Worms => ring([1.0, 0.5, -1.0, -1.0, -1.0, 0.5]),
            Self::Chasers => ring([0.5, 1.0, -0.5, -0.5, -0.5, -0.5]),
            Self::Strands => ring([-0.5, 0.5, -0.25, 1.0, -0.25, 0.5]),
            Self::Crystals => ring([-1.0, 1.0, -1.0, 1.0, -1.0, 1.0]),
        }
    }
}

const COUNT: usize = 7168;
/// The area is always the same, so the dots are as crowded in a small window as in a large one.
const AREA: f32 = 520.0;
/// Closer than this, dots always push apart.
const CORE: f32 = 0.3;
const WARM_UP: usize = 260;

/// Its number tells its kind.
#[derive(Clone, Copy)]
struct Dot {
    place: Point,
    speed: Point,
}

fn kind(id: usize) -> usize {
    id % KINDS
}

/// What acts on the dots in one step.
struct Step {
    size: Point,
    pointer: Point,
    /// Positive pulls, negative pushes, 0 is no pointer.
    pull: f32,
    pulse: f32,
    delta: f32,
}

/// The dots sorted into squares at least one reach wide, so only near ones are compared.
#[derive(Default)]
struct Grid {
    columns: usize,
    rows: usize,
    /// Where each square begins in the lists below, and the end.
    starts: Vec<usize>,
    x: Vec<f32>,
    y: Vec<f32>,
    /// How much each dot of the lists is liked by each kind.
    liked: [Vec<f32>; KINDS],
}

/// Dots that are compared at once, for the vector instructions of the processor.
const LANES: usize = 8;

impl Grid {
    fn cell(&self, place: Point, size: Point) -> (usize, usize) {
        let along =
            |at: f32, size: f32, count: usize| ((at / size * count as f32) as usize).min(count - 1);
        (
            along(place.x, size.x, self.columns),
            along(place.y, size.y, self.rows),
        )
    }

    fn fill(&mut self, dots: &[Dot], size: Point, attractions: &Attractions) {
        self.columns = (size.x as usize).max(1);
        self.rows = (size.y as usize).max(1);
        self.starts.clear();
        self.starts.resize(self.columns * self.rows + 1, 0);
        let index = |grid: &Self, dot: &Dot| {
            let (column, row) = grid.cell(dot.place, size);
            row * grid.columns + column
        };
        for dot in dots {
            let cell = index(self, dot);
            self.starts[cell] += 1;
        }
        let mut end = 0;
        for start in &mut self.starts {
            end += *start;
            *start = end;
        }
        // Whole lanes can be read behind the last dot.
        let length = dots.len() + LANES;
        for list in [&mut self.x, &mut self.y]
            .into_iter()
            .chain(&mut self.liked)
        {
            list.resize(length, 0.0);
        }
        for (id, dot) in dots.iter().enumerate() {
            let cell = index(self, dot);
            self.starts[cell] -= 1;
            let slot = self.starts[cell];
            (self.x[slot], self.y[slot]) = (dot.place.x, dot.place.y);
            for (row, liked) in self.liked.iter_mut().enumerate() {
                liked[slot] = attractions.get(row, kind(id));
            }
        }
    }

    /// All pushes and pulls on a dot of `kind` at `place`.
    fn force(&self, kind: usize, place: Point, size: Point) -> Point {
        let (column, row) = self.cell(place, size);
        let mut force = Point::default();
        for step in 0..self.rows.min(3) {
            let first = (row + self.rows - 1 + step) % self.rows * self.columns;
            let mut add = |columns: Range<usize>| {
                let slots = self.starts[first + columns.start]..self.starts[first + columns.end];
                force += self.force_of(slots, kind, place, size);
            };
            // Neighbours in a row lie one after the other in the lists.
            if self.columns < 3 {
                add(0..self.columns);
            } else if column == 0 {
                add(self.columns - 1..self.columns);
                add(0..2);
            } else if column == self.columns - 1 {
                add(column - 1..column + 1);
                add(0..1);
            } else {
                add(column - 1..column + 2);
            }
        }
        force * 13.0
    }

    fn force_of(&self, slots: Range<usize>, kind: usize, place: Point, size: Point) -> Point {
        let (mut across, mut down) = ([0.0f32; LANES], [0.0f32; LANES]);
        let liked = &self.liked[kind];
        // The short way round the torus.
        let nearest = |way: f32, size: f32| {
            let way = if way > size * 0.5 { way - size } else { way };
            if way < size * -0.5 { way + size } else { way }
        };
        for start in slots.clone().step_by(LANES) {
            let lanes = start..start + LANES;
            let (x, y) = (&self.x[lanes.clone()], &self.y[lanes.clone()]);
            let (liked, count) = (&liked[lanes], (slots.end - start) as u32);
            for lane in 0..LANES {
                let way_x = nearest(x[lane] - place.x, size.x);
                let way_y = nearest(y[lane] - place.y, size.y);
                let square = way_x * way_x + way_y * way_y;
                let distance = square.max(1e-8).sqrt();
                // Too close: always apart. Further out: a tent, highest halfway, times the liking.
                let apart = (distance / CORE - 1.0) * 5.0;
                let tent = liked[lane] * (1.0 - (2.0 * distance - 1.0 - CORE).abs() / (1.0 - CORE));
                let strength = if distance < CORE { apart } else { tent };
                let is_near = (1e-8..1.0).contains(&square) && (lane as u32) < count;
                let push = if is_near { strength / distance } else { 0.0 };
                across[lane] += way_x * push;
                down[lane] += way_y * push;
            }
        }
        Point::new(across.iter().sum(), down.iter().sum())
    }
}

fn smoothstep(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Step {
    fn advance(&self, id: usize, dot: &mut Dot, grid: &Grid) {
        let (size, place) = (self.size, dot.place);
        let mut force = grid.force(kind(id), place, size);
        if self.pull != 0.0 {
            let mut way = self.pointer - place;
            way.x -= size.x * (way.x / size.x).round();
            way.y -= size.y * (way.y / size.y).round();
            let distance = way.length() + 1e-4;
            let reach = smoothstep(3.2, 0.4, distance) * smoothstep(0.0, 0.5, distance);
            force += way * (self.pull * 26.0 * reach / distance);
        }
        if self.pulse > 0.0 {
            let way = place - size * 0.5;
            let from_middle = way + Point::new(1e-4, 1e-4);
            let strength = self.pulse * 170.0 * (-way.dot(way) / 60.0).exp();
            force += from_middle * (strength / from_middle.length().max(1e-6));
        }
        // Friction halves the speed every 0.05 s, whatever the frame rate.
        let mut speed = dot.speed * (-self.delta / 0.05).exp2() + force * self.delta;
        speed *= (14.0 / (speed.length() + 1e-4)).min(1.0);
        let place = place + speed * self.delta;
        dot.speed = speed;
        dot.place = Point::new(place.x.rem_euclid(size.x), place.y.rem_euclid(size.y));
    }
}

/// The hash of the Swift demo, so both start from the same places.
fn chance(n: u32) -> f32 {
    let n = (n ^ 61) ^ (n >> 16);
    let n = n.wrapping_mul(9);
    let n = (n ^ (n >> 4)).wrapping_mul(0x27d4_eb2d);
    (n ^ (n >> 15)) as f32 / 4_294_967_296.0
}

pub struct ParticleLifeScene {
    pub attractions: Attractions,
    pub is_dark: bool,
    /// From 0 to 1 across the stage.
    pub pointer: Option<Point>,
    pub pull: f32,
    pulse: f32,
    dots: Vec<Dot>,
    grid: Grid,
    size: Point,
    programs: Option<Programs>,
}

struct Programs {
    backdrop: ShaderFunction,
    dots: ShaderFunction,
}

impl Programs {
    fn new() -> Result<Self, String> {
        Ok(Self {
            backdrop: ShaderFunction::new(BACKDROP)?,
            dots: ShaderFunction::new(DOTS)?,
        })
    }
}

impl ParticleLifeScene {
    pub fn new() -> Self {
        let programs = Programs::new();
        if let Err(error) = &programs {
            eprintln!("Particle Life: {error}");
        }
        Self {
            attractions: Preset::Worms.attractions(),
            is_dark: false,
            pointer: None,
            pull: 1.0,
            pulse: 0.0,
            dots: Vec::new(),
            grid: Grid::default(),
            size: Point::default(),
            programs: programs.ok(),
        }
    }

    /// A push out of the middle that breaks up what has formed.
    pub fn send_pulse(&mut self) {
        self.pulse = 1.0;
    }

    fn step(&mut self, step: &Step) {
        self.grid.fill(&self.dots, step.size, &self.attractions);
        let grid = &self.grid;
        let share = COUNT.div_ceil(
            thread::available_parallelism()
                .map_or(1, usize::from)
                .min(4),
        );
        thread::scope(|scope| {
            for (part, dots) in self.dots.chunks_mut(share).enumerate() {
                scope.spawn(move || {
                    for (index, dot) in dots.iter_mut().enumerate() {
                        step.advance(part * share + index, dot, grid);
                    }
                });
            }
        });
    }

    /// Lets the world live for `delta` seconds in a view of this size.
    fn advance(&mut self, width: f32, height: f32, delta: f32) {
        let aspect = width / height;
        let size = Point::new((AREA * aspect).sqrt(), (AREA / aspect).sqrt());
        let mut step = Step {
            size,
            pointer: Point::default(),
            pull: 0.0,
            pulse: self.pulse,
            delta: 1.0 / 40.0,
        };
        self.pulse = (self.pulse - delta * 3.0).max(0.0);
        if self.dots.is_empty() {
            let place = |id: u32| {
                Point::new(
                    chance(id * 2 + 11) * size.x,
                    chance(id * 2 + 90001) * size.y,
                )
            };
            self.dots.extend((0..COUNT as u32).map(|id| Dot {
                place: place(id),
                speed: Point::default(),
            }));
            // Some seconds of life before the first frame, so there is something to see at once.
            for _ in 0..WARM_UP {
                self.step(&step);
            }
        } else {
            if self.size != size {
                for dot in &mut self.dots {
                    dot.place.x *= size.x / self.size.x;
                    dot.place.y *= size.y / self.size.y;
                }
            }
            if delta > 0.0 {
                if let Some(pointer) = self.pointer {
                    step.pull = self.pull;
                    step.pointer = Point::new(pointer.x * size.x, pointer.y * size.y);
                }
                step.delta = delta.min(1.0 / 30.0);
                self.step(&step);
            }
        }
        self.size = size;
    }

    /// Two triangles for each dot, `radius` reaches around it. The texture coordinates carry the spot, -1 to 1, and
    /// the kind, 4 further along for each.
    fn squares(&self, radius: f32, scale: f32) -> Vertices {
        const CORNERS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
        let mut places = Vec::with_capacity(self.dots.len() * 4);
        let mut spots = Vec::with_capacity(self.dots.len() * 4);
        let mut corners = Vec::with_capacity(self.dots.len() * 6);
        for (id, dot) in self.dots.iter().enumerate() {
            let first = (id * 4) as u16;
            corners.extend([0, 1, 2, 1, 2, 3].map(|corner| first + corner));
            for (x, y) in CORNERS {
                places.push((dot.place + Point::new(x, y) * radius) * scale);
                spots.push(Point::new(x + 4.0 * kind(id) as f32, y));
            }
        }

        // White, for the shader to be multiplied by: Skia asks for a colour a corner.
        let colors = vec![Color::WHITE; places.len()];
        Vertices::new_copy(
            VertexMode::Triangles,
            &places,
            &spots,
            &colors,
            Some(&corners),
        )
    }
}

impl Drawing for ParticleLifeScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        let (width, height) = (context.width, context.height);
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        self.advance(width, height, delta);
        let Some(programs) = &self.programs else {
            return;
        };
        let dark = [f32::from(u8::from(self.is_dark))];
        let mut paint = Paint::default();
        paint.set_shader(programs.backdrop.shader(
            &[
                ("size", &[width, height]),
                ("backing", &[context.scale]),
                ("dark", &dark),
            ],
            &[],
        ));
        context.canvas.draw_paint(&paint);

        let tints = if self.is_dark { NIGHT } else { DAY };
        // Points a reach.
        let unit = height / self.size.y;
        let halo = if self.is_dark { 0.62 } else { 0.42 };
        let dot = f32::max(0.075, 1.6 / (unit * context.scale));
        // First every halo, then every dot, so that no halo covers a dot.
        for (is_dot, radius) in [(0.0, halo), (1.0, dot)] {
            paint.set_shader(programs.dots.shader(
                &[
                    ("tints", tints.as_flattened()),
                    ("is_dot", &[is_dot]),
                    ("dark", &dark),
                    ("soft", &[1.5 / (radius * unit * context.scale)]),
                ],
                &[],
            ));
            // Light adds up in the dark; on paper the halo is a thin wash of colour.
            let adds = self.is_dark && is_dot == 0.0;
            paint.set_blend_mode(if adds {
                BlendMode::Plus
            } else {
                BlendMode::SrcOver
            });
            (context.canvas).draw_vertices(
                &self.squares(radius, unit),
                BlendMode::Modulate,
                &paint,
            );
        }
    }
}

const NIGHT: [[f32; 3]; KINDS] = [
    [1.00, 0.27, 0.42],
    [1.00, 0.62, 0.18],
    [0.98, 0.90, 0.42],
    [0.22, 0.92, 0.62],
    [0.22, 0.68, 1.00],
    [0.68, 0.42, 1.00],
];
const DAY: [[f32; 3]; KINDS] = [
    [0.86, 0.13, 0.30],
    [0.93, 0.45, 0.05],
    [0.80, 0.62, 0.02],
    [0.03, 0.58, 0.40],
    [0.04, 0.42, 0.85],
    [0.46, 0.22, 0.82],
];

const BACKDROP: &str = "
uniform float2 size; uniform float backing; uniform float dark;
half4 main(float2 p) {
    float edge = length((p / size - 0.5) * float2(1.1, 1.3));
    float3 night = mix(float3(0.045, 0.050, 0.095), float3(0.012, 0.012, 0.030), smoothstep(0.0, 0.8, edge));
    float3 day = mix(float3(0.985, 0.985, 0.98), float3(0.925, 0.930, 0.945), smoothstep(0.1, 0.9, edge));
    float noise = fract(sin(dot(p * backing, float2(12.9898, 78.233))) * 43758.5453) - 0.5;
    return half4(half3((dark > 0 ? night : day) + noise / 200), 1);
}
";

const DOTS: &str = "
uniform float3 tints[6]; uniform float is_dot; uniform float dark; uniform float soft;
half4 main(float2 p) {
    float kind = floor((p.x + 2) / 4);
    float3 tint = float3(0);
    for (int i = 0; i < 6; i++) {
        if (float(i) == kind) tint = tints[i];
    }
    float away = length(float2(p.x - 4 * kind, p.y));
    if (is_dot > 0) {
        float inside = 1 - smoothstep(1 - soft, 1.0, away);
        float3 color = dark > 0 ? mix(tint, float3(1), 0.35 * (1 - away)) : tint;
        return half4(float4(color * inside, inside));
    }
    float glow = max(0.0, 1 - away);
    glow *= glow * (dark > 0 ? 0.05 : 0.10);
    return half4(float4(tint, 1) * glow);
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
    fn the_grid_finds_what_every_dot_against_every_other_finds() {
        for (width, height) in [(20.0f32, 26.0f32), (2.5, 9.0)] {
            let size = Point::new(width, height);
            let dots: Vec<Dot> = (0..600)
                .map(|id| Dot {
                    place: Point::new(chance(id) * width, chance(id + 7000) * height),
                    speed: Point::default(),
                })
                .collect();
            let attractions = Preset::Cells.attractions();
            let mut grid = Grid::default();
            grid.fill(&dots, size, &attractions);
            for (id, dot) in dots.iter().enumerate() {
                let mut force = Point::default();
                for (other, near) in dots.iter().enumerate() {
                    let mut way = near.place - dot.place;
                    way.x -= size.x * (way.x / size.x).round();
                    way.y -= size.y * (way.y / size.y).round();
                    let distance = way.length();
                    if !(1e-4..1.0).contains(&distance) {
                        continue;
                    }
                    let strength = if distance < CORE {
                        (distance / CORE - 1.0) * 5.0
                    } else {
                        attractions.get(kind(id), kind(other))
                            * (1.0 - (2.0 * distance - 1.0 - CORE).abs() / (1.0 - CORE))
                    };
                    force += way * (strength / distance * 13.0);
                }
                let found = grid.force(kind(id), dot.place, size);
                assert!((force - found).length() < 1e-2, "{force:?} {found:?}");
            }
        }
    }

    #[test]
    fn dots_stay_in_the_world_when_it_changes_its_shape() {
        let mut scene = ParticleLifeScene::new();
        scene.advance(800.0, 600.0, 0.0);
        scene.send_pulse();
        scene.pointer = Some(Point::new(0.9, 0.1));
        for (width, height) in [(800.0, 600.0), (300.0, 900.0), (900.0, 200.0)] {
            scene.advance(width, height, 1.0 / 60.0);
            let inside = |dot: &Dot| {
                (0.0..=scene.size.x).contains(&dot.place.x)
                    && (0.0..=scene.size.y).contains(&dot.place.y)
            };
            assert!(scene.dots.iter().all(inside));
        }
    }

    #[test]
    fn random_rules_are_quarters() {
        let rules = Attractions::random();
        assert!(
            (rules.0.iter().flatten()).all(|rule| rule.abs() <= 1.0 && (rule * 4.0).fract() == 0.0)
        );
        assert_ne!(rules, Attractions::random());
    }

    #[test]
    #[ignore = "measures"]
    fn time_of_a_step() {
        let mut scene = ParticleLifeScene::new();
        let start = std::time::Instant::now();
        scene.advance(770.0, 668.0, 0.0);
        println!("warm up {:?}", start.elapsed());
        for preset in Preset::ALL {
            scene.attractions = preset.attractions();
            for _ in 0..200 {
                scene.advance(770.0, 668.0, 1.0 / 60.0);
            }
            let start = std::time::Instant::now();
            for _ in 0..100 {
                scene.advance(770.0, 668.0, 1.0 / 60.0);
            }
            println!("{} {:?} a step", preset.name(), start.elapsed() / 100);
        }
    }
}

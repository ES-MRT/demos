//! A small world with a ring and a moon, drawn in one bit.

use bk::canvas::{CanvasContext, Drawing};
use bk::shader::{ShaderFunction, Texture, sampler};
use skia_safe::{
    AlphaType, ColorType, Data, FilterMode, Image, ImageInfo, Paint, TileMode, images,
};

/// Angle and tilt of the globe. A push fades into the idle turn.
#[derive(Clone, Copy)]
pub struct GlobeSpin {
    /// Around the globe's own axis and towards the viewer, in radians and radians a second.
    pub angle: f32,
    pub tilt: f32,
    pub angle_speed: f32,
    pub tilt_speed: f32,
}

const MOST_TILT: f32 = 1.25;

impl GlobeSpin {
    /// Exact for any `delta`, so the frame rate does not matter.
    fn advance(&mut self, delta: f32, idle: f32) {
        let friction = 1.3;
        let kept = (-friction * delta).exp();
        self.angle += idle * delta + (self.angle_speed - idle) * (1.0 - kept) / friction;
        self.angle_speed = idle + (self.angle_speed - idle) * kept;
        self.turn(0.0, self.tilt_speed * (1.0 - kept) / friction);
        self.tilt_speed *= kept;
    }

    pub fn turn(&mut self, angle: f32, tilt: f32) {
        self.angle += angle;
        self.tilt = (self.tilt + tilt).clamp(-MOST_TILT, MOST_TILT);
    }
}

const TILE: usize = 64;

/// The cells that are on while the ranks are given out, and how crowded each place is.
#[derive(Clone)]
struct Cells {
    side: usize,
    is_on: Vec<bool>,
    energy: Vec<f32>,
}

impl Cells {
    fn set(&mut self, cell: usize, on: bool) {
        let side = self.side as isize;
        let reach = 6.min((side - 1) / 2);
        self.is_on[cell] = on;
        for y in -reach..=reach {
            for x in -reach..=reach {
                let weight = (-((x * x + y * y) as f32) / 4.5).exp();
                let column = (cell as isize % side + x + side) % side;
                let row = (cell as isize / side + y + side) % side;
                self.energy[(row * side + column) as usize] += if on { weight } else { -weight };
            }
        }
    }

    /// The tightest cluster of cells that are on, or the largest void among those that are off.
    fn extreme(&self, on: bool) -> usize {
        let mut best = 0;
        let mut most = f32::NEG_INFINITY;
        for (cell, energy) in self.energy.iter().enumerate() {
            let crowded = if on { *energy } else { -energy };
            if self.is_on[cell] == on && crowded > most {
                (best, most) = (cell, crowded);
            }
        }
        best
    }
}

/// Thresholds spread as evenly as possible and without a visible order: Robert Ulichney's void and cluster method on
/// a tile that repeats without a seam. Every number below `side * side` once; the cells below any of them are spread
/// evenly.
fn blue_noise(side: usize) -> Vec<usize> {
    let count = side * side;
    let mut cells = Cells {
        side,
        is_on: vec![false; count],
        energy: vec![0.0; count],
    };
    // A tenth of the cells, scattered by a small fixed random series, then evened out.
    let mut seed = 7u32;
    let first = count / 10;
    let mut placed = 0;
    while placed < first {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let cell = (seed >> 8) as usize % count;
        if !cells.is_on[cell] {
            cells.set(cell, true);
            placed += 1;
        }
    }
    for _ in 0..count {
        let cluster = cells.extreme(true);
        cells.set(cluster, false);
        let void = cells.extreme(false);
        cells.set(void, true);
        if void == cluster {
            break;
        }
    }

    let mut ranks = vec![0; count];
    let start = cells.clone();
    for rank in (0..first).rev() {
        let cluster = cells.extreme(true);
        cells.set(cluster, false);
        ranks[cluster] = rank;
    }
    cells = start;
    for rank in first..count {
        let void = cells.extreme(false);
        cells.set(void, true);
        ranks[void] = rank;
    }
    ranks
}

/// The ranks as a picture, 256 to a step of red and one to a step of green.
fn noise_tile() -> Option<Image> {
    let bytes: Vec<u8> = (blue_noise(TILE).into_iter())
        .flat_map(|rank| [(rank / 256) as u8, (rank % 256) as u8, 0, 255])
        .collect();
    let side = TILE as i32;
    let info = ImageInfo::new((side, side), ColorType::RGBA8888, AlphaType::Opaque, None);
    images::raster_from_data(&info, Data::new_copy(&bytes), 4 * TILE)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pattern {
    Bayer,
    BlueNoise,
}

pub struct DitheredGlobeScene {
    pub spin: GlobeSpin,
    pub is_held: bool,
    pub is_idle_moving: bool,
    pub pattern: Pattern,
    pub is_pinned: bool,
    /// Side of a dither cell in points.
    pub cell: f32,
    pub ink: [f32; 3],
    pub paper: [f32; 3],
    /// The sky is paper by day and ink by night.
    pub is_day: bool,
    programs: Option<(ShaderFunction, ShaderFunction)>,
    noise: Option<Image>,
    bits: Option<Texture>,
    moon: f32,
}

impl DitheredGlobeScene {
    pub fn new() -> Self {
        Self {
            spin: GlobeSpin {
                angle: 0.6,
                tilt: 0.36,
                angle_speed: 0.0,
                tilt_speed: 0.0,
            },
            is_held: false,
            is_idle_moving: true,
            pattern: Pattern::BlueNoise,
            is_pinned: true,
            cell: 2.0,
            ink: [0.0; 3],
            paper: [1.0; 3],
            is_day: false,
            programs: programs().inspect_err(|error| eprintln!("{error}")).ok(),
            noise: noise_tile(),
            bits: None,
            moon: 0.75,
        }
    }

    /// Radius of the globe: the ring and most of the moon's path fit the width.
    pub fn radius(width: f32, height: f32) -> f32 {
        (width / 4.3).min(height * 0.36)
    }
}

impl Drawing for DitheredGlobeScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        if !self.is_held {
            let idle = if self.is_idle_moving { 0.11 } else { 0.0 };
            self.spin.advance(delta, idle);
        }
        if self.is_idle_moving {
            self.moon += delta * 0.05;
        }

        // Two fine pixels make a cell, so that a pinned cell can stand at an angle and keep its shape.
        let scale = context.scale;
        let fine = (self.cell * scale / 2.0).round().max(1.0);
        let [width, height] =
            [context.width, context.height].map(|side| (side * scale / fine).ceil().max(1.0));
        if (self.bits.as_ref())
            .is_none_or(|bits| (bits.width, bits.height) != (width as i32, height as i32))
        {
            self.bits = Texture::new(
                context.canvas,
                width as i32,
                height as i32,
                ColorType::RGBA8888,
            );
        }
        let (Some((world, inks)), Some(noise), Some(bits)) =
            (&self.programs, &self.noise, &mut self.bits)
        else {
            return;
        };
        let flag = |on: bool| [if on { 1.0 } else { 0.0 }];
        let uniforms = [
            ("size", &[width, height][..]),
            ("radius", &[Self::radius(width, height)]),
            ("turn", &[self.spin.angle, self.spin.tilt, self.moon]),
            ("is_blue", &flag(self.pattern == Pattern::BlueNoise)),
            ("is_pinned", &flag(self.is_pinned)),
            ("is_day", &flag(self.is_day)),
        ];
        let Some(noise) = sampler(noise, FilterMode::Nearest, TileMode::Repeat, None) else {
            return;
        };
        bits.pass(world.shader(&uniforms, &[noise]));
        let Some(bits) = bits.sampler(FilterMode::Nearest) else {
            return;
        };
        let uniforms = [
            ("scale", &[scale][..]),
            ("fine", &[fine]),
            ("ink", &self.ink),
            ("paper", &self.paper),
        ];
        let mut paint = Paint::default();
        paint.set_shader(inks.shader(&uniforms, &[bits]));
        context.canvas.draw_paint(&paint);
    }
}

fn programs() -> Result<(ShaderFunction, ShaderFunction), String> {
    Ok((ShaderFunction::new(WORLD)?, ShaderFunction::new(INKS)?))
}

const INKS: &str = "
uniform shader bits;
uniform float scale; uniform float fine; uniform float3 ink; uniform float3 paper;
half4 main(float2 p) {
    float bit = bits.eval(floor(floor(p * scale) / fine) + 0.5).r;
    return half4(mix(ink, paper, bit), 1);
}
";

/// One fine pixel: black or white.
const WORLD: &str = "
uniform shader noise_tile;
uniform float2 size; uniform float radius;
uniform float3 turn;  // Angle, tilt, moon.
uniform float is_blue; uniform float is_pinned; uniform float is_day;
const float3 sun = float3(-0.60, 0.42, 0.68);
const float quarter = 0.785398163;

// Noise and ground
float hash(float3 p) {
    p = fract(p * float3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.x + p.y) * p.z);
}
float noise(float3 p) {
    float3 i = floor(p), f = p - i, w = f * f * f * (f * (f * 6 - 15) + 10);
    float2 o = float2(0, 1);
    float4 low = float4(hash(i), hash(i + o.yxx), hash(i + o.xyx), hash(i + o.yyx));
    float4 high = float4(hash(i + o.xxy), hash(i + o.yxy), hash(i + o.xyy), hash(i + o.yyy));
    float4 z = mix(low, high, w.z);
    float2 y = mix(z.xy, z.zw, w.y);
    return mix(y.x, y.y, w.x);
}
// Height of the ground: below 0 is sea.
float ground(float3 d) {
    float3 bend = float3(noise(d * 2.1 + 5), noise(d * 2.1 + 17), noise(d * 2.1 + 31)) - 0.5;
    float3 p = d * 1.45 + bend * 0.9 + 11.3;
    float land = 0, share = 0.5;
    for (int i = 0; i < 5; i++) { land += share * noise(p); p = p * 2.03 + 7.1; share *= 0.42; }
    float ridge = 1 - abs(2 * noise(d * 5.5 + bend * 2 + 3) - 1);
    float over = land - 0.45;
    return over + max(over, 0.0) * ridge * ridge * 2.6;
}
// Round holes with a rim, for the moon.
float craters_of(float3 p) {
    float3 cell = floor(p);
    float height = 0;
    for (int z = -1; z <= 1; z++) {
        for (int y = -1; y <= 1; y++) {
            for (int x = -1; x <= 1; x++) {
                float3 c = cell + float3(float(x), float(y), float(z));
                float3 center = c + 0.2 + 0.6 * float3(hash(c), hash(c + 9), hash(c + 23));
                float r = distance(p, center) / (0.28 + 0.24 * hash(c + 41));
                height += (1 - smoothstep(1.0, 1.35, r)) * smoothstep(0.65, 1.0, r)
                        - 0.9 * (1 - smoothstep(0.45, 1.0, r));
            }
        }
    }
    return height;
}
float craters(float3 d) { return craters_of(d * 2.6 + 3.7) + craters_of(d * 5.5 + 3.7) / 2; }

// Thresholds
// The 8 by 8 Bayer matrix, from the bits of the place.
float bayer(float2 p) {
    p = mod(p, 8.0);
    float value = 0, share = 16;
    for (int bit = 0; bit < 3; bit++) {
        float2 low = mod(p, 2.0);
        value += low.y * share + abs(low.x - low.y) * share * 2;
        p = floor(p / 2);
        share /= 4;
    }
    return (value + 0.5) / 64;
}
float threshold(float2 cell) {
    if (is_blue == 0) return bayer(cell);
    float2 rank = floor(noise_tile.eval(cell + 0.5).rg * 255 + 0.5);
    return (rank.x * 256 + rank.y + 0.5) / 4096;
}
// Which cell of a cube drawn around a ball a direction falls in. The tangent keeps cells even.
float2 cube_cell(float3 d, float ball, float facing) {
    float3 a = abs(d);
    float3 q = a.x > a.y && a.x > a.z ? float3(d.yz / d.x, d.x > 0 ? 0 : 1)
             : a.y > a.z ? float3(d.zx / d.y, d.y > 0 ? 2 : 3) : float3(d.xy / d.z, d.z > 0 ? 4 : 5);
    float cells = max(floor(ball * quarter / 8 + 0.5), 1.0) * 8;  // Whole matrices on each side.
    float2 place = (atan(q.xy) / quarter * 0.5 + 0.5) * cells;
    // Towards the limb cells shrink below a pixel and would flicker: use twice the size.
    float grow = exp2(clamp(floor(log2(1 / max(facing, 0.1)) + 0.35), 0.0, 1.0));
    return floor(place / grow) + q.z * float2(24, 40);
}

// Ring
float ring_density(float r) {
    if (r < 1.36 || r > 2.08) return 0;
    float bands = 0.62 + 0.55 * (noise(float3(r * 19, 0, 0)) - 0.5) + 0.35 * (noise(float3(r * 57, 4, 0)) - 0.5);
    float gap = smoothstep(0.018, 0.034, abs(r - 1.80)) * smoothstep(0.004, 0.012, abs(r - 1.99));
    float edge = smoothstep(1.36, 1.48, r) * (1 - smoothstep(2.05, 2.08, r));
    return saturate(bands * edge) * gap;
}

float3 around_x(float3 p, float a) { float c = cos(a), s = sin(a); return float3(p.x, c * p.y - s * p.z, s * p.y + c * p.z); }
float3 around_y(float3 p, float a) { float c = cos(a), s = sin(a); return float3(c * p.x + s * p.z, p.y, c * p.z - s * p.x); }

half4 main(float2 fine) {
    float2 center = size * float2(0.5, 0.49);
    float angle = turn.x, tilt = turn.y;
    float2 q = (fine - center) * float2(1, -1) / radius;
    float r = length(q);
    bool pinned = is_pinned == 1, day = is_day == 1;
    float3 light = normalize(sun), up = around_x(float3(0, 1, 0), tilt);
    float2 screen_cell = floor(fine / 2);

    // The sky: a glow on the sunny side, and stars that sink as the view tilts.
    float glow = exp(-(r - 1) * 5.0) * smoothstep(-0.35, 1.0, dot(q / max(r, 1e-3), normalize(sun.xy))) * 0.75;
    float value = glow;
    float2 cell = screen_cell;
    float2 star_cell = screen_cell + float2(0, floor(tilt * radius * 0.12));
    float2 yard = floor(star_cell / 15);
    float3 dice = float3(hash(float3(yard, 1)), hash(float3(yard, 2)), hash(float3(yard, 3)));
    float2 away = abs(star_cell - (yard * 15 + 2 + floor(dice.xy * 11)));
    if (dice.z > 0.72 && away.x + away.y < 0.5) value = 1;
    if (dice.z > 0.985 && away.x + away.y < 1.5) value = 1;
    bool is_sky = true;
    float depth = -1e3;
    float closest = r - 1;

    // The globe: walk down to the ground, whose mountains stand out a little.
    float highest = 0.045;
    if (r < 1 + highest + 2.2 / radius) {
        float3 p = float3(q, sqrt(max((1 + highest) * (1 + highest) - r * r, 0.0))), body = float3(0);
        bool hit = false;
        float height = 0;
        for (int i = 0; i < 32; i++) {
            float from_center = length(p);
            body = around_y(around_x(p / from_center, -tilt), -angle);
            height = ground(body);
            float space = from_center - 1 - clamp(height * 0.16, 0.0, highest);
            closest = min(closest, space);
            if (space < 0.0015) { hit = true; break; }
            p.z -= max(space * 0.8, 0.0015);
            if (p.z < -0.3) break;
        }
        if (hit) {
            float3 ball = normalize(p);
            bool sea = height < 0;
            // Slope of the ground from two short steps sideways.
            float3 side = normalize(cross(body, float3(0.31, 0.95, 0.12))), other = cross(body, side);
            float2 slope = float2(0);
            if (!sea) {
                slope = float2(ground(normalize(body + side * 0.006)) - height,
                               ground(normalize(body + other * 0.006)) - height) / 0.006;
            }
            float3 normal = normalize(body - (side * slope.x + other * slope.y) * 0.30);
            normal = around_x(around_y(normal, angle), tilt);
            float lit = dot(normal, light), day_side = dot(ball, light);
            float shine = saturate(lit) * smoothstep(-0.12, 0.12, day_side);
            // Shadow of the ring.
            float reach = -dot(p, up) / dot(light, up);
            if (reach > 0) shine *= 1 - 0.85 * ring_density(length(p + light * reach));
            float white = sea ? 0.30 : mix(0.62, 0.98, smoothstep(0.02, 0.24, height));
            white = max(white, smoothstep(0.80, 0.90, abs(body.y) + height * 0.25) * 1.05);
            // Surf along the coasts.
            white = max(white, 0.95 * (1 - smoothstep(0.0, 0.010, abs(height + 0.006))));
            value = pow(saturate(white * shine * 1.25), 0.85);
            if (sea) value += 0.85 * pow(saturate(reflect(-light, ball).z), 26.0);
            float2 own = cube_cell(body, radius, sqrt(saturate(1 - min(r, 1.0) * min(r, 1.0))));
            // Towns at night.
            if (!sea && height < 0.10 && day_side < -0.06) {
                float busy = smoothstep(0.52, 0.66, noise(body * 7 + 2));
                if (hash(float3(own, 7)) < busy * 0.16) value = 1;
            }
            if (pinned) cell = own;
            is_sky = false;
            depth = p.z;
        }
    }
    // A line around the globe, so that its dark side stands out from the night and its bright one from paper.
    if (is_sky && closest < 2.2 / radius) value = 1;

    // The ring, a flat disc through the middle of the globe.
    if (abs(up.z) > 0.01) {
        float3 p = float3(q, -dot(q, up.xy) / up.z);
        float far = length(p), dense = ring_density(far);
        if (p.z > depth && dense > 0.10) {
            float along = dot(p, light);
            float shadow = along < 0 ? smoothstep(0.985, 1.015, sqrt(max(far * far - along * along, 0.0))) : 1;
            value = dense * dense * 1.15 * shadow + 0.02;
            // On the screen only its height shrinks, so the cells are stretched by that much.
            float3 across = cross(float3(1, 0, 0), up);
            if (pinned) {
                float grow = exp2(clamp(floor(log2(1 / max(abs(up.z), 0.05)) + 0.5), 0.0, 4.0));
                cell = floor(float2(p.x, dot(p, across) / grow) * radius / 2);
            }
            is_sky = false;
            depth = p.z;
        }
    }

    // The moon, with its same side always inwards.
    float3 orbit = around_x(around_y(float3(0, 0, 2.42), turn.z), tilt * 0.6) + float3(0, 0.62 * sin(turn.z), 0);
    float moon_size = 0.17;
    float2 m = (q - orbit.xy) / moon_size;
    float rm = length(m);
    if (rm < 1 + 1.6 / (radius * moon_size)) {
        float3 n = float3(m, sqrt(max(1 - rm * rm, 0.0)));
        if (orbit.z + n.z * moon_size > depth) {
            if (rm < 1) {
                float3 body = around_y(n, -turn.z);
                float height = craters(body);
                float3 side = normalize(cross(body, float3(0.2, 0.9, 0.3))), other = cross(body, side);
                float2 slope = float2(craters(normalize(body + side * 0.03)), craters(normalize(body + other * 0.03))) - height;
                float3 normal = around_y(normalize(body - (side * slope.x + other * slope.y) * 2.2), turn.z);
                value = pow(saturate(dot(normal, light) * smoothstep(-0.05, 0.2, dot(n, light))) * 0.95, 0.8);
                if (pinned) cell = cube_cell(body, radius * moon_size, n.z);
                is_sky = false;
            } else { value = 1; is_sky = true; }
        }
    }

    bool bright = value > threshold(cell);
    return half4(half3(bright != (is_sky && day) ? 1 : 0), 1);
}
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shaders_compile() {
        assert_eq!(programs().err(), None);
    }

    #[test]
    fn blue_noise_holds_every_rank_and_spreads_them() {
        let side = 32;
        let ranks = blue_noise(side);
        let mut sorted = ranks.clone();
        sorted.sort();
        assert!(sorted.into_iter().eq(0..side * side));
        // An eighth of the cells: no two of them touch side by side.
        let is_on = |cell: usize| ranks[cell] < side * side / 8;
        assert!((0..side * side).all(|cell| {
            let right = cell / side * side + (cell + 1) % side;
            !is_on(cell) || !(is_on(right) || is_on((cell + side) % (side * side)))
        }));
    }

    #[test]
    fn the_globe_spins_the_same_at_any_frame_rate() {
        let mut slow = GlobeSpin {
            angle: 0.6,
            tilt: 0.36,
            angle_speed: 4.0,
            tilt_speed: 0.3,
        };
        let mut fast = slow;
        (0..30).for_each(|_| slow.advance(1.0 / 30.0, 0.1));
        (0..120).for_each(|_| fast.advance(1.0 / 120.0, 0.1));
        assert!((slow.angle - fast.angle).abs() < 0.001 && (slow.tilt - fast.tilt).abs() < 0.001);
        slow.turn(0.0, 9.0);
        assert_eq!(slow.tilt, MOST_TILT);
    }
}

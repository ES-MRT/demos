//! Ink in water: a velocity field that is kept free of sources and sinks, and a pigment field that it carries.
//! Lengths are in stage heights, so the flow looks the same at every size and resolution.

use bk::canvas::{CanvasContext, Drawing};
use bk::shader::{ShaderFunction, Texture};
use std::f32::consts::TAU;
use std::hash::{BuildHasher, Hasher, RandomState};

use skia_safe::{
    BlendMode, Canvas as SkCanvas, Color, ColorType, FilterMode, Paint, Point, TileMode,
    image_filters,
};

/// A brush mark along a line: it drags the water towards `velocity` and leaves pigment.
struct Splat {
    from: Point,
    to: Point,
    velocity: Point,
    radius: f32,
    /// How much of the water's own motion the mark replaces, 0 to 1.
    grip: f32,
    /// The colour times the amount, and the amount.
    pigment: [f32; 4],
}

type Ink = [f32; 3];

pub struct FluidInkScene {
    /// Linear RGB of the inks in use.
    pub inks: [Ink; 3],
    /// 0 to 1.
    pub swirl: f32,
    pub is_dark: bool,
    pub draws_by_itself: bool,
    programs: Option<Programs>,
    fields: Option<Fields>,
    pending: Vec<Splat>,
    time: f32,
    aspect: f32,
    is_warm: bool,
}

struct Programs {
    resize: ShaderFunction,
    splat: ShaderFunction,
    find_curl: ShaderFunction,
    confine: ShaderFunction,
    find_divergence: ShaderFunction,
    relax: ShaderFunction,
    project: ShaderFunction,
    advect: ShaderFunction,
    paper: ShaderFunction,
    glow: ShaderFunction,
}

struct Fields {
    velocity: Texture,
    pressure: Texture,
    curl: Texture,
    divergence: Texture,
    pigment: Texture,
    small: Texture,
    glow: Texture,
    halo: Texture,
}

const GRID_HEIGHT: i32 = 192;
const PIGMENT_HEIGHT: i32 = 960;
const PRESSURE_PASSES: usize = 24;
/// As many marks as the shader's arrays hold.
const MOST_SPLATS: usize = 64;

/// A new number from 0 to 1.
fn random() -> f32 {
    (RandomState::new().build_hasher().finish() >> 40) as f32 / (1 << 24) as f32
}

fn pigment([red, green, blue]: Ink, amount: f32) -> [f32; 4] {
    [red, green, blue, 1.0].map(|part| part * amount)
}

/// Where brush `index` is at `time`: slow curves that never repeat in step.
fn idle_point(index: usize, time: f32, aspect: f32) -> Point {
    let phase = index as f32 * 2.4;
    Point::new(
        (0.5 + 0.30 * (time * 0.59 + phase).sin() + 0.13 * (time * 1.51 + phase * 2.0).sin())
            * aspect,
        0.5 + 0.27 * (time * 0.73 + phase * 1.7).sin() + 0.13 * (time * 1.37 + phase).cos(),
    )
}

impl FluidInkScene {
    pub fn new() -> Self {
        Self {
            inks: [[0.0, 0.4, 0.8]; 3],
            swirl: 0.5,
            is_dark: false,
            draws_by_itself: true,
            programs: Programs::new()
                .inspect_err(|error| eprintln!("{error}"))
                .ok(),
            fields: None,
            pending: Vec::new(),
            time: 0.0,
            aspect: 1.0,
            is_warm: false,
        }
    }

    /// Moves the brush. Points are in stage heights, from the top left corner.
    pub fn stroke(&mut self, from: Point, to: Point, seconds: f32, amount: f32) {
        let velocity = (to - from) * (1.0 / seconds.max(1.0 / 240.0));
        let speed = velocity.length();
        self.pending.push(Splat {
            from,
            to,
            velocity: velocity * (4.0 / speed.max(4.0)),
            radius: 0.035,
            grip: 0.5,
            pigment: pigment(self.ink(self.time * 0.35), amount),
        });
    }

    /// Three jets out of one point: each rolls up into a pair of whirls.
    pub fn drop_ink(&mut self) {
        let point = Point::new((0.2 + 0.6 * random()) * self.aspect, 0.25 + 0.5 * random());
        let color = self.ink(random() * self.inks.len() as f32);
        let start = random() * TAU;
        for jet in 0..3 {
            let angle = start + jet as f32 * TAU / 3.0 + 0.7 * random() - 0.35;
            let way = Point::new(angle.cos(), angle.sin());
            self.pending.push(Splat {
                from: point + way * 0.02,
                to: point + way * 0.07,
                velocity: way * (1.0 + 0.8 * random()),
                radius: 0.032,
                grip: 1.0,
                pigment: pigment(color, 0.9),
            });
        }
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.fields = None;
    }

    fn ink(&self, position: f32) -> Ink {
        self.inks[position as usize % self.inks.len()]
    }

    fn idle_splats(&self, delta: f32) -> impl Iterator<Item = Splat> {
        (0..4).map(move |index| {
            let from = idle_point(index, self.time - delta, self.aspect);
            let to = idle_point(index, self.time, self.aspect);
            // Each brush lifts now and then, so the marks begin and end.
            let press = (self.time * 0.83 + index as f32 * 2.1).sin().max(0.0);
            Splat {
                from,
                to,
                velocity: (to - from) * (3.0 / delta),
                radius: 0.011 + 0.013 * press,
                grip: 0.5 * press,
                pigment: pigment(
                    self.ink(self.time * 0.16 + index as f32),
                    6.0 * press * delta,
                ),
            }
        })
    }

    fn advance(&mut self, delta: f32) {
        self.time += delta;
        let mut splats = std::mem::take(&mut self.pending);
        if self.draws_by_itself {
            splats.extend(self.idle_splats(delta));
        }
        splats.truncate(MOST_SPLATS);
        if let (Some(programs), Some(fields)) = (&self.programs, &mut self.fields) {
            fields.advance(programs, &splats, self.aspect, self.swirl * 24.0, delta);
        }
    }
}

impl Drawing for FluidInkScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        if context.height <= 0.0 {
            return;
        }
        self.aspect = context.width / context.height;
        if let Some(programs) = &self.programs {
            self.fields =
                Fields::fitting(self.fields.take(), programs, context.canvas, self.aspect);
        }
        if !self.is_warm {
            // The first frame shows a stage that has been drawn on for some seconds.
            self.is_warm = true;
            let was_drawing = std::mem::replace(&mut self.draws_by_itself, true);
            for step in 0..260 {
                if step % 80 == 20 {
                    self.drop_ink();
                }
                self.advance(1.0 / 45.0);
            }
            self.draws_by_itself = was_drawing;
        } else if delta > 0.0 {
            self.advance(delta);
        }
        let (Some(programs), Some(fields)) = (&self.programs, &mut self.fields) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_shader(fields.picture(programs, self.is_dark, context));
        context.canvas.draw_paint(&paint);
    }
}

impl Fields {
    /// The fields get a new size only when the shape of the stage has changed by a noticeable amount.
    fn fitting(
        old: Option<Self>,
        programs: &Programs,
        canvas: &SkCanvas,
        aspect: f32,
    ) -> Option<Self> {
        let columns = ((aspect * 12.0).round() as i32).clamp(4, 40);
        let (grid, width) = (columns * GRID_HEIGHT / 12, columns * PIGMENT_HEIGHT / 12);
        if old.as_ref().is_some_and(|old| old.velocity.width == grid) {
            return old;
        }
        let texture = |width, height| Texture::new(canvas, width, height, ColorType::RGBAF16);
        let mut new = Self {
            velocity: texture(grid, GRID_HEIGHT)?,
            pressure: texture(grid, GRID_HEIGHT)?,
            curl: texture(grid, GRID_HEIGHT)?,
            divergence: texture(grid, GRID_HEIGHT)?,
            pigment: texture(width, PIGMENT_HEIGHT)?,
            small: texture(width / 5, PIGMENT_HEIGHT / 5)?,
            glow: texture(width / 5, PIGMENT_HEIGHT / 5)?,
            halo: texture(width / 5, PIGMENT_HEIGHT / 5)?,
        };
        if let Some(mut old) = old {
            programs.resize(&mut old.velocity, &mut new.velocity);
            programs.resize(&mut old.pressure, &mut new.pressure);
            programs.resize(&mut old.pigment, &mut new.pigment);
        }
        Some(new)
    }

    fn advance(
        &mut self,
        programs: &Programs,
        splats: &[Splat],
        aspect: f32,
        swirl: f32,
        delta: f32,
    ) {
        let Self {
            velocity,
            pressure,
            curl,
            divergence,
            pigment,
            ..
        } = self;
        let grid = size(velocity);
        if !splats.is_empty() {
            for (field, is_pigment) in [(&mut *velocity, 0.0), (&mut *pigment, 1.0)] {
                programs.splat(field, splats, aspect, is_pigment);
            }
        }
        run(
            &programs.find_curl,
            &[("size", &grid)],
            &mut [velocity],
            curl,
        );
        let push = [("size", &grid[..]), ("push", &[swirl * delta])];
        update(&programs.confine, &push, velocity, &mut [curl]);
        run(
            &programs.find_divergence,
            &[("size", &grid)],
            &mut [velocity],
            divergence,
        );
        for _ in 0..PRESSURE_PASSES {
            update(&programs.relax, &[], pressure, &mut [divergence]);
        }
        update(&programs.project, &[], velocity, &mut [pressure]);
        let travel = [delta / aspect, delta];
        let advect = |fade: f32, field: [f32; 2], children: &[_]| {
            programs.advect.shader(
                &[
                    ("grid", &grid),
                    ("size", &field),
                    ("travel", &travel),
                    ("kept", &[(-fade * delta).exp()]),
                ],
                children,
            )
        };
        if let Some(flow) = velocity.sampler(FilterMode::Linear) {
            velocity.pass(advect(0.35, grid, &[flow.clone(), flow]));
        }
        let (flow, ink) = (
            velocity.sampler(FilterMode::Linear),
            pigment.sampler(FilterMode::Linear),
        );
        if let (Some(flow), Some(ink)) = (flow, ink) {
            pigment.pass(advect(0.16, size(pigment), &[flow, ink]));
        }
    }

    fn picture(
        &mut self,
        programs: &Programs,
        is_dark: bool,
        context: &CanvasContext,
    ) -> Option<skia_safe::Shader> {
        let stage = [context.width, context.height];
        let field = size(&self.pigment);
        let scale = [context.scale];
        let ink = self.pigment.sampler(FilterMode::Linear)?;
        let uniforms = [("stage", &stage[..]), ("size", &field), ("scale", &scale)];
        if !is_dark {
            return programs.paper.shader(&uniforms, &[ink]);
        }
        // Light that spills over: two blurs of a small copy, one tight and one wide.
        programs.resize(&mut self.pigment, &mut self.small);
        let small = self.small.image();
        for (target, sigma) in [(&mut self.glow, 3.0), (&mut self.halo, 14.0)] {
            target.draw(|canvas| {
                canvas.clear(Color::TRANSPARENT);
                let mut paint = Paint::default();
                paint
                    .set_blend_mode(BlendMode::Src)
                    .set_image_filter(image_filters::blur(
                        (sigma, sigma),
                        TileMode::Decal,
                        None,
                        None,
                    ));
                canvas.draw_image(&small, (0, 0), Some(&paint));
            });
        }
        let glow = self.glow.sampler(FilterMode::Linear)?;
        let halo = self.halo.sampler(FilterMode::Linear)?;
        programs.glow.shader(&uniforms, &[ink, glow, halo])
    }
}

fn size(texture: &Texture) -> [f32; 2] {
    [texture.width as f32, texture.height as f32]
}

/// Writes `target` from `sources`.
fn run(
    program: &ShaderFunction,
    uniforms: &[(&str, &[f32])],
    sources: &mut [&mut Texture],
    target: &mut Texture,
) {
    let children: Option<Vec<_>> = (sources.iter_mut())
        .map(|source| source.sampler(FilterMode::Linear))
        .collect();
    target.pass(children.and_then(|children| program.shader(uniforms, &children)));
}

/// Writes `field` from itself and `others`.
fn update(
    program: &ShaderFunction,
    uniforms: &[(&str, &[f32])],
    field: &mut Texture,
    others: &mut [&mut Texture],
) {
    let children: Option<Vec<_>> = std::iter::once(field.sampler(FilterMode::Linear))
        .chain((others.iter_mut()).map(|other| other.sampler(FilterMode::Linear)))
        .collect();
    field.pass(children.and_then(|children| program.shader(uniforms, &children)));
}

impl Programs {
    fn new() -> Result<Self, String> {
        let picture = |source| ShaderFunction::new(&format!("{PICTURE}{source}"));
        Ok(Self {
            resize: ShaderFunction::new(RESIZE)?,
            splat: ShaderFunction::new(SPLAT)?,
            find_curl: ShaderFunction::new(FIND_CURL)?,
            confine: ShaderFunction::new(CONFINE)?,
            find_divergence: ShaderFunction::new(FIND_DIVERGENCE)?,
            relax: ShaderFunction::new(RELAX)?,
            project: ShaderFunction::new(PROJECT)?,
            advect: ShaderFunction::new(ADVECT)?,
            paper: picture(PAPER)?,
            glow: picture(GLOW)?,
        })
    }

    fn resize(&self, from: &mut Texture, to: &mut Texture) {
        let (from_size, to_size) = (size(from), size(to));
        let ratio = [from_size[0] / to_size[0], from_size[1] / to_size[1]];
        run(&self.resize, &[("ratio", &ratio)], &mut [from], to);
    }

    fn splat(&self, field: &mut Texture, splats: &[Splat], aspect: f32, is_pigment: f32) {
        let mut lines = [0.0; 4 * MOST_SPLATS];
        let mut drags = lines;
        let mut pigments = lines;
        for (index, splat) in splats.iter().enumerate() {
            let place = 4 * index..4 * index + 4;
            let Splat {
                from, to, velocity, ..
            } = splat;
            lines[place.clone()].copy_from_slice(&[from.x, from.y, to.x, to.y]);
            drags[place.clone()].copy_from_slice(&[
                velocity.x,
                velocity.y,
                splat.radius,
                splat.grip,
            ]);
            pigments[place].copy_from_slice(&splat.pigment);
        }
        let [width, height] = size(field);
        let uniforms = [
            ("texel", &[aspect / width, 1.0 / height][..]),
            ("count", &[splats.len() as f32]),
            ("is_pigment", &[is_pigment]),
            ("lines", &lines),
            ("drags", &drags),
            ("pigments", &pigments),
        ];
        update(&self.splat, &uniforms, field, &mut []);
    }
}

// Off the edge the last cell counts again: the samplers clamp.

const RESIZE: &str = "
uniform shader source; uniform float2 ratio;
half4 main(float2 p) { return source.eval(p * ratio); }
";

/// Brush marks. The water inside one is dragged along; pigment is added.
const SPLAT: &str = "
uniform shader source;
uniform float2 texel; uniform float count; uniform float is_pigment;
uniform float4 lines[64]; uniform float4 drags[64]; uniform float4 pigments[64];
half4 main(float2 p) {
    float2 here = p * texel;
    float4 value = source.eval(p);
    for (int i = 0; i < 64; i++) {
        if (float(i) >= count) break;
        float2 along = lines[i].zw - lines[i].xy;
        float t = saturate(dot(here - lines[i].xy, along) / max(dot(along, along), 1e-9));
        float2 away = (here - lines[i].xy - along * t) / drags[i].z;
        float weight = exp(-dot(away, away));
        if (is_pigment > 0) value += pigments[i] * weight;
        else value.xy = mix(value.xy, drags[i].xy, weight * drags[i].w);
    }
    return half4(value);
}
";

/// How fast the water turns at each cell.
const FIND_CURL: &str = "
uniform shader velocity; uniform float2 size;
half4 main(float2 p) {
    float turn = velocity.eval(p + float2(1, 0)).y - velocity.eval(p - float2(1, 0)).y
               - velocity.eval(p + float2(0, 1)).x + velocity.eval(p - float2(0, 1)).x;
    return half4(turn * 0.5 * size.y, 0, 0, 1);
}
";

/// The coarse grid damps small whirls. This finds their centres and spins them up again.
const CONFINE: &str = "
uniform shader velocity; uniform shader curl;
uniform float2 size; uniform float push;
half4 main(float2 p) {
    float2 uphill = float2(
        abs(float(curl.eval(p + float2(1, 0)).x)) - abs(float(curl.eval(p - float2(1, 0)).x)),
        abs(float(curl.eval(p + float2(0, 1)).x)) - abs(float(curl.eval(p - float2(0, 1)).x)));
    uphill /= length(uphill) + 1e-3;
    float2 force = float2(uphill.y, -uphill.x) * curl.eval(p).x * push / size.y;
    return half4(clamp(velocity.eval(p).xy + force, -6.0, 6.0), 0, 1);
}
";

/// How much water each cell gains or loses. The walls push back what runs into them.
const FIND_DIVERGENCE: &str = "
uniform shader velocity; uniform float2 size;
half4 main(float2 p) {
    float2 own = velocity.eval(p).xy;
    float left = p.x < 1 ? -own.x : velocity.eval(p - float2(1, 0)).x;
    float right = p.x > size.x - 1 ? -own.x : velocity.eval(p + float2(1, 0)).x;
    float up = p.y < 1 ? -own.y : velocity.eval(p - float2(0, 1)).y;
    float down = p.y > size.y - 1 ? -own.y : velocity.eval(p + float2(0, 1)).y;
    return half4((right - left + down - up) * 0.5, 0, 0, 1);
}
";

/// One Jacobi pass: every cell moves to the pressure that its neighbours ask for.
const RELAX: &str = "
uniform shader pressure; uniform shader divergence;
half4 main(float2 p) {
    float around = pressure.eval(p - float2(1, 0)).x + pressure.eval(p + float2(1, 0)).x
                 + pressure.eval(p - float2(0, 1)).x + pressure.eval(p + float2(0, 1)).x;
    return half4((around - divergence.eval(p).x) * 0.25, 0, 0, 1);
}
";

/// Water runs from high to low pressure; what is left neither piles up nor thins out.
const PROJECT: &str = "
uniform shader velocity; uniform shader pressure;
half4 main(float2 p) {
    float2 slope = float2(pressure.eval(p + float2(1, 0)).x - pressure.eval(p - float2(1, 0)).x,
                          pressure.eval(p + float2(0, 1)).x - pressure.eval(p - float2(0, 1)).x);
    return half4(velocity.eval(p).xy - slope * 0.5, 0, 1);
}
";

/// Looks back along the flow and fetches what was there.
const ADVECT: &str = "
uniform shader velocity; uniform shader source;
uniform float2 grid; uniform float2 size; uniform float2 travel; uniform float kept;
half4 main(float2 p) {
    float2 uv = p / size;
    float2 half_way = uv - velocity.eval(uv * grid).xy * travel * 0.5;
    float2 back = uv - velocity.eval(half_way * grid).xy * travel;
    return half4(source.eval(back * size) * kept);
}
";

const PICTURE: &str = "
uniform shader pigment;
uniform float2 stage; uniform float2 size; uniform float scale;
float grain(float2 p) { return fract(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453); }
float film(float2 p) { return (grain(floor(p * scale) + 0.5) - 0.5) / 200; }
float edge(float2 uv) { float2 centred = (uv - 0.5) * 2; return dot(centred, centred); }
float2 find_slope(float2 at) {
    return float2(pigment.eval(at + float2(1, 0)).a - pigment.eval(at - float2(1, 0)).a,
                  pigment.eval(at + float2(0, 1)).a - pigment.eval(at - float2(0, 1)).a);
}
";

/// Pigment takes away the light that it does not have the colour of (Beer and Lambert).
const PAPER: &str = "
float cloud(float2 p) {
    float2 i = floor(p), f = fract(p);
    f = f * f * (3 - 2 * f);
    return mix(mix(grain(i), grain(i + float2(1, 0)), f.x),
               mix(grain(i + float2(0, 1)), grain(i + float2(1, 1)), f.x), f.y);
}
half4 main(float2 p) {
    float2 uv = p / stage;
    float4 here = pigment.eval(uv * size);
    float2 place = p / stage.y;
    float fibre = cloud(place * 210) * 0.6 + cloud(place * float2(60, 420)) * 0.4;
    float3 paper = float3(0.972, 0.958, 0.925) - 0.022 * edge(uv) - 0.022 * fibre;
    float3 taken = max(here.a - here.rgb, 0.0);
    // Ink gathers where it ends, which draws a fine line round every shape.
    float rim = 1 + min(length(find_slope(uv * size)) * 3.0, 0.4);
    float3 color = paper * exp(-taken * 1.15 * rim * (0.92 + 0.16 * fibre));
    return half4(color + film(p), 1);
}
";

/// Dye that gives off light: colours add up, and a lot of it burns towards white.
const GLOW: &str = "
uniform shader glow; uniform shader halo;
half4 main(float2 p) {
    float2 uv = p / stage;
    float4 here = pigment.eval(uv * size);
    float3 dye = here.rgb * here.rgb / max(here.a, 1e-3) * (0.5 + min(here.a, 2.0));
    dye *= 1 + clamp(dot(find_slope(uv * size), float2(-0.6, -1.0)), -0.25, 0.4);
    float3 spill = glow.eval(uv * size / 5).rgb * 0.18 + halo.eval(uv * size / 5).rgb * 0.28;
    float3 base = mix(float3(0.006, 0.008, 0.022), float3(0.001, 0.001, 0.005), saturate(edge(uv) * 0.6));
    float3 light = base + dye * 1.15 + spill * spill * 2.2;
    float peak = max(light.r, max(light.g, light.b));
    light = mix(light, float3(peak), smoothstep(1.5, 7.0, peak) * 0.6);
    return half4(pow(1 - exp(-light * 1.35), float3(1 / 2.2)) + film(p), 1);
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
    fn idle_brushes_stay_on_the_stage() {
        for step in 0..2000 {
            for index in 0..4 {
                let point = idle_point(index, step as f32 / 10.0, 1.6);
                assert!((0.0..=1.6).contains(&point.x) && (0.0..=1.0).contains(&point.y));
            }
        }
    }
}

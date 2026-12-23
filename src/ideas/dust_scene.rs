//! Pictures on their way to dust, or back. The grains have no memory: where each one is follows from the time alone, so
//! running the clock backwards puts a picture together again.

use std::ops::Range;
use std::thread;

use bk::canvas::CanvasContext;
use skia_safe::image::CachingHint;
use skia_safe::{AlphaType, ColorType, Data, Image, ImageInfo, Point, Rect, images};

use crate::gpu::Drawing;

/// The last grain leaves after `SWEEP` seconds and lives for `LIFE` seconds at most.
const SWEEP: f32 = 1.15;
const LIFE: f32 = 2.1;
const DURATION: f32 = SWEEP + LIFE;
/// A larger picture gets coarser grains instead of more.
const MOST_GRAINS: f32 = 250_000.0;

type Pixel = [u8; 4];

struct Cloud {
    id: usize,
    /// In points, from the top left corner of the stage.
    at: Point,
    /// 1 blows to the right, -1 to the left.
    wind: f32,
    picture: Picture,
    grains: Vec<Grain>,
    time: f32,
    is_returning: bool,
}

struct Picture {
    width: usize,
    height: usize,
    /// Pixels along the side of a grain.
    cell: usize,
    scale: f32,
    pixels: Vec<Pixel>,
}

/// What is the same for a grain all the way.
struct Grain {
    /// Its corner in the picture, in pixels.
    corner: (u16, u16),
    /// Its luck.
    a: f32,
    b: f32,
    c: f32,
    leaves: f32,
    life: f32,
}

/// A grain in one frame, in pixels of the stage.
struct Speck {
    corner: (u16, u16),
    at: Point,
    size: f32,
    alpha: f32,
    /// 0 is a square of the picture at rest, 1 a round grain in the air.
    flight: f32,
}

fn chance(n: u32) -> f32 {
    let n = (n ^ 61) ^ (n >> 16);
    let n = n.wrapping_mul(9);
    let n = (n ^ (n >> 4)).wrapping_mul(0x27d4_eb2d);
    (n ^ (n >> 15)) as f32 / 4_294_967_296.0
}

fn smoothstep(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(from: f32, to: f32, at: f32) -> f32 {
    from + (to - from) * at
}

/// Smooth noise from 0 to 1, and how it climbs to the right and down.
fn noise(x: f32, y: f32) -> (f32, Point) {
    let (left, top) = (x.floor(), y.floor());
    let (x, y) = (x - left, y - top);
    let knot = |right: i32, down: i32| {
        let across = (left as i32 + right) as u32;
        let along = (top as i32 + down) as u32;
        chance(across.wrapping_mul(73_856_093) ^ along.wrapping_mul(19_349_663))
    };
    let (tl, tr, bl, br) = (knot(0, 0), knot(1, 0), knot(0, 1), knot(1, 1));
    let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let slope = |t: f32| 30.0 * t * t * (t - 1.0) * (t - 1.0);
    let (across, down) = (ease(x), ease(y));
    let (over, under) = (mix(tl, tr, across), mix(bl, br, across));
    let climb = Point::new(
        slope(x) * mix(tr - tl, br - bl, down),
        slope(y) * (under - over),
    );
    (mix(over, under, down), climb)
}

/// The curl of the noise: air that turns, but gathers nowhere.
fn breeze(at: Point) -> Point {
    let (_, climb) = noise(at.x, at.y);
    Point::new(climb.y, -climb.x)
}

impl Picture {
    fn new(image: &Image, scale: f32) -> Option<Self> {
        let (width, height) = (image.width() as usize, image.height() as usize);
        let info = ImageInfo::new(
            (image.width(), image.height()),
            ColorType::RGBA8888,
            AlphaType::Premul,
            None,
        );
        let mut pixels = vec![[0u8; 4]; width * height];
        let is_read = image.read_pixels(
            &info,
            pixels.as_flattened_mut(),
            width * 4,
            (0, 0),
            CachingHint::Disallow,
        );
        let cell = ((width * height) as f32 / MOST_GRAINS)
            .sqrt()
            .ceil()
            .max(1.0);
        (is_read && width > 0 && height > 0).then_some(Self {
            width,
            height,
            cell: cell as usize,
            scale,
            pixels,
        })
    }

    fn pixel(&self, x: usize, y: usize) -> Pixel {
        self.pixels[y.min(self.height - 1) * self.width + x.min(self.width - 1)]
    }

    fn grains(&self, id: usize, wind: f32) -> Vec<Grain> {
        let columns = self.width.div_ceil(self.cell);
        let seed = id as f32;
        let count = columns * self.height.div_ceil(self.cell);
        let grain = |index: usize| {
            let place = (index % columns, index / columns);
            let corner = (place.0 * self.cell, place.1 * self.cell);
            let middle = (corner.0 + self.cell / 2, corner.1 + self.cell / 2);
            if self.cell < 2 && self.pixel(middle.0, middle.1)[3] == 0 {
                return None;
            }
            let corner = (corner.0 as u16, corner.1 as u16);
            let home = self.home(corner);
            let key = (index as u32 * 7).wrapping_add(id as u32 * 1013);
            let [a, b, c] = [chance(key), chance(key + 1), chance(key + 2)];
            // The end that the wind blows towards goes first, along a ragged edge with strays ahead of it.
            let along = place.0 as f32 / columns as f32;
            let along = if wind > 0.0 { 1.0 - along } else { along };
            let rough = |wide: f32, shift: f32| {
                noise(home.x / wide + shift + seed, home.y / wide + shift + seed).0
            };
            let ragged = 0.65 * rough(26.0, 0.0) + 0.35 * rough(9.0, 0.0);
            let leaves = (0.58 * along + 0.27 * ragged + 0.15 * a * a).clamp(0.0, 1.0);
            Some(Grain {
                corner,
                a,
                b,
                c,
                leaves: SWEEP * leaves,
                life: 0.75 + 0.75 * rough(17.0, 40.0) + 0.6 * b * b,
            })
        };
        (0..count).filter_map(grain).collect()
    }

    /// The middle of a grain at rest, in points: everything about the flight is, so it looks the same on every display.
    fn home(&self, corner: (u16, u16)) -> Point {
        let middle = |corner: u16| (f32::from(corner) + self.cell as f32 * 0.5) / self.scale;
        Point::new(middle(corner.0), middle(corner.1))
    }
}

impl Cloud {
    fn is_done(&self) -> bool {
        match self.is_returning {
            true => self.time <= 0.0,
            false => self.time >= DURATION,
        }
    }

    /// Coming back is quicker: the user is waiting for the message.
    fn advance(&mut self, delta: f32) {
        let pace = if self.is_returning { -2.2 } else { 1.0 };
        self.time = (self.time + pace * delta).clamp(0.0, DURATION);
    }

    /// Where a grain is now; `None` once it has worn off.
    fn speck(&self, grain: &Grain) -> Option<Speck> {
        let Grain { a, b, c, .. } = *grain;
        let (wind, seed) = (self.wind, self.id as f32);
        let (scale, cell) = (self.picture.scale, self.picture.cell as f32);
        let age = self.time - grain.leaves;
        let progress = (age / grain.life).clamp(0.0, 1.0);
        let t = age.max(0.0);
        let home = self.picture.home(grain.corner);
        let flight = smoothstep(0.0, 0.12, t);
        // At rest a grain is exactly its square of the picture. In the air it has its own size and wears off.
        let flying = f32::max(scale * (0.85 + 1.4 * b * b * b), 1.0) * (1.0 - 0.6 * progress);
        let size = mix(cell, flying, flight);
        // Below one pixel a grain gets fainter instead of smaller.
        let alpha = (1.0 - smoothstep(0.55, 1.0, progress)) * (size * size).min(1.0);
        if alpha <= 0.0 {
            return None;
        }
        // Walk the path in a few steps: the grain picks up the wind and is turned by the air it passes.
        let mut path = home;
        if t > 0.0 {
            const STEPS: usize = 9;
            let delta = t / STEPS as f32;
            for step in 0..STEPS {
                let now = (step as f32 + 0.5) * delta;
                let push = smoothstep(0.0, 0.9, now);
                let drift = Point::new(-wind * now * 0.5 + seed, now * 0.25 + seed);
                let ahead = Point::new(now * 0.4, now * 0.4);
                let air = breeze(path * (1.0 / 62.0) + drift) * 62.0
                    + breeze(path * (1.0 / 21.0) + ahead) * 16.0;
                let blown = Point::new(
                    wind * (30.0 + 105.0 * push * (0.6 + 0.8 * c)),
                    -44.0 * push * (0.4 + c),
                );
                path += (blown + air * (0.35 + 1.25 * push)) * delta;
            }
            let turn = a * std::f32::consts::TAU;
            path += Point::new(turn.cos(), turn.sin()) * (7.0 * c * t.min(1.0));
        }
        let origin = Point::new((self.at.x * scale).round(), (self.at.y * scale).round());
        Some(Speck {
            corner: grain.corner,
            at: path * scale + origin,
            size: size.max(1.0),
            alpha,
            flight,
        })
    }
}

/// The pixels whose middle lies in a square of `size` around `at`.
fn covered(at: f32, size: f32, limit: i32) -> Range<i32> {
    let edge = |place: f32| (place - 0.5).ceil() as i32;
    edge(at - size / 2.0).max(0)..edge(at + size / 2.0).min(limit)
}

impl Speck {
    /// Lays the grain over rows `rows` of a picture that begins at `left` and is `width` pixels wide.
    fn draw(
        &self,
        picture: &Picture,
        pixels: &mut [Pixel],
        left: i32,
        width: i32,
        rows: Range<i32>,
    ) {
        let cell = picture.cell as f32;
        let spot = |pixel: i32, at: f32| (pixel as f32 + 0.5 - at) / self.size + 0.5;
        let texel = |corner: u16, spot: f32| usize::from(corner) + (spot * cell) as usize;
        let across = covered(self.at.x, self.size, left + width);
        for y in covered(self.at.y, self.size, rows.end) {
            if y < rows.start {
                continue;
            }
            let down = spot(y, self.at.y);
            let row = ((y - rows.start) * width - left) as isize;
            for x in across.start.max(left)..across.end {
                let along = spot(x, self.at.x);
                let color = picture.pixel(texel(self.corner.0, along), texel(self.corner.1, down));
                let mut alpha = self.alpha;
                if self.size > 1.5 {
                    let away = ((along - 0.5).powi(2) + (down - 0.5).powi(2)).sqrt();
                    alpha *= mix(1.0, 1.0 - smoothstep(0.35, 0.5, away), self.flight);
                }
                let under = &mut pixels[(row + x as isize) as usize];
                let shown = 1.0 - f32::from(color[3]) / 255.0 * alpha;
                for (under, color) in under.iter_mut().zip(color) {
                    *under = (f32::from(color) * alpha + f32::from(*under) * shown + 0.5) as u8;
                }
            }
        }
    }
}

/// The dust over the list.
#[derive(Default)]
pub struct DustScene {
    clouds: Vec<Cloud>,
}

impl DustScene {
    /// Lays `image`, of `scale` pixels a point, over the stage at `at` and lets it blow away, or come back. Returns
    /// false if its pixels cannot be read; then there is no effect.
    pub fn add(
        &mut self,
        id: usize,
        image: &Image,
        scale: f32,
        at: Point,
        wind: f32,
        back: bool,
    ) -> bool {
        let Some(picture) = Picture::new(image, scale) else {
            return false;
        };
        self.clouds.retain(|cloud| cloud.id != id);
        self.clouds.push(Cloud {
            id,
            at,
            wind,
            grains: picture.grains(id, wind),
            picture,
            time: if back { DURATION } else { 0.0 },
            is_returning: back,
        });
        true
    }

    /// Turns a cloud that is still in the air around. False if there is none.
    pub fn turn(&mut self, id: usize, back: bool) -> bool {
        let cloud = self.clouds.iter_mut().find(|cloud| cloud.id == id);
        cloud.map(|cloud| cloud.is_returning = back).is_some()
    }

    /// A message on its way back lands where the list has put it by now.
    pub fn land(&mut self, id: usize, at: Point) {
        for cloud in &mut self.clouds {
            if cloud.id == id && cloud.is_returning {
                cloud.at = at;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.clouds.is_empty()
    }

    /// Takes the clouds that have come to their end, and says which of them are whole messages again. They stay on
    /// screen until this is called, so a message can take the place of its dust in the same frame.
    pub fn take_done(&mut self) -> Vec<(usize, bool)> {
        let done = self.clouds.extract_if(.., |cloud| cloud.is_done());
        done.map(|cloud| (cloud.id, cloud.is_returning)).collect()
    }

    /// The dust as a picture, and where its corner is, in pixels of a stage of this size.
    fn picture(&self, width: i32, height: i32) -> Option<(Image, Point)> {
        let workers = thread::available_parallelism()
            .map_or(1, usize::from)
            .min(6);
        let clouds: Vec<(&Picture, Vec<Speck>)> = thread::scope(|scope| {
            let clouds: Vec<_> = (self.clouds.iter())
                .map(|cloud| {
                    let share = cloud.grains.len().div_ceil(workers).max(1);
                    let parts: Vec<_> = (cloud.grains.chunks(share))
                        .map(|grains| {
                            scope.spawn(move || {
                                let specks = grains.iter().filter_map(|grain| cloud.speck(grain));
                                specks.collect::<Vec<_>>()
                            })
                        })
                        .collect();
                    (&cloud.picture, parts)
                })
                .collect();
            let joined = clouds.into_iter().map(|(picture, parts)| {
                // A thread that failed leaves its grains out.
                let specks = parts
                    .into_iter()
                    .flat_map(|part| part.join().unwrap_or_default());
                (picture, specks.collect())
            });
            joined.collect()
        });

        // Only the part of the stage that has dust.
        let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
        for speck in clouds.iter().flat_map(|(_, specks)| specks) {
            let across = covered(speck.at.x, speck.size, width);
            let down = covered(speck.at.y, speck.size, height);
            if !across.is_empty() && !down.is_empty() {
                (left, right) = (left.min(across.start), right.max(across.end));
                (top, bottom) = (top.min(down.start), bottom.max(down.end));
            }
        }
        if left >= right || top >= bottom {
            return None;
        }
        let (across, down) = (right - left, bottom - top);
        let mut pixels = vec![[0u8; 4]; (across * down) as usize];
        let rows = down / workers as i32 + 1;
        thread::scope(|scope| {
            let bands = pixels.chunks_mut((rows * across) as usize);
            for (band, pixels) in bands.enumerate() {
                let clouds = &clouds;
                let first = top + band as i32 * rows;
                let last = first + pixels.len() as i32 / across;
                scope.spawn(move || {
                    for (picture, specks) in clouds {
                        for speck in specks {
                            speck.draw(picture, pixels, left, across, first..last);
                        }
                    }
                });
            }
        });
        let info = ImageInfo::new((across, down), ColorType::RGBA8888, AlphaType::Premul, None);
        let data = Data::new_copy(pixels.as_flattened());
        let image = images::raster_from_data(&info, data, across as usize * 4)?;
        Some((image, Point::new(left as f32, top as f32)))
    }
}

impl Drawing for DustScene {
    fn draw(&mut self, context: &mut CanvasContext, delta: f32) {
        if self.clouds.is_empty() {
            return;
        }
        for cloud in &mut self.clouds {
            cloud.advance(delta);
        }
        let scale = context.scale;
        let pixels = |length: f32| (length * scale).round() as i32;
        if let Some((image, at)) = self.picture(pixels(context.width), pixels(context.height)) {
            let place = Rect::from_xywh(
                at.x / scale,
                at.y / scale,
                image.width() as f32 / scale,
                image.height() as f32 / scale,
            );
            (context.canvas).draw_image_rect(&image, None, place, &skia_safe::Paint::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::dust_bubble::{Look, MESSAGES, bubble};
    use super::*;

    const AT: Point = Point::new(20.0, 30.0);

    fn scene(id: usize, scale: f32, back: bool) -> (DustScene, Vec<Pixel>, i32) {
        let look = Look {
            room: 564.0,
            scale,
            is_dark: false,
        };
        let image = bubble(&MESSAGES[id], look).unwrap().image;
        let mut scene = DustScene::default();
        assert!(scene.add(id, &image, scale, AT, 1.0, back));
        (
            scene,
            Picture::new(&image, scale).unwrap().pixels,
            image.width(),
        )
    }

    #[test]
    fn at_rest_the_dust_is_the_picture() {
        for scale in [1.0, 2.0] {
            let (scene, pixels, width) = scene(2, scale, false);
            let (image, at) = scene.picture(2000, 2000).unwrap();
            assert_eq!((at, image.width()), (AT * scale, width));
            assert!(Picture::new(&image, scale).unwrap().pixels == pixels);
        }
    }

    #[test]
    fn a_cloud_turns_around_in_the_air_and_becomes_the_message() {
        let (mut scene, ..) = scene(0, 1.0, false);
        scene.clouds[0].advance(1.0);
        assert!(scene.take_done().is_empty());
        assert!(scene.turn(0, true) && !scene.turn(1, true));
        scene.land(0, Point::new(5.0, 6.0));
        scene.clouds[0].advance(0.5);
        assert_eq!(scene.take_done(), [(0, true)]);
        assert!(scene.is_empty());
    }

    #[test]
    fn nothing_is_left_at_the_end() {
        let (mut scene, ..) = scene(0, 1.0, false);
        scene.clouds[0].advance(DURATION);
        assert!(scene.picture(800, 600).is_none());
        assert_eq!(scene.take_done(), [(0, false)]);
    }

    #[test]
    fn dust_outside_the_stage_is_cut_off() {
        let (mut scene, ..) = scene(0, 1.0, false);
        scene.clouds[0].at = Point::new(-60.0, -10.0);
        for _ in 0..8 {
            scene.clouds[0].advance(0.3);
            if let Some((image, at)) = scene.picture(90, 40) {
                assert!(at.x >= 0.0 && at.y >= 0.0);
                assert!(at.x as i32 + image.width() <= 90 && at.y as i32 + image.height() <= 40);
            }
        }
    }

    #[test]
    #[ignore = "measures"]
    fn time_of_a_frame() {
        for scale in [1.0, 2.0] {
            let (mut scene, ..) = scene(2, scale, false);
            let mut worst = 0.0f32;
            let start = std::time::Instant::now();
            for _ in 0..195 {
                let frame = std::time::Instant::now();
                scene.clouds[0].advance(1.0 / 60.0);
                scene.picture(1540, 1336);
                worst = worst.max(frame.elapsed().as_secs_f32());
            }
            println!(
                "{scale}x: {:?} a frame, worst {worst} s",
                start.elapsed() / 195
            );
        }
    }
}

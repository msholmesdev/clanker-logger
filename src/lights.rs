//! The night's lights under a cap (D80). The engine's lights add (its rule 16):
//! two lights on one spot are twice as bright, and it has no blend that takes
//! the brighter instead. So the game puts each light down through `Lights`,
//! which knows every light already down and works out, pixel by pixel and by
//! the engine's own rules (its falloff, bands, dither and cones, all public),
//! how much each pixel already has. A light that fits under the cap everywhere
//! goes down whole. One that does not is cut into sectors, cones round its
//! middle, and each sector goes down with the longest reach and then the most
//! strength that keeps every pixel it lights at or under the cap: the most
//! light it can give. So no pixel's light, over the ambient, passes the cap,
//! and the lights drawn first keep theirs: under a lamp the lantern, drawn
//! last, gives way to it, and beside one it lights away from it and reaches
//! toward it only as far as the lamp's pool.

use std::f32::consts::PI;

use engine::prelude::*;
use engine::{BAYER, FALLOFF, LIGHT_ONE, turn_of};

/// The reaches a sector tries, as eighths of its light's radius.
pub const REACHES: u32 = 8;

/// One light to put down: what `DrawList::light` and its builder take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub at: Vec2,
    pub radius: f32,
    pub color: Color,
    pub bands: u32,
    pub dither: bool,
    /// The way it points and the half angle either side, in radians, for a
    /// beam; none lights every way.
    pub cone: Option<(f32, f32)>,
    pub tag: &'static str,
    pub id: u32,
}

impl Spec {
    /// A light every way, of `bands` bands, dithered.
    pub fn round(at: Vec2, radius: f32, color: Color, bands: u32, tag: &'static str, id: u32) -> Spec {
        Spec { at, radius, color, bands, dither: true, cone: None, tag, id }
    }

    /// This light as a beam: `direction` and `half` its half angle.
    pub fn beam(self, direction: f32, half: f32) -> Spec {
        Spec { cone: Some((direction, half)), ..self }
    }

    /// This light undithered.
    pub fn plain(self) -> Spec {
        Spec { dither: false, ..self }
    }
}

/// A cone in whole numbers, as the engine tests one: the direction's cosine
/// and sine and the half angle's cosine, in 65536ths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cone {
    c: i128,
    s: i128,
    cos_half: i128,
}

impl Cone {
    /// The cone of `direction` and `half`, as the engine's `FixedCone::of`:
    /// none for a half angle of π or more, which lights every way.
    fn of(direction: f32, half: f32) -> Option<Cone> {
        if f64::from(half) >= std::f64::consts::PI {
            return None;
        }
        let (c, s) = turn_of(direction)?;
        let (cos_half, _) = turn_of(half)?;
        Some(Cone { c: c.into(), s: s.into(), cos_half: cos_half.into() })
    }

    /// Whether (dx, dy), in halves of a pixel from the light, is within it.
    fn holds(&self, dx: i64, dy: i64) -> bool {
        let (dx, dy) = (i128::from(dx), i128::from(dy));
        let dot = dx * self.c + dy * self.s;
        let bound = (dx * dx + dy * dy) * self.cos_half * self.cos_half;
        if self.cos_half >= 0 { dot >= 0 && dot * dot >= bound } else { dot >= 0 || dot * dot <= bound }
    }
}

/// Whether (dx, dy), in halves of a pixel from a light, is within the beam of
/// `direction` and `half`, as the engine tests it.
pub fn holds(direction: f32, half: f32, dx: i64, dy: i64) -> bool {
    Cone::of(direction, half).is_none_or(|cone| cone.holds(dx, dy))
}

/// A light down: its snapped middle in world pixels, its squared reach in
/// halves of a pixel, and what the engine needs to light a pixel as it does.
#[derive(Clone, Copy, Debug)]
struct Lit {
    middle: (i64, i64),
    radius: f32,
    reach: u64,
    bands: u32,
    dither: bool,
    cone: Option<Cone>,
    color: [u32; 3],
}

/// The engine's snap of a coordinate to a pixel (its rule 2).
fn snap(v: f32) -> i64 {
    i64::from((f64::from(v) + 0.5).floor() as i32)
}

/// The squared reach of `radius`, in halves of a pixel.
fn reach_of(radius: f32) -> u64 {
    let double = 2.0 * f64::from(radius);
    (double * double).floor() as u64
}

fn channels(color: Color) -> [u32; 3] {
    [color.r, color.g, color.b].map(u32::from)
}

/// How much of a light reaches a pixel, from 0 to 255, by the engine's rule
/// 16: the falloff at `q` of `reach`, cut into `bands`, dithered at `world`.
fn amount(q: u64, reach: u64, bands: u32, dither: Option<(i64, i64)>) -> u32 {
    let index = ((q * 256) / (reach + 1)).min(255) as usize;
    let value = u32::from(FALLOFF[index]).max(1);
    let scaled = value * bands;
    let level = match dither {
        None => scaled.div_ceil(LIGHT_ONE),
        Some((x, y)) => {
            let low = scaled / LIGHT_ONE;
            let pattern = BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize];
            if (scaled % LIGHT_ONE) * 32 > (2 * pattern + 1) * LIGHT_ONE { low + 1 } else { low }
        }
    };
    level.min(bands) * LIGHT_ONE / bands
}

/// What a light of `color` (opaque) adds to each channel at `amount`.
fn added(color: [u32; 3], amount: u32) -> [u32; 3] {
    color.map(|channel| (channel * amount * LIGHT_ONE + 32_512) / 65_025)
}

/// The most a channel of a light can be for its light at `amount` to add no
/// more than `budget`: the largest c with (c × amount × 255 + 32512) / 65025
/// at most `budget`.
fn most(budget: u32, amount: u32) -> u32 {
    (65_025 * budget + 32_512) / (amount * LIGHT_ONE)
}

impl Lit {
    fn of(spec: &Spec, radius: f32, color: [u32; 3], cone: Option<Cone>) -> Lit {
        Lit {
            middle: (snap(spec.at.x), snap(spec.at.y)),
            radius,
            reach: reach_of(radius),
            bands: spec.bands,
            dither: spec.dither,
            cone,
            color,
        }
    }

    /// The halves of a pixel from its middle to the world pixel (x, y)'s.
    fn delta(&self, (x, y): (i64, i64)) -> (i64, i64) {
        (2 * (x - self.middle.0) + 1, 2 * (y - self.middle.1) + 1)
    }

    /// What it adds to each channel of the world pixel `at`.
    fn at(&self, at: (i64, i64)) -> [u32; 3] {
        let (dx, dy) = self.delta(at);
        let q = (dx * dx + dy * dy) as u64;
        if q > self.reach || self.cone.is_some_and(|cone| !cone.holds(dx, dy)) {
            return [0; 3];
        }
        added(self.color, amount(q, self.reach, self.bands, self.dither.then_some(at)))
    }

    /// Whether its disc and `other`'s share a pixel, or nearly.
    fn touches(&self, other: &Lit) -> bool {
        let (dx, dy) = ((self.middle.0 - other.middle.0) as f32, (self.middle.1 - other.middle.1) as f32);
        let near = self.radius + other.radius + 2.0;
        dx * dx + dy * dy < near * near
    }

    /// The world pixels it reaches, ignoring its cone, with each one's q.
    fn pixels(&self) -> Vec<((i64, i64), u64)> {
        let span = self.radius.ceil() as i64 + 1;
        let mut pixels = Vec::new();
        for y in self.middle.1 - span..=self.middle.1 + span {
            for x in self.middle.0 - span..=self.middle.0 + span {
                let (dx, dy) = self.delta((x, y));
                let q = (dx * dx + dy * dy) as u64;
                if q <= self.reach {
                    pixels.push(((x, y), q));
                }
            }
        }
        pixels
    }
}

/// The sectors a light of `cone` is cut into, `sectors` to a whole turn: each
/// a direction and a half angle. A light every way is cut into `sectors` cones
/// whose middles start on +x; a beam into as many of that width as fit it, at
/// least one.
pub fn sectors(cone: Option<(f32, f32)>, sectors: u32) -> Vec<(f32, f32)> {
    let sectors = sectors.max(1);
    match cone {
        None => {
            let half = PI / sectors as f32;
            (0..sectors).map(|i| (2.0 * half * i as f32, half)).collect()
        }
        Some((direction, half)) => {
            let width = 2.0 * PI / sectors as f32;
            let count = ((2.0 * half / width).round() as u32).max(1);
            let part = half / count as f32;
            (0..count).map(|j| (direction - half + part * (2 * j + 1) as f32, part)).collect()
        }
    }
}

/// The lights of a frame's layer, put down under a cap.
pub struct Lights {
    /// The most light a pixel may have over the ambient, each channel.
    cap: [u32; 3],
    /// Sectors to a whole turn.
    sectors: u32,
    lit: Vec<Lit>,
}

impl Lights {
    /// No light down yet, a pixel to have at most `cap` over the ambient, a
    /// light that would pass it cut into `sectors` to a whole turn.
    pub fn new(cap: Color, sectors: u32) -> Lights {
        Lights { cap: channels(cap), sectors, lit: Vec::new() }
    }

    /// Puts `spec` down into `d`'s open light layer, whole where it fits under
    /// the cap with every light already down, or else sector by sector, each
    /// as far and as strong as the cap lets it. A sector it leaves no room for
    /// is left out.
    pub fn add(&mut self, d: &mut DrawList, spec: Spec) {
        let color = channels(spec.color);
        let Ok(cone) = spec.cone.map_or(Ok(None), |(direction, half)| {
            if half.is_finite() && direction.is_finite() { Ok(Cone::of(direction, half)) } else { Err(()) }
        }) else {
            return;
        };
        let whole = Lit::of(&spec, spec.radius, color, cone);
        let alone = !self.lit.iter().any(|lit| lit.touches(&whole));
        if alone && (0..3).all(|c| color[c] <= self.cap[c]) {
            self.put(d, &spec, whole, spec.cone);
            return;
        }
        // Each pixel the whole light reaches, and what the lights down give it.
        let near: Vec<Lit> = self.lit.iter().filter(|lit| lit.touches(&whole)).copied().collect();
        let pixels = whole.pixels();
        let mut given: Vec<[u32; 3]> = (pixels.iter())
            .map(|&(at, _)| {
                near.iter().fold([0; 3], |sum, lit| {
                    let more = lit.at(at);
                    [sum[0] + more[0], sum[1] + more[1], sum[2] + more[2]]
                })
            })
            .collect();
        if self.fits(&whole, &pixels, &given) {
            self.put(d, &spec, whole, spec.cone);
            return;
        }
        for (direction, half) in sectors(spec.cone, self.sectors) {
            let Some(part) = Cone::of(direction, half) else { continue };
            let members: Vec<usize> =
                (0..pixels.len()).filter(|&i| part.holds(whole.delta(pixels[i].0).0, whole.delta(pixels[i].0).1)).collect();
            let Some(lit) = self.best(&spec, color, part, &members, &pixels, &given) else { continue };
            for &i in &members {
                let more = lit.at(pixels[i].0);
                for c in 0..3 {
                    given[i][c] += more[c];
                }
            }
            self.put(d, &spec, lit, Some((direction, half)));
        }
    }

    /// Whether `lit` fits under the cap at each of `pixels`, which have
    /// `given` already.
    fn fits(&self, lit: &Lit, pixels: &[((i64, i64), u64)], given: &[[u32; 3]]) -> bool {
        pixels.iter().zip(given).all(|(&(at, _), given)| {
            let more = lit.at(at);
            (0..3).all(|c| given[c] + more[c] <= self.cap[c])
        })
    }

    /// The sector of `spec` within `part` that gives the most light under the
    /// cap: of each reach, from the whole radius in, the strongest color that
    /// fits, and of those the one whose strength times its reach squared is
    /// greatest, the longer on a tie. None when no reach has room.
    fn best(
        &self,
        spec: &Spec,
        color: [u32; 3],
        part: Cone,
        members: &[usize],
        pixels: &[((i64, i64), u64)],
        given: &[[u32; 3]],
    ) -> Option<Lit> {
        // The best so far: its eighths of the radius and its strength, a
        // fraction.
        let mut best: Option<(u32, u32, u32)> = None;
        for eighths in (1..=REACHES).rev() {
            let reach = reach_of(spec.radius * eighths as f32 / REACHES as f32);
            let mut room = color;
            for &i in members {
                let (at, q) = pixels[i];
                if q > reach {
                    continue;
                }
                let amount = amount(q, reach, spec.bands, spec.dither.then_some(at));
                if amount == 0 {
                    continue;
                }
                for c in 0..3 {
                    let budget = self.cap[c].saturating_sub(given[i][c]);
                    room[c] = room[c].min(most(budget, amount));
                }
            }
            // The strength: the least of each channel's room over its color.
            let (mut num, mut den) = (1, 1);
            for c in (0..3).filter(|&c| color[c] > 0) {
                if u64::from(room[c]) * u64::from(den) < u64::from(num) * u64::from(color[c]) {
                    (num, den) = (room[c], color[c]);
                }
            }
            if num == 0 {
                continue;
            }
            let light = |(e, n, d): (u32, u32, u32)| (u64::from(n) * u64::from(e * e), u64::from(d));
            let (gain, per) = light((eighths, num, den));
            if best.is_none_or(|was| {
                let (was_gain, was_per) = light(was);
                gain * was_per > was_gain * per
            }) {
                best = Some((eighths, num, den));
            }
        }
        let (eighths, num, den) = best?;
        let color = color.map(|channel| channel * num / den);
        Some(Lit::of(spec, spec.radius * eighths as f32 / REACHES as f32, color, Some(part)))
    }

    /// Draws `lit` of `spec` with `cone`, and keeps it as down.
    fn put(&mut self, d: &mut DrawList, spec: &Spec, lit: Lit, cone: Option<(f32, f32)>) {
        let [r, g, b] = lit.color.map(|channel| channel.min(255) as u8);
        let light = d.light(spec.at, lit.radius, Color::rgb(r, g, b)).bands(spec.bands);
        let light = if spec.dither { light.dither() } else { light };
        let light = match cone {
            Some((direction, half)) => light.cone(direction, half),
            None => light,
        };
        light.tag(spec.tag, spec.id);
        self.lit.push(lit);
    }
}

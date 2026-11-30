//! The train's smoke (D28): a puff from the funnel every few steps while the
//! engine is on the map, each drifting west and up at its own pace and growing
//! as it goes, kept in the state and drawn over every figure of the world, so
//! the plume shows over the woods from the warehouse door.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::rail::{RailTuning, funnel};
use crate::{World, camera, map_rect};

pub const SMOKE_TAG: &str = "smoke";

/// The colors of a puff of smoke: its body and its lit core.
pub const SMOKE: Color = Color::hex(0x9a9ba3);
pub const SMOKE_LIGHT: Color = Color::hex(0xf2efe0);

/// A puff of smoke: where it left the funnel, its age in steps, and its own
/// share of the drift west, from 0.85 to 1.15, of a drift up or down, from -1
/// to 1, and of the size, from 0.5 to 1.5, so the plume
/// billows rather than running in a straight line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Puff {
    pub from: Vec2,
    pub age: u32,
    pub drift: Vec2,
    pub size: f32,
}

/// A number from 0.5 to 1.5 for puff `serial`'s part `part`, by a hash: the same
/// every run, and drawn from no `Rng`, so the smoke leaves the orders' draws
/// alone.
pub fn share(serial: u32, part: u32) -> f32 {
    let mut h = serial.wrapping_mul(0x9e37_79b9) ^ part.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    0.5 + (h % 1001) as f32 / 1000.0
}

/// Ages the puffs, drops the spent ones, and puffs from the funnel while it is
/// on the map.
pub fn step(world: &mut World, tuning: &RailTuning) {
    let life = RailTuning::steps(tuning.smoke_life);
    let rail = &mut world.rail;
    for puff in &mut rail.puffs {
        puff.age += 1;
    }
    rail.puffs.retain(|puff| puff.age < life);
    let Some(train) = &rail.train else { return };
    let Some(at) = funnel(train, &world.map) else { return };
    if map_rect(&world.map).contains(at) && train.age.is_multiple_of(tuning.smoke_every.max(1)) {
        let serial = rail.puffed;
        rail.puffed = rail.puffed.wrapping_add(1);
        rail.puffs.push(Puff {
            from: at,
            age: 0,
            drift: vec2(1.0 + (share(serial, 0) - 1.0) * 0.3, (share(serial, 1) - 1.0) * 2.0),
            size: share(serial, 2),
        });
    }
}

/// Where a puff is now, and its radius: it swells to `smoke_size` over the
/// first third of its life and thins away over the last third.
pub fn puff_at(puff: &Puff, tuning: &RailTuning) -> (Vec2, f32) {
    let t = puff.age as f32 * DT;
    let drift = vec2(-tuning.smoke_drift * puff.drift.x, -tuning.smoke_rise + tuning.smoke_drift * 0.1 * puff.drift.y);
    let at = puff.from + drift * t;
    let life = (puff.age as f32 / RailTuning::steps(tuning.smoke_life).max(1) as f32).min(1.0);
    let swell = (life * 3.0).min(1.0) * ((1.0 - life) * 3.0).min(1.0);
    (at, 1.5 + (tuning.smoke_size * puff.size - 1.5).max(0.0) * swell)
}

/// The smoke, over every figure of the world: each puff's body, then the lit
/// cores of the young ones.
pub fn draw(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.rail;
    let view = camera::view(world.camera);
    let life = RailTuning::steps(tuning.smoke_life).max(1);
    let puffs: Vec<(Vec2, f32, u32)> = (world.rail.puffs.iter())
        .map(|puff| {
            let (at, r) = puff_at(puff, tuning);
            (at, r, puff.age)
        })
        .filter(|(at, r, _)| at.x + r >= view.x && at.x - r <= view.right() && at.y + r >= view.y && at.y - r <= view.bottom())
        .collect();
    for (index, (at, r, _)) in puffs.iter().enumerate() {
        d.circle(*at, *r, SMOKE).tag(SMOKE_TAG, index as u32);
    }
    for (index, (at, r, age)) in puffs.iter().enumerate() {
        if *age < life * 2 / 3 && *r > 2.0 {
            d.circle(*at - vec2(1.0, 1.0), r - 1.5, SMOKE_LIGHT).tag(SMOKE_TAG, index as u32);
        }
    }
}


pub fn check(world: &World) -> Result<(), String> {
    let life = RailTuning::steps(world.tuning.rail.smoke_life);
    if let Some(puff) = world.rail.puffs.iter().find(|puff| puff.age >= life) {
        return Err(format!("a puff of smoke {} steps old outlived its {life}", puff.age));
    }
    Ok(())
}

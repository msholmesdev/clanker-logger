//! The wind (D71): some days are breezy, and on them gusts run west over the
//! woods, the way the train's smoke drifts. As a gust passes a tree the top of
//! its crown leans a pixel west for a moment, its trunk staying put, so the
//! woods barely sway in a ripple that runs across the screen; now and then it
//! takes a leaf or a needle off a crown and carries it west as it falls; and
//! streaks of air, a pixel high, run west over everything.
//!
//! Nothing of it is kept. A day is breezy by a hash of its count, the first day
//! always; a gust, a leaf and a streak are each a hash of where it is and of
//! the clock's steps since the first morning (`water::time`), so a frame draws
//! the same every time it is drawn, it runs in town too, and a save holds
//! nothing new.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::trees::{self, Species, Tree};
use crate::{World, camera, water};

/// The tag of each streak of air's rects, and of each blown leaf's, with an id
/// of its own.
pub const STREAK_TAG: &str = "wind_streak";
pub const LEAF_TAG: &str = "wind_leaf";

/// The size of the blocks of the air that each may hold a streak, in pixels.
pub const BLOCK: (i64, i64) = (48, 32);

/// A streak's lengths as it comes up and goes, a length each `STREAK_BEAT`
/// steps: it shows for 1.2 s.
pub const STREAK_LENGTHS: [i64; 9] = [2, 4, 7, 9, 10, 9, 7, 4, 2];
pub const STREAK_BEAT: u64 = 8;

/// A streak this long or longer has a cream core, 4 pixels shorter, over its
/// wisp, so it reads over the busy grass; and a tail under it.
pub const CORE_FROM: i64 = 7;
pub const STREAK_CORE: Color = Color::hex(0xf2efe0);

/// The steps a leaf takes from its crown to the ground, and how far it falls.
pub const LEAF_LIFE: u64 = 100;
pub const LEAF_FALL: f32 = 14.0;

/// Where on its tree a leaf comes off: the crown's middle above the foot.
const CROWN: f32 = 16.0;

/// A maple's leaf, light and dark, and a pine's needle cluster.
const MAPLE_LEAF: [Color; 2] = [Color::hex(0x6f9a4e), Color::hex(0x4a7840)];
const PINE_NEEDLE: Color = Color::hex(0x3a6b51);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindTuning {
    /// One day in this many is breezy, by a hash of its count; the first day
    /// always is. 1 makes every day breezy, 0 none.
    pub one_in: u32,
    /// Seconds between gusts at any one place.
    pub gust_every: f32,
    /// Pixels a second a gust runs west.
    pub gust_speed: f32,
    /// Seconds a tree leans as a gust passes it.
    pub lean: f32,
    /// One gust in this many does not come, so they are not like clockwork.
    pub gust_skip_one_in: u32,
    /// Across the woods, a tree's gust comes up to this many pixels early or
    /// late, so the woods ripple rather than lean in a line.
    pub ragged: f32,
    /// One tree in this many loses a leaf to a gust.
    pub leaf_one_in: u32,
    /// Pixels a second a leaf blows west.
    pub leaf_speed: f32,
    /// One block of the air in this many holds a streak at a time.
    pub streak_one_in: u32,
    /// Pixels a second a streak runs west.
    pub streak_speed: f32,
}

/// A well-mixed hash of two numbers.
fn hash(a: i64, b: i64) -> u32 {
    trees::hash(a as u32 ^ 0x51ed_27a3, (b as u32).wrapping_add((a >> 32) as u32 ^ 0x6b3f))
}

/// Whether day `day` is breezy.
pub fn breezy_day(tuning: &WindTuning, day: u32) -> bool {
    match tuning.one_in {
        0 => false,
        _ if day <= 1 => true,
        n => hash(i64::from(day), 0x77d1).is_multiple_of(n),
    }
}

/// Whether today is breezy.
pub fn breezy(world: &World) -> bool {
    breezy_day(&world.tuning.wind, world.clock.day)
}

/// The steps since the first morning (`water::time`).
fn now(world: &World) -> i64 {
    water::time(world) as i64
}

/// A gust's place in its run at `x` at step `t`: which gust it is, if one
/// comes there, and the steps since its front passed `x`. The fronts run west
/// at `gust_speed`, one each `gust_every` seconds at any place; `offset` moves
/// a place's gusts early or late by that many pixels.
pub fn gust_at(tuning: &WindTuning, t: i64, x: f32, offset: f32) -> Option<(i64, u64)> {
    let speed = f64::from(tuning.gust_speed * DT).max(0.01);
    let wave = f64::from(tuning.gust_speed * tuning.gust_every).max(1.0);
    let run = t as f64 * speed + f64::from(x + offset);
    let index = (run / wave).floor() as i64;
    let since = ((run - index as f64 * wave) / speed) as u64;
    let skip = tuning.gust_skip_one_in;
    if skip > 0 && hash(index, 0x3a91).is_multiple_of(skip) {
        return None;
    }
    Some((index, since))
}

/// How early or late a tree's gusts come, from its cell.
fn offset(tuning: &WindTuning, tree: &Tree) -> f32 {
    let h = trees::hash(tree.trunk.col ^ 0x0b5e, tree.trunk.row.wrapping_add(0x1f3));
    (h % 1000) as f32 / 1000.0 * tuning.ragged
}

/// Whether `tree` leans in the wind right now: today is breezy, it is not
/// shaking from a blow, and a gust is passing it.
pub fn leans(world: &World, map: &Map, tree: &Tree) -> bool {
    if tree.shake > 0 || !breezy(world) {
        return false;
    }
    let tuning = &world.tuning.wind;
    let foot = trees::root(map, tree);
    let lean = (tuning.lean / DT) as u64;
    gust_at(tuning, now(world), foot.x, offset(tuning, tree)).is_some_and(|(_, since)| since < lean)
}

/// A leaf blown off `tree`, if a gust has taken one that is still in the air:
/// where it is and the steps it has flown.
pub fn leaf(world: &World, map: &Map, tree: &Tree) -> Option<(Vec2, u64)> {
    let tuning = &world.tuning.wind;
    if !breezy(world) || tuning.leaf_one_in == 0 {
        return None;
    }
    let (index, since) = gust_at(tuning, now(world), trees::root(map, tree).x, offset(tuning, tree))?;
    if since >= LEAF_LIFE || !hash(index, i64::from(tree.id)).is_multiple_of(tuning.leaf_one_in) {
        return None;
    }
    let h = hash(index ^ 0x5bd1, i64::from(tree.id));
    let from = trees::root(map, tree) + vec2((h % 7) as f32 - 3.0, -CROWN + ((h >> 8) % 7) as f32 - 3.0);
    let s = since as f32;
    let wobble = if (since / 12 + u64::from(h >> 16)).is_multiple_of(2) { 0.0 } else { 1.0 };
    let at = from + vec2(-tuning.leaf_speed * DT * s, LEAF_FALL * s / LEAF_LIFE as f32 + wobble);
    Some((vec2(at.x.floor(), at.y.floor()), since))
}

/// A streak of air: its left end, its length, and its block's index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Streak {
    pub at: Vec2,
    pub length: i64,
    pub id: u32,
}

/// The streaks of air in `view` right now, none on a calm day. Each block of
/// the air holds one a turn in `streak_one_in`, at a place in it from a hash;
/// it comes up there and runs west as it lengthens and shortens away.
pub fn streaks(world: &World, view: Rect) -> Vec<Streak> {
    let tuning = &world.tuning.wind;
    if !breezy(world) || tuning.streak_one_in == 0 {
        return Vec::new();
    }
    let life = STREAK_BEAT * STREAK_LENGTHS.len() as u64;
    let travel = (tuning.streak_speed * DT * life as f32).ceil() as i64;
    let t = now(world);
    let (bw, bh) = BLOCK;
    let mut out = Vec::new();
    let first_col = (view.x as i64).div_euclid(bw);
    let last_col = ((view.right() as i64) + travel).div_euclid(bw);
    let first_row = (view.y as i64).div_euclid(bh);
    let last_row = (view.bottom() as i64).div_euclid(bh);
    for row in first_row..=last_row {
        for col in first_col..=last_col {
            let h = hash(col, row);
            // Each block's turn is a little longer than a streak's life, with a
            // phase of its own.
            let turn = life as i64 + 20 + i64::from(h % 40);
            let shifted = t + i64::from((h >> 8) % 997);
            let index = shifted.div_euclid(turn);
            let age = shifted.rem_euclid(turn) as u64;
            if age >= life || !hash(index, col ^ (row << 20)).is_multiple_of(tuning.streak_one_in) {
                continue;
            }
            let p = hash(index ^ 0x2f, col.wrapping_mul(31) ^ row);
            let start = vec2((col * bw + i64::from(p % bw as u32)) as f32, (row * bh + i64::from((p >> 12) % bh as u32)) as f32);
            let length = STREAK_LENGTHS[(age / STREAK_BEAT) as usize];
            let x = (start.x - tuning.streak_speed * DT * age as f32).floor();
            let at = vec2(x, start.y);
            if at.x + length as f32 >= view.x && at.x <= view.right() && at.y >= view.y && at.y < view.bottom() {
                out.push(Streak { at, length, id: (h ^ index as u32) & 0xffff });
            }
        }
    }
    out
}

/// The air over every figure: the blown leaves of the trees in `view`, then
/// the streaks, each a step up its ramp over what is under it.
pub fn draw(world: &World, map: &Map, trees: &[Tree], d: &mut DrawList) {
    if !breezy(world) {
        return;
    }
    let view = camera::view(world.camera);
    for tree in trees {
        let foot = trees::root(map, tree);
        let near = Rect::new(view.x, view.y - 16.0, view.w + 32.0, view.h + 32.0);
        if !trees::tree_may_show(tree, foot, near) {
            continue;
        }
        if let Some((at, since)) = leaf(world, map, tree) {
            if !view.contains(at) {
                continue;
            }
            match tree.species {
                Species::Maple | Species::Oak => {
                    let turn = (since / 6) % 2 == 0;
                    let (w, h) = if turn { (2.0, 1.0) } else { (1.0, 1.0) };
                    d.rect(Rect::new(at.x, at.y, w, h), MAPLE_LEAF[0]).tag(LEAF_TAG, tree.id);
                    d.rect(Rect::new(at.x + w - 1.0, at.y + 1.0, 1.0, 1.0), MAPLE_LEAF[1]).tag(LEAF_TAG, tree.id);
                }
                Species::Pine => {
                    d.rect(Rect::new(at.x, at.y, 1.0, 1.0), PINE_NEEDLE).tag(LEAF_TAG, tree.id);
                }
            }
        }
    }
    // Every streak's wisp a step up its ramp, in one run so two that cross
    // lighten once, then the cream cores of the long ones over them.
    let streaks = streaks(world, view);
    for streak in &streaks {
        d.rect(Rect::new(streak.at.x, streak.at.y, streak.length as f32, 1.0), Color::WHITE)
            .blend(Blend::Lighter)
            .tag(STREAK_TAG, streak.id);
        if let Some(tail) = tail(streak) {
            d.rect(tail, Color::WHITE).blend(Blend::Lighter).tag(STREAK_TAG, streak.id);
        }
    }
    for streak in &streaks {
        if streak.length >= CORE_FROM {
            let core = Rect::new(streak.at.x + 2.0, streak.at.y, (streak.length - 4) as f32, 1.0);
            d.rect(core, STREAK_CORE).tag(STREAK_TAG, streak.id);
        }
    }
}

/// A long streak's tail: a shorter wisp a pixel under its east half.
fn tail(streak: &Streak) -> Option<Rect> {
    (streak.length >= CORE_FROM).then(|| {
        let tail = (streak.length / 2) as f32;
        Rect::new(streak.at.x + streak.length as f32 - tail + 2.0, streak.at.y + 1.0, tail, 1.0)
    })
}

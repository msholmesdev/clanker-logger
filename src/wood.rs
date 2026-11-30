//! Felled trunks lying on the grid. A trunk is a cell wide, its butt at the
//! stump of the tree it was, and it reaches the way the tree fell, 4 pixels a
//! meter (D19), over every cell its length touches. Nothing lying down is solid
//! (D8): the logger walks over trunks. Bucking (M3) will cut them into pieces.

use std::collections::BTreeMap;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Facing, Species};

/// Pixels in a meter of trunk (D19), and so 2 in a half meter.
pub const PX_PER_M: u32 = 4;

/// How thick a lying trunk is drawn, in pixels, inside its cell's row or column,
/// a pixel in from each side.
pub const THICK: f32 = 6.0;

/// The tag of each trunk's pieces, with its id.
pub const TRUNK_TAG: &str = "trunk";

/// The kinds a trunk may not lie on besides the solid ones: the rail line, so a
/// train never meets one.
pub const RAIL_KINDS: [&str; 2] = ["rail", "ballast"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trunk {
    pub id: u32,
    pub species: Species,
    /// The id of the tree it was, and so of its stump.
    pub tree: u32,
    /// The map cell of the stump; the trunk starts at its edge.
    pub stump: Cell,
    /// The way it fell, from the stump to its tip.
    pub toward: Facing,
    /// Its length in half meters.
    pub half_meters: u32,
}

impl Trunk {
    pub fn meters(&self) -> f32 {
        self.half_meters as f32 / 2.0
    }

    /// The box it lies in, in the world.
    pub fn rect(&self, map: &Map) -> Rect {
        footprint(map, self.stump, self.toward, self.half_meters)
    }

    /// The map cells it lies on, from the butt to the tip.
    pub fn cells(&self, map: &Map) -> Vec<Cell> {
        cells_of(map, self.stump, self.toward, self.half_meters)
    }
}

/// The box a trunk of `half_meters` from a stump in `stump` lies in, fallen
/// `toward`: from the stump cell's edge that way, `THICK` across and centered in
/// the stump's row or column.
pub fn footprint(map: &Map, stump: Cell, toward: Facing, half_meters: u32) -> Rect {
    let cell = map.cell_rect(stump);
    let long = (half_meters * PX_PER_M / 2) as f32;
    let inset = (cell.w - THICK) / 2.0;
    match toward {
        Facing::Right => Rect::new(cell.right(), cell.y + inset, long, THICK),
        Facing::Left => Rect::new(cell.x - long, cell.y + inset, long, THICK),
        Facing::Down => Rect::new(cell.x + inset, cell.bottom(), THICK, long),
        Facing::Up => Rect::new(cell.x + inset, cell.y - long, THICK, long),
    }
}

/// The map cells such a trunk would lie on, from the butt to the tip, cells off
/// the map among them: one for every 8 pixels of its length, or part of 8.
pub fn cells_of(map: &Map, stump: Cell, toward: Facing, half_meters: u32) -> Vec<Cell> {
    let (cw, ch) = map.cell_size();
    let size = if toward.is_across() { cw } else { ch };
    let long = half_meters * PX_PER_M / 2;
    let count = long.div_ceil(size) as i64;
    let (dx, dy) = toward.delta();
    (1..=count)
        .filter_map(|n| {
            let col = i64::from(stump.col) + i64::from(dx) * n;
            let row = i64::from(stump.row) + i64::from(dy) * n;
            (col >= 0 && row >= 0).then(|| Cell::new(col as u32, row as u32))
        })
        .collect()
}

/// The number of cells a trunk of `half_meters` covers, on or off the map.
pub fn cell_count(map: &Map, toward: Facing, half_meters: u32) -> u32 {
    let (cw, ch) = map.cell_size();
    let size = if toward.is_across() { cw } else { ch };
    (half_meters * PX_PER_M / 2).div_ceil(size)
}

/// The shadows of the trunks in `view`, a pixel down and right of each: drawn
/// with the other shadows, darker over the ground (A100).
pub fn draw_shadows(trunks: &[Trunk], map: &Map, view: Rect, d: &mut DrawList) {
    for trunk in trunks {
        let rect = trunk.rect(map);
        if rect.overlaps(view) {
            let shadow = Rect::new(rect.x + 1.0, rect.y + 1.0, rect.w, rect.h);
            d.rect(shadow, Color::BLACK)
                .blend(Blend::Darker)
                .tag(TRUNK_TAG, trunk.id);
        }
    }
}

/// The trunks in `view`, flat on the ground: the cut butt, the bark in 2-pixel
/// slices whose frames vary by a hash, and the crown's tip. The sprites are drawn
/// pointing right or down; a trunk pointing left is flipped, and one pointing up
/// is flipped and turned a half turn, which mirrors it top to bottom.
pub fn draw(trunks: &[Trunk], map: &Map, view: Rect, d: &mut DrawList) {
    for trunk in trunks {
        let rect = trunk.rect(map);
        if !rect.overlaps(view) {
            continue;
        }
        let ([butt_sprite, slice_sprite, tip_sprite], step) = if trunk.toward.is_across() {
            (["log_butt_across", "log_across", "log_tip_across"], vec2(1.0, 0.0))
        } else {
            (["log_butt_down", "log_down", "log_tip_down"], vec2(0.0, 1.0))
        };
        let long = (trunk.half_meters * PX_PER_M / 2) as f32;
        // Along the trunk from its butt, the start of each piece, then where its
        // origin goes: pieces are drawn with the origin at their butt-side middle.
        let butt = match trunk.toward {
            Facing::Right => vec2(rect.x, rect.y + THICK / 2.0),
            Facing::Left => vec2(rect.right(), rect.y + THICK / 2.0),
            Facing::Down => vec2(rect.x + THICK / 2.0, rect.y),
            Facing::Up => vec2(rect.x + THICK / 2.0, rect.bottom()),
        };
        let sign = match trunk.toward {
            Facing::Right | Facing::Down => 1.0,
            Facing::Left | Facing::Up => -1.0,
        };
        let piece = |name: &'static str, frame: u32, along: f32, d: &mut DrawList| {
            let at = butt + step * (along * sign);
            let flip = trunk.toward == Facing::Left || trunk.toward == Facing::Up;
            let angle = if trunk.toward == Facing::Up { std::f32::consts::PI } else { 0.0 };
            d.sprite(name, at)
                .frame(frame)
                .flip_x(flip)
                .rotate(angle)
                .tag(TRUNK_TAG, trunk.id);
        };
        let slices = ((long - BUTT - TIP) / SLICE).max(0.0) as u32;
        piece(butt_sprite, 0, 0.0, d);
        for i in 0..slices {
            let frame = crate::trees::hash(trunk.id, i) % SLICE_LOOKS;
            piece(slice_sprite, frame, BUTT + i as f32 * SLICE, d);
        }
        piece(tip_sprite, 0, long - TIP, d);
    }
}

/// The lengths along a trunk of its butt, each bark slice and its tip, in
/// pixels, and the frames of a slice.
const BUTT: f32 = 2.0;
const SLICE: f32 = 2.0;
const TIP: f32 = 8.0;
const SLICE_LOOKS: u32 = 3;

/// No trunk lies off the map, on a solid cell or on the rail line, and no two
/// share a cell.
pub fn check(trunks: &[Trunk], map: &Map) -> Result<(), String> {
    let mut owners: BTreeMap<Cell, u32> = BTreeMap::new();
    for trunk in trunks {
        let cells = trunk.cells(map);
        if cells.len() as u32 != cell_count(map, trunk.toward, trunk.half_meters) {
            return Err(format!("trunk {} runs off the map", trunk.id));
        }
        for cell in cells {
            match map.kind(cell) {
                None => return Err(format!("trunk {} lies on {cell}, off the map", trunk.id)),
                Some(kind) if map.is_solid(cell) || RAIL_KINDS.contains(&kind) => {
                    return Err(format!("trunk {} lies on {cell}, which is {kind}", trunk.id));
                }
                Some(_) => {}
            }
            if let Some(other) = owners.insert(cell, trunk.id) {
                return Err(format!("trunks {other} and {} share the cell {cell}", trunk.id));
            }
        }
    }
    Ok(())
}

//! Felled trunks lying on the grid, and the pieces bucking cuts them into. A
//! trunk is a cell wide, its butt at the stump of the tree it was, and it reaches
//! the way the tree fell, 4 pixels a meter (D19), over every cell its length
//! touches. A piece is a trunk too: a span of that line, from `offset` half
//! meters past the stump's edge, which holds the crown's tip if it is the last.
//! Nothing lying down is solid (D8): the logger walks over trunks.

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

/// A trunk lying on the ground, whole or a piece bucked from one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trunk {
    pub id: u32,
    pub species: Species,
    /// The id of the tree it was, and so of its stump. The pieces of one trunk
    /// share it: they lie in its line.
    pub tree: u32,
    /// The map cell of the stump; the line starts at its edge.
    pub stump: Cell,
    /// The way it fell, from the stump to its tip.
    pub toward: Facing,
    /// How far along the line its butt-side end lies, in half meters from the
    /// stump's edge: 0 for a whole trunk and the piece with the butt.
    pub offset: u32,
    /// Its length in half meters.
    pub half_meters: u32,
    /// Whether it ends in the crown's tip: a whole trunk and its last piece.
    pub crown: bool,
}

impl Trunk {
    pub fn meters(&self) -> f32 {
        self.half_meters as f32 / 2.0
    }

    /// Where along the line its tip-side end lies, in half meters.
    pub fn end(&self) -> u32 {
        self.offset + self.half_meters
    }

    /// The box it lies in, in the world.
    pub fn rect(&self, map: &Map) -> Rect {
        span_rect(map, self.stump, self.toward, self.offset, self.half_meters)
    }

    /// The map cells it lies on, from the butt to the tip.
    pub fn cells(&self, map: &Map) -> Vec<Cell> {
        span_cells(map, self.stump, self.toward, self.offset, self.half_meters)
    }

    /// The point on the line `at` half meters from the stump's edge, in the
    /// middle of the trunk's width.
    pub fn point(&self, map: &Map, at: u32) -> Vec2 {
        line_point(map, self.stump, self.toward, at)
    }
}

/// The box a whole trunk of `half_meters` from a stump in `stump` lies in, fallen
/// `toward`: from the stump cell's edge that way, `THICK` across and centered in
/// the stump's row or column.
pub fn footprint(map: &Map, stump: Cell, toward: Facing, half_meters: u32) -> Rect {
    span_rect(map, stump, toward, 0, half_meters)
}

/// The box of the span of a line from `stump` `toward` that starts `offset` half
/// meters past the stump cell's edge and is `half_meters` long.
pub fn span_rect(map: &Map, stump: Cell, toward: Facing, offset: u32, half_meters: u32) -> Rect {
    let cell = map.cell_rect(stump);
    let start = (offset * PX_PER_M / 2) as f32;
    let long = (half_meters * PX_PER_M / 2) as f32;
    let inset = (cell.w - THICK) / 2.0;
    match toward {
        Facing::Right => Rect::new(cell.right() + start, cell.y + inset, long, THICK),
        Facing::Left => Rect::new(cell.x - start - long, cell.y + inset, long, THICK),
        Facing::Down => Rect::new(cell.x + inset, cell.bottom() + start, THICK, long),
        Facing::Up => Rect::new(cell.x + inset, cell.y - start - long, THICK, long),
    }
}

/// The point `at` half meters along the line from `stump` `toward`, past the
/// stump cell's edge, in the middle of the trunk's width.
pub fn line_point(map: &Map, stump: Cell, toward: Facing, at: u32) -> Vec2 {
    let cell = map.cell_rect(stump);
    let along = (at * PX_PER_M / 2) as f32;
    let middle = cell.center();
    match toward {
        Facing::Right => vec2(cell.right() + along, middle.y),
        Facing::Left => vec2(cell.x - along, middle.y),
        Facing::Down => vec2(middle.x, cell.bottom() + along),
        Facing::Up => vec2(middle.x, cell.y - along),
    }
}

/// The map cells a whole trunk would lie on, from the butt to the tip, cells off
/// the map among them: one for every 8 pixels of its length, or part of 8.
pub fn cells_of(map: &Map, stump: Cell, toward: Facing, half_meters: u32) -> Vec<Cell> {
    span_cells(map, stump, toward, 0, half_meters)
}

/// The map cells a span of a line touches, from the butt side to the tip side,
/// cells off the map among them.
pub fn span_cells(
    map: &Map,
    stump: Cell,
    toward: Facing,
    offset: u32,
    half_meters: u32,
) -> Vec<Cell> {
    let (first, last) = span_steps(map, toward, offset, half_meters);
    let (dx, dy) = toward.delta();
    (first..=last)
        .filter_map(|n| {
            let col = i64::from(stump.col) + i64::from(dx) * i64::from(n);
            let row = i64::from(stump.row) + i64::from(dy) * i64::from(n);
            (col >= 0 && row >= 0).then(|| Cell::new(col as u32, row as u32))
        })
        .collect()
}

/// The first and last cell of a span, counted from the stump's: 1 is the cell
/// next to it.
fn span_steps(map: &Map, toward: Facing, offset: u32, half_meters: u32) -> (u32, u32) {
    let (cw, ch) = map.cell_size();
    let size = if toward.is_across() { cw } else { ch };
    let start = offset * PX_PER_M / 2;
    let end = (offset + half_meters) * PX_PER_M / 2;
    (start / size + 1, end.div_ceil(size).max(start / size + 1))
}

/// The number of cells a whole trunk of `half_meters` covers, on or off the map.
pub fn cell_count(map: &Map, toward: Facing, half_meters: u32) -> u32 {
    span_cell_count(map, toward, 0, half_meters)
}

/// The number of cells a span covers, on or off the map.
pub fn span_cell_count(map: &Map, toward: Facing, offset: u32, half_meters: u32) -> u32 {
    let (first, last) = span_steps(map, toward, offset, half_meters);
    last + 1 - first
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
/// slices whose frames vary by a hash of the tree and the slice's place on the
/// line, so a cut changes no slice's look, and the crown's tip, or a second cut
/// end on a piece without it. The sprites are drawn pointing right or down; one
/// pointing left is flipped, and one pointing up is flipped and turned a half
/// turn, which mirrors it top to bottom. A cut end on the tip side is the butt
/// mirrored the same way.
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
        let first = trunk.offset * PX_PER_M / 2;
        // Along the trunk from its butt-side end, the start of each piece, then
        // where its origin goes: pieces are drawn with the origin at their
        // butt-side middle.
        let butt = trunk.point(map, trunk.offset);
        let sign = match trunk.toward {
            Facing::Right | Facing::Down => 1.0,
            Facing::Left | Facing::Up => -1.0,
        };
        let backward = trunk.toward == Facing::Left || trunk.toward == Facing::Up;
        let piece = |name: &'static str, frame: u32, along: f32, back: bool, d: &mut DrawList| {
            let at = butt + step * (along * sign);
            let mirrored = backward != back;
            let angle = if mirrored && !trunk.toward.is_across() {
                std::f32::consts::PI
            } else {
                0.0
            };
            d.sprite(name, at)
                .frame(frame)
                .flip_x(mirrored)
                .rotate(angle)
                .tag(TRUNK_TAG, trunk.id);
        };
        let end = if trunk.crown { TIP } else { BUTT };
        let slices = ((long - BUTT - end) / SLICE).max(0.0) as u32;
        piece(butt_sprite, 0, 0.0, false, d);
        for i in 0..slices {
            let place = (first + BUTT as u32) / SLICE as u32 + i;
            let frame = crate::trees::hash(trunk.tree, place) % SLICE_LOOKS;
            piece(slice_sprite, frame, BUTT + i as f32 * SLICE, false, d);
        }
        if trunk.crown {
            piece(tip_sprite, 0, long - TIP, false, d);
            // A crown piece only as long as the tip shows its cut over it.
            if long < BUTT + TIP {
                piece(butt_sprite, 0, 0.0, false, d);
            }
        } else {
            piece(butt_sprite, 0, long, true, d);
        }
    }
}

/// The lengths along a trunk of its butt, each bark slice and its tip, in
/// pixels, and the frames of a slice.
const BUTT: f32 = 2.0;
const SLICE: f32 = 2.0;
const TIP: f32 = 8.0;
const SLICE_LOOKS: u32 = 3;

/// No trunk lies off the map, on a solid cell or on the rail line; no two lines
/// share a cell; and the pieces of a line lie end to end, never over each other,
/// none empty, and only the last with the crown.
pub fn check(trunks: &[Trunk], map: &Map) -> Result<(), String> {
    let mut owners: BTreeMap<Cell, u32> = BTreeMap::new();
    for trunk in trunks {
        if trunk.half_meters == 0 {
            return Err(format!("trunk {} has no length", trunk.id));
        }
        let cells = trunk.cells(map);
        if cells.len() as u32
            != span_cell_count(map, trunk.toward, trunk.offset, trunk.half_meters)
        {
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
            if let Some(other) = owners.insert(cell, trunk.tree)
                && other != trunk.tree
            {
                return Err(format!(
                    "the trunks of trees {other} and {} share the cell {cell}",
                    trunk.tree
                ));
            }
        }
    }
    let mut lines: BTreeMap<u32, Vec<&Trunk>> = BTreeMap::new();
    for trunk in trunks {
        lines.entry(trunk.tree).or_default().push(trunk);
    }
    for (tree, mut line) in lines {
        line.sort_by_key(|trunk| trunk.offset);
        let head = line[0];
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if (b.stump, b.toward, b.species) != (head.stump, head.toward, head.species) {
                return Err(format!("trunk {} is not in the line of tree {tree}", b.id));
            }
            if a.end() > b.offset {
                return Err(format!("trunks {} and {} of tree {tree} overlap", a.id, b.id));
            }
            if a.crown {
                return Err(format!("trunk {} has the crown but is not last", a.id));
            }
        }
    }
    Ok(())
}

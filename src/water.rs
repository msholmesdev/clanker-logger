//! The water's light (D51): glints that come and go on open water, the pond's
//! and the river's, and drift east with the river's current. Nothing of them is
//! kept: each glint is a cell's, its place, its beat and its turn from a hash of
//! the cell and the time from the clock, so a frame draws the same every time it
//! is drawn, and a save holds nothing new.
//!
//! A cell of water holds a glint one time in `ONE_IN`. Once a turn of its own,
//! a few seconds, the glint comes up as two pixels of light, widens to a crest
//! of six with a bright middle and a dark trough under it, and narrows away, in under a second. On the
//! river, which is water that runs on along its row past `RIVER_RUN` cells, it
//! drifts east as it shows and comes up a little further along each turn; on a
//! pond it stays where it came up. A glint keeps off the banks: it shows only
//! where the cells under both its ends are open water, water with water on all
//! four sides, so it never lies over the muddy edge the ground draws.
//!
//! The glints are flat rects of the palette, drawn right after the tiles and
//! under every shadow, so a tree's shadow over the water darkens them too and
//! the night's light dims them with the rest.

use engine::prelude::*;

use crate::{World, rail, river, trees};

/// The kind of the map's water, which glints show on.
pub const WATER_KIND: &str = "water";

/// The tag of each glint's rects, with the index of its cell in the map's rows.
pub const GLINT_TAG: &str = "glint";

/// One cell of water in this many holds a glint.
pub const ONE_IN: u32 = 3;

/// The shortest of the glints' turns, in steps, and how many steps longer one
/// may be: each comes up once every 2.5 to 5.5 s.
pub const TURN: u64 = 150;
pub const TURN_SPREAD: u64 = 180;

/// The steps each of a glint's widths lasts, and its widths as it comes and
/// goes: it shows for `BEAT` × 6 steps, 0.8 s, of its turn.
pub const BEAT: u64 = 8;
pub const WIDTHS: [u32; 6] = [2, 4, 6, 6, 4, 2];

/// The steps a glint on the river takes to drift a pixel east, and the pixels
/// further along its cell it comes up each turn.
pub const DRIFT: u64 = 4;
pub const ALONG: u64 = 3;

/// Water that runs on along its row for this many cells, the river's crossings
/// counted with it, is the river's; the pond is 12 across at its widest.
pub const RIVER_RUN: u32 = 20;

/// The glint's crest, its bright middle as it first reaches its widest, and the
/// trough under the crest, a pixel down and in at each end: light over dark, so
/// it reads on the river's light water and its deep alike.
const LIGHT: Color = Color::hex(0x5289b0);
const BRIGHT: Color = Color::hex(0xf2efe0);
const TROUGH: Color = Color::hex(0x1e3658);

/// One glint as it shows now: where its streak starts, its width, whether its
/// middle is bright, and whether it is on the river.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glint {
    /// The index of its cell in the map's rows: `row` × width + `col`.
    pub id: u32,
    /// The world pixel at the left of its streak.
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub bright: bool,
    pub river: bool,
}

/// Steps since the first morning, from the clock: it runs in town too, and sleep
/// jumps it on behind the fade.
pub fn time(world: &World) -> u64 {
    let day = u64::from(world.tuning.clock.length());
    u64::from(world.clock.day.saturating_sub(1)) * day + u64::from(world.clock.tick)
}

/// Whether `cell` is of the kind of the water.
fn is_water(map: &Map, col: i64, row: i64) -> bool {
    col >= 0
        && row >= 0
        && map.kind(Cell::new(col as u32, row as u32)) == Some(WATER_KIND)
}

/// Whether the cell is open water: water with water on all four sides.
pub fn open(map: &Map, cell: Cell) -> bool {
    let (col, row) = (i64::from(cell.col), i64::from(cell.row));
    [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .all(|&(dx, dy)| is_water(map, col + dx, row + dy))
}

/// Whether the water in `cell` is the river's: it runs on along its row, with
/// the river's crossings, for `RIVER_RUN` cells or more.
pub fn on_river(map: &Map, cell: Cell) -> bool {
    let wet = |col: i64| {
        col >= 0
            && matches!(
                map.kind(Cell::new(col as u32, cell.row)),
                Some(WATER_KIND | river::FORD_KIND | river::BRIDGE_KIND | river::GAP_KIND | rail::TRESTLE_KIND)
            )
    };
    let start = i64::from(cell.col);
    let mut run = 1;
    for way in [-1, 1] {
        let mut col = start + way;
        while run < RIVER_RUN && wet(col) {
            run += 1;
            col += way;
        }
    }
    run >= RIVER_RUN
}

/// The glints showing in `view` of `map` at `time`.
pub fn glints(map: &Map, view: Rect, time: u64) -> Vec<Glint> {
    let mut found = Vec::new();
    for (cell, kind) in map.cells_in(view) {
        if kind != WATER_KIND {
            continue;
        }
        let h = trees::hash(cell.col ^ 0x2c5d, cell.row.wrapping_add(0x9e3));
        if !h.is_multiple_of(ONE_IN) {
            continue;
        }
        let turn = TURN + u64::from(h >> 4) % TURN_SPREAD;
        let at = (time + u64::from(h >> 12)) % turn;
        let Some(&width) = WIDTHS.get((at / BEAT) as usize) else {
            continue;
        };
        let river = on_river(map, cell);
        let rect = map.cell_rect(cell);
        let mut middle = u64::from(h >> 20) % 8;
        if river {
            let round = (time + u64::from(h >> 12)) / turn;
            middle = (middle + round * ALONG) % 8 + at / DRIFT;
        }
        let middle = rect.x as i32 + middle as i32;
        let y = rect.y as i32 + 2 + ((h >> 24) % 4) as i32;
        let left = middle - (width / 2) as i32;
        let ends = [left, left + width as i32 - 1];
        let all_open = ends.iter().all(|&x| {
            map.cell_at(vec2(x as f32 + 0.5, y as f32 + 0.5)).is_some_and(|under| open(map, under))
        });
        if all_open {
            found.push(Glint {
                id: cell.row * map.width() + cell.col,
                x: left,
                y,
                width,
                bright: width == WIDTHS[2] && at / BEAT == 2,
                river,
            });
        }
    }
    found
}

/// The glints in view on `map`, flat on the water under every shadow.
pub fn draw(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    for glint in glints(map, view, time(world)) {
        let (x, y) = (glint.x as f32, glint.y as f32);
        let width = glint.width as f32;
        d.rect(Rect::new(x, y, width, 1.0), LIGHT).tag(GLINT_TAG, glint.id);
        if width > 2.0 {
            d.rect(Rect::new(x + 1.0, y + 1.0, width - 2.0, 1.0), TROUGH).tag(GLINT_TAG, glint.id);
        }
        if glint.bright {
            d.rect(Rect::new(x + width / 2.0 - 1.0, y, 2.0, 1.0), BRIGHT).tag(GLINT_TAG, glint.id);
        }
    }
}

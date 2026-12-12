//! The lawn (D91): grass the mowers have cut. A mown cell keeps its kind,
//! grass, so nothing else in the game treats it differently, and is drawn
//! over its ground as a flat stripe, light where the mower went right or down
//! and dark where it went left or up, so mowing back and forth leaves the
//! stripes of a kept lawn. It grows back `[lawn] days` mornings after it was
//! last mown, and a cell that is no longer grass (a sapling planted, a
//! decoration set down, a trunk lying there) shows no stripe while it is not.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::trees::GROUND_KIND;
use crate::{Facing, World};

/// The sprites of the two stripes, a cell each.
pub const LIGHT: &str = "mown_light";
pub const DARK: &str = "mown_dark";

/// The tag of a stripe drawn, by its cell's index in the lawn.
pub const LAWN_TAG: &str = "lawn";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawnTuning {
    /// Mornings a mown cell stays mown before it grows back.
    pub days: u32,
    /// The riding mower's speed, in pixels a second.
    pub riding_speed: f32,
}

/// One mown cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mown {
    pub col: u32,
    pub row: u32,
    /// The day it was last mown.
    pub day: u32,
    /// Whether its stripe is the light one.
    pub light: bool,
}

impl Mown {
    pub fn cell(&self) -> Cell {
        Cell::new(self.col, self.row)
    }
}

/// Every mown cell, at most one entry a cell.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lawn {
    pub cells: Vec<Mown>,
}

/// Whether the mower going `facing` leaves the light stripe.
pub fn light(facing: Facing) -> bool {
    matches!(facing, Facing::Right | Facing::Down)
}

/// Whether `cell` is mown now: in the lawn and still grass.
pub fn mown(world: &World, cell: Cell) -> bool {
    world.map.kind(cell) == Some(GROUND_KIND) && find(world, cell).is_some()
}

/// The entry of `cell`, if it has one.
pub fn find(world: &World, cell: Cell) -> Option<&Mown> {
    world.lawn.cells.iter().find(|mown| mown.cell() == cell)
}

/// Mows `cell` going `facing`, if it is grass: dated today, its stripe the
/// way it went. Returns whether it was grass.
pub fn mow(world: &mut World, cell: Cell, facing: Facing) -> bool {
    if world.map.kind(cell) != Some(GROUND_KIND) {
        return false;
    }
    let (day, light) = (world.clock.day, light(facing));
    match world.lawn.cells.iter_mut().find(|mown| mown.cell() == cell) {
        Some(mown) => {
            mown.day = day;
            mown.light = light;
        }
        None => world.lawn.cells.push(Mown {
            col: cell.col,
            row: cell.row,
            day,
            light,
        }),
    }
    true
}

/// Morning: the grass grows back where it was mown `days` mornings ago or
/// more, and where the cell is no longer grass.
pub fn morning(world: &mut World) {
    let (today, days) = (world.clock.day, world.tuning.lawn.days);
    let map = &world.map;
    world.lawn.cells.retain(|mown| today < mown.day + days && map.kind(mown.cell()) == Some(GROUND_KIND));
}

/// The stripes in `view`, over the ground and under everything on it.
pub fn draw(world: &World, view: Rect, d: &mut DrawList) {
    let map = &world.map;
    for (index, mown) in world.lawn.cells.iter().enumerate() {
        let rect = map.cell_rect(mown.cell());
        if !rect.overlaps(view) || map.kind(mown.cell()) != Some(GROUND_KIND) {
            continue;
        }
        let sprite = if mown.light { LIGHT } else { DARK };
        d.sprite(sprite, vec2(rect.x, rect.y)).tag(LAWN_TAG, index as u32);
    }
}

/// At most one entry a cell, each on the map and mown no later than today.
pub fn check(world: &World) -> Result<(), String> {
    let (cols, rows) = (world.map.width(), world.map.height());
    for (index, mown) in world.lawn.cells.iter().enumerate() {
        if mown.col >= cols || mown.row >= rows {
            return Err(format!("mown cell {:?} is off the map", mown.cell()));
        }
        if mown.day > world.clock.day {
            return Err(format!("cell {:?} was mown on day {}, after today", mown.cell(), mown.day));
        }
        if world.lawn.cells[..index].iter().any(|other| other.cell() == mown.cell()) {
            return Err(format!("cell {:?} is mown twice", mown.cell()));
        }
    }
    Ok(())
}

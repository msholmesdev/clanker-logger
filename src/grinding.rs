//! The stump grinder (D49), bought at the hardware store. Facing a stump in
//! reach with nothing else at hand, a fresh press of `a` starts a bite of the
//! grinder and a held `a` keeps on; on its `felling.stump_bites`th the stump is
//! gone and its cell is clean grass. Tidiness only: a stump never blocks (D8).
//! The strokes go on in `felling::step`, with the other tools'.

use engine::prelude::*;

use crate::shop::{self, Item};
use crate::{Event, World, felling};

/// The id of the stump `a` would grind: the grinder owned, a stump in reach in
/// front of the logger, and nothing else at hand that takes the press first, a
/// piece lying on it among them. Of stumps in reach, the one nearest the middle
/// of the logger's feet across the way they face.
pub fn target(world: &World) -> Option<u32> {
    if !shop::owned(world, Item::Grinder) || !felling::hands_free(world) {
        return None;
    }
    let map = &world.map;
    let reach = felling::reach(&world.player);
    let feet = world.player.body.center();
    let across = |cell: Cell| {
        let center = map.cell_rect(cell).center();
        if world.player.facing.is_across() { (center.y - feet.y).abs() } else { (center.x - feet.x).abs() }
    };
    (world.stumps.iter())
        .filter(|stump| map.cell_rect(stump.cell).overlaps(reach))
        .min_by(|a, b| across(a.cell).total_cmp(&across(b.cell)))
        .map(|stump| stump.id)
}

/// The grinder bites stump `id`; on its last bite the stump is gone.
pub fn bite(world: &mut World, id: u32, events: &mut Vec<Event>) {
    let Some(index) = world.stumps.iter().position(|stump| stump.id == id) else {
        return;
    };
    let stump = &mut world.stumps[index];
    stump.ground += 1;
    events.push(Event::StumpGround { stump: id, bites: stump.ground });
    if stump.ground >= world.tuning.felling.stump_bites.max(1) {
        let stump = world.stumps.remove(index);
        events.push(Event::StumpCleared { stump: id, cell: stump.cell });
    }
}

/// Each stump is short of its bites, and the grinder grinds only once owned.
pub fn check(world: &World) -> Result<(), String> {
    let bites = world.tuning.felling.stump_bites.max(1);
    if let Some(stump) = world.stumps.iter().find(|stump| stump.ground >= bites) {
        return Err(format!("stump {} has taken {} of its {bites} bites", stump.id, stump.ground));
    }
    let grinder = shop::owned(world, Item::Grinder) || shop::owned(world, Item::TractorGrinder);
    if world.stumps.iter().any(|stump| stump.ground > 0) && !grinder {
        return Err("a stump is ground without the grinder".to_string());
    }
    Ok(())
}

//! Planting (D9, D31). Saplings come from the warehouse's shop by the bundle.
//! With saplings in hand and nothing else for `a` to do, the ghost shows on the
//! map cell just ahead of the logger's feet, cream where a sapling may go and red
//! where it may not, and `a` plants one there.
//!
//! A sapling's trunk cell is of the solid kind `sapling`, whose tile draws
//! nothing, so the grass shows under its sprite and nothing stands or lies on
//! it. It grows a stage every morning, slept or not, and on the last becomes a
//! standing pine of `trees`, its cell `trunk`, keeping its id and look.
//!
//! Only grass takes a sapling. A cell is refused when its tree cell already holds
//! a tree or sapling, when a felled trunk lies on it, or when the cow, its sled,
//! its trail or the truck is on it. A sapling may stand right beside a trunk or
//! another sapling, in the next tree cell, as the map's pines do (D49). A stump
//! does not take its tree cell: planting clears it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::felling::{BLOCKED_COLOR, CLEAR_COLOR};
use crate::trees::{self, GROUND_KIND, TRUNK_KIND};
use crate::tools::Tool;
use crate::{Event, Look, Player, Species, Tree, World, cow, felling, grinding};

/// The kind of the map cell under a sapling.
pub const SAPLING_KIND: &str = "sapling";

/// The tag of each sapling's sprite and shadow, with its id, and of the ghost.
pub const SAPLING_TAG: &str = "sapling";
pub const SAPLING_SHADOW_TAG: &str = "sapling_shadow";
pub const PLANT_GHOST_TAG: &str = "plant_ghost";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantingTuning {
    /// Mornings from planting to a full tree; a stage each morning before it.
    pub grow_mornings: u32,
}

/// A young tree, planted and growing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sapling {
    pub id: u32,
    pub species: Species,
    /// The map cell its trunk is in, of the kind `sapling`.
    pub cell: Cell,
    /// The look it will have as a tree; young, only its nudge and flip show.
    pub look: Look,
    /// Mornings it has grown since it was planted, from 0.
    pub stage: u32,
    /// The chops it has taken (D49).
    #[serde(default)]
    pub chops: u32,
}

/// Why a cell takes no sapling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Refusal {
    /// It is not grass, or off the map.
    Ground,
    /// Its tree cell holds tree or sapling `id`.
    Taken { id: u32 },
    /// Felled trunk or piece `trunk` lies on it.
    Trunk { trunk: u32 },
    /// The cow, its sled or its trail is on it.
    Cow,
    /// The truck or the tractor stands on it or beside it, or the trailer on
    /// its way after the tractor (D39, D56, D58).
    Truck,
}

/// The cell ahead and, if it takes no sapling, why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub cell: Cell,
    pub refused: Option<Refusal>,
}

/// The map cell a sapling would go in: the first ahead of the logger's feet,
/// the way they face, that their feet do not overlap, in line with the middle
/// of their feet. None off the map.
pub fn ahead(player: &Player, map: &Map) -> Option<Cell> {
    let body = player.body.rect();
    let middle = body.center();
    let front = match player.facing {
        crate::Facing::Right => vec2(body.right(), middle.y),
        crate::Facing::Left => vec2(body.x - 1.0, middle.y),
        crate::Facing::Down => vec2(middle.x, body.bottom()),
        crate::Facing::Up => vec2(middle.x, body.y - 1.0),
    };
    let cell = map.cell_at(front)?;
    if !map.cell_rect(cell).overlaps(body) {
        return Some(cell);
    }
    let (dx, dy) = player.facing.delta();
    let (w, h) = map.cell_size();
    map.cell_at(front + vec2((dx * w as i32) as f32, (dy * h as i32) as f32))
}

/// Why `cell` takes no sapling, if it does not: the first of its tree cell
/// taken, its ground, wood lying on it, the cow and the truck.
pub fn refusal(world: &World, cell: Cell) -> Option<Refusal> {
    let map = &world.map;
    let grid = trees::tree_cell(cell);
    let taken = (world.trees.iter().find(|tree| tree.owns(grid)).map(|tree| tree.id))
        .or_else(|| (world.planted.iter().find(|young| trees::tree_cell(young.cell) == grid)).map(|young| young.id));
    if let Some(id) = taken {
        return Some(Refusal::Taken { id });
    }
    if map.kind(cell) != Some(GROUND_KIND) {
        return Some(Refusal::Ground);
    }
    if let Some(trunk) = (world.trunks.iter()).find(|trunk| trunk.cells(map).contains(&cell)) {
        return Some(Refusal::Trunk { trunk: trunk.id });
    }
    if cow::on_cell(world, cell) {
        return Some(Refusal::Cow);
    }
    if crate::truck::near_cell(world, cell)
        || crate::tractor::near_cell(world, cell)
        || crate::trailer::near_cell(world, cell)
        || crate::jinker::near_cell(world, cell)
        || crate::truck_trailer::near_cell(world, cell)
    {
        return Some(Refusal::Truck);
    }
    None
}

/// Whether `a` would plant, or be refused planting, now: saplings in hand,
/// empty hands, and nothing else at hand that takes the press first, a tree,
/// a piece, the cow or the menu.
pub fn offered(world: &World) -> bool {
    world.saplings > 0
        && world.player.chop.is_none()
        && felling::hands_free(world)
        && chop_target(world).is_none()
        && grinding::target(world).is_none()
}

/// The id of the sapling `a` would chop out (D49): one in reach in front of
/// the logger, with nothing else at hand that takes the press first.
pub fn chop_target(world: &World) -> Option<u32> {
    if !felling::hands_free(world) {
        return None;
    }
    let cell = felling::nearest_in_reach(&world.player, &world.map, |kind| kind == SAPLING_KIND)?;
    world.planted.iter().find(|young| young.cell == cell).map(|young| young.id)
}

/// `tool` chops sapling `id` (D49); on its last chop it is gone and its cell
/// is grass again, with no stump and no wood.
pub fn chop(world: &mut World, id: u32, tool: Tool, events: &mut Vec<Event>) {
    let Some(index) = world.planted.iter().position(|young| young.id == id) else {
        return;
    };
    let young = &mut world.planted[index];
    young.chops += 1;
    events.push(Event::SaplingChopped {
        sapling: id,
        chops: young.chops,
        tool,
    });
    if young.chops >= world.tuning.felling.sapling_chops.max(1) {
        let young = world.planted.remove(index);
        world.map.set(young.cell, GROUND_KIND);
        events.push(Event::SaplingCleared { sapling: id, cell: young.cell });
    }
}

/// The cell ahead and whether it takes a sapling, when planting is offered.
pub fn spot(world: &World) -> Option<Spot> {
    if !offered(world) {
        return None;
    }
    let cell = ahead(&world.player, &world.map)?;
    Some(Spot {
        cell,
        refused: refusal(world, cell),
    })
}

/// A fresh press of `a` where planting is offered plants a sapling ahead, or is
/// refused. Returns whether it used the press.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    let Some(spot) = spot(world) else { return false };
    if let Some(why) = spot.refused {
        events.push(Event::PlantRefused { cell: spot.cell, why });
        return true;
    }
    plant(world, spot.cell, events);
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// Plants a pine sapling in `cell`, which must take one, from the saplings in
/// hand, clearing any stump in its tree cell.
pub fn plant(world: &mut World, cell: Cell, events: &mut Vec<Event>) {
    let grid = trees::tree_cell(cell);
    world.stumps.retain(|stump| !stump.owns(grid));
    world.map.set(cell, SAPLING_KIND);
    world.saplings = world.saplings.saturating_sub(1);
    let id = world.ids.next_id();
    world.planted.push(Sapling {
        id,
        species: Species::Pine,
        cell,
        look: Look::of(cell),
        stage: 0,
        chops: 0,
    });
    events.push(Event::Planted {
        sapling: id,
        cell,
        left: world.saplings,
    });
}

/// The morning's growth, slept or not: each sapling grows a stage, and one that
/// has grown its mornings stands as a tree, with its id, in its cell.
pub fn grow(world: &mut World, events: &mut Vec<Event>) {
    let mornings = world.tuning.planting.grow_mornings.max(1);
    for young in &mut world.planted {
        young.stage += 1;
    }
    let (grown, young): (Vec<Sapling>, Vec<Sapling>) =
        world.planted.drain(..).partition(|young| young.stage >= mornings);
    world.planted = young;
    for young in grown {
        world.map.set(young.cell, TRUNK_KIND);
        world.trees.push(Tree {
            id: young.id,
            species: young.species,
            trunk: young.cell,
            look: young.look,
            chops: 0,
            shake: 0,
            giant: false,
        });
        events.push(Event::TreeGrown { tree: young.id });
    }
}

/// The frame of the young pine's sprite for a sapling: one a stage, the last
/// frame for every stage past them.
pub fn frame(young: &Sapling) -> u32 {
    young.stage.min(YOUNG_FRAMES - 1)
}

/// Frames of the young pine's sprite and its shadow.
pub const YOUNG_FRAMES: u32 = 4;

/// Where a sapling's sprite origin goes: where its tree's root will be.
pub fn root(map: &Map, young: &Sapling) -> Vec2 {
    trees::root_in(map, young.cell, young.look)
}

pub fn draw(young: &Sapling, map: &Map, d: &mut DrawList) {
    d.sprite("pine_young", root(map, young))
        .frame(frame(young))
        .flip_x(young.look.flip)
        .tag(SAPLING_TAG, young.id);
}

/// The saplings' shadows in `view`, drawn with the other shadows (D20).
pub fn draw_shadows(world: &World, view: Rect, d: &mut DrawList) {
    for young in &world.planted {
        let root = root(&world.map, young);
        if trees::shadow_may_show(root, view) {
            d.sprite("pine_young_shadow", root)
                .frame(frame(young))
                .blend(Blend::Darker)
                .tag(SAPLING_SHADOW_TAG, young.id);
        }
    }
}

/// The ghost of the cell ahead on the ground, a shade lighter, under the
/// figures.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(spot) = spot(world) else { return };
    let rect = world.map.cell_rect(spot.cell);
    d.rect(rect, Color::WHITE).blend(Blend::Lighter).tag(PLANT_GHOST_TAG, 0);
}

/// The length of each arm of the ghost's corners, in pixels.
pub const CORNER: f32 = 3.0;

/// The ghost's four corners, cream, or barn red where the cell is refused,
/// drawn over the figures. Corners and not a whole outline: the cell is at the
/// logger's feet, and facing up their body covers it, so an outline over them
/// would box their head and one under them would not show.
pub fn draw_ghost(world: &World, d: &mut DrawList) {
    let Some(spot) = spot(world) else { return };
    let rect = world.map.cell_rect(spot.cell);
    let color = if spot.refused.is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    let (left, top) = (rect.x, rect.y);
    let (right, bottom) = (rect.right() - 1.0, rect.bottom() - 1.0);
    for (x, y, across, down) in [
        (left, top, 1.0, 1.0),
        (right, top, -1.0, 1.0),
        (left, bottom, 1.0, -1.0),
        (right, bottom, -1.0, -1.0),
    ] {
        let arm_x = if across > 0.0 { x } else { x - CORNER + 1.0 };
        let arm_y = if down > 0.0 { y } else { y - CORNER + 1.0 };
        d.rect(Rect::new(arm_x, y, CORNER, 1.0), color).tag(PLANT_GHOST_TAG, 0);
        d.rect(Rect::new(x, arm_y, 1.0, CORNER), color).tag(PLANT_GHOST_TAG, 0);
    }
}

/// Each sapling stands on a sapling cell, alone in its tree cell, short of its
/// mornings, and every sapling cell has its sapling.
pub fn check(world: &World) -> Result<(), String> {
    let mornings = world.tuning.planting.grow_mornings.max(1);
    for (index, young) in world.planted.iter().enumerate() {
        if world.map.kind(young.cell) != Some(SAPLING_KIND) {
            return Err(format!(
                "sapling {} is on cell {}, which is {:?}",
                young.id,
                young.cell,
                world.map.kind(young.cell)
            ));
        }
        if young.chops >= world.tuning.felling.sapling_chops.max(1) {
            return Err(format!("sapling {} has taken {} chops and still stands", young.id, young.chops));
        }
        if young.stage >= mornings {
            return Err(format!("sapling {} is at stage {}, past its {mornings} mornings", young.id, young.stage));
        }
        let grid = trees::tree_cell(young.cell);
        let shared = (world.planted[..index].iter().find(|other| trees::tree_cell(other.cell) == grid))
            .map(|other| other.id)
            .or_else(|| world.trees.iter().find(|tree| tree.owns(grid)).map(|tree| tree.id));
        if let Some(other) = shared {
            return Err(format!("sapling {} shares its tree cell with {other}", young.id));
        }
    }
    let cells = trees::count_kind(&world.map, SAPLING_KIND);
    if cells != world.planted.len() {
        return Err(format!(
            "the map has {cells} sapling cells and there are {} saplings",
            world.planted.len()
        ));
    }
    Ok(())
}

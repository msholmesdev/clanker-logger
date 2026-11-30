//! Felling with the axe (D17, D18). Facing a tree in reach, `a` swings the axe:
//! each swing bites once, and holding `a` keeps swinging. A tree takes the
//! tuning's `chops`, and on the last it falls the way the logger faces, onto the
//! cells the ghost showed, leaving its stump.
//!
//! The ghost is the trunk's box on the ground, shown whenever a tree is in reach.
//! It is red when the fall is blocked: by a cell off the map, a solid cell (a
//! standing tree, a building, water), the rail line, another trunk, the logger,
//! or the cow and its sled.
//! Then the last chop is refused; the chops before it still land.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::trees::{GROUND_KIND, Stump, TRUNK_KIND};
use crate::wood::{self, RAIL_KINDS, Trunk};
use crate::{Event, Facing, Player, Tree, World};
use crate::player::{Aim, BODY_H, BODY_W, Chop};

/// How far in front of the logger's feet a trunk is in reach, in pixels.
pub const REACH: i32 = 3;

/// The tag of the ghost.
pub const GHOST_TAG: &str = "ghost";

/// The ghost's outline: cream when the way is clear, barn red when blocked.
pub const CLEAR_COLOR: Color = Color::hex(0xf2efe0);
pub const BLOCKED_COLOR: Color = Color::hex(0xd4594a);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FellingTuning {
    /// Chops of the axe that fell a pine.
    pub chops: u32,
    /// Steps of one swing of the axe, from raising it to raising it again.
    pub swing_steps: u32,
    /// The step of the swing on which the axe bites.
    pub strike_step: u32,
    /// Steps a tree shakes after a chop.
    pub shake_steps: u32,
}

/// What stops a tree falling one way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Blocker {
    /// The trunk would reach past the map's edge.
    Edge,
    /// A solid cell: a standing tree, a building or water.
    Solid { cell: Cell },
    /// The rail line, its rails or its ballast.
    Rail { cell: Cell },
    /// Another felled trunk.
    Trunk { cell: Cell, trunk: u32 },
    /// The logger's own body.
    Logger { cell: Cell },
    /// The cow or its sled.
    Cow { cell: Cell },
}

/// Where a tree would fall one way: the box the trunk would lie in, its cells,
/// and what blocks it, if anything.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub tree: u32,
    pub toward: Facing,
    pub rect: Rect,
    pub cells: Vec<Cell>,
    pub blocked: Option<Blocker>,
}

/// Where `tree` would fall `toward`, and whether it may.
pub fn preview(
    tree: &Tree,
    toward: Facing,
    map: &Map,
    trunks: &[Trunk],
    player: &Player,
) -> Preview {
    let length = tree.length();
    let cells = wood::cells_of(map, tree.trunk, toward, length);
    let count = wood::cell_count(map, toward, length);
    let blocked = blocker(map, &cells, count, trunks, Some(player.body.rect()));
    Preview {
        tree: tree.id,
        toward,
        rect: wood::footprint(map, tree.trunk, toward, length),
        cells,
        blocked,
    }
}

/// What blocks a trunk from lying on `cells`, which would be `count` were none
/// off the map: the map's edge, a solid cell, the rail line, another trunk, or
/// `body`, the logger's, if given. The first in the order of `cells`.
pub fn blocker(
    map: &Map,
    cells: &[Cell],
    count: u32,
    trunks: &[Trunk],
    body: Option<Rect>,
) -> Option<Blocker> {
    if cells.len() as u32 != count {
        return Some(Blocker::Edge);
    }
    let lying: Vec<(u32, Vec<Cell>)> = (trunks.iter())
        .map(|trunk| (trunk.id, trunk.cells(map)))
        .collect();
    cells.iter().find_map(|&cell| match map.kind(cell) {
        None => Some(Blocker::Edge),
        Some(_) if map.is_solid(cell) => Some(Blocker::Solid { cell }),
        Some(kind) if RAIL_KINDS.contains(&kind) => Some(Blocker::Rail { cell }),
        Some(_) => (lying.iter())
            .find(|(_, on)| on.contains(&cell))
            .map(|(trunk, _)| Blocker::Trunk { cell, trunk: *trunk })
            .or_else(|| {
                body.filter(|body| map.cell_rect(cell).overlaps(*body))
                    .map(|_| Blocker::Logger { cell })
            }),
    })
}

/// The box in front of the logger's feet the way they face, `REACH` deep.
pub fn reach(player: &Player) -> Rect {
    let body = player.body;
    let (x, y) = (body.x as f32, body.y as f32);
    let (w, h, r) = (BODY_W as f32, BODY_H as f32, REACH as f32);
    match player.facing {
        Facing::Up => Rect::new(x, y - r, w, r),
        Facing::Down => Rect::new(x, y + h, w, r),
        Facing::Left => Rect::new(x - r, y, r, h),
        Facing::Right => Rect::new(x + w, y, r, h),
    }
}

/// The index of the standing tree in reach, if any: of the trunk cells in front
/// of the logger, the one nearest the middle of their feet across the way they
/// face, ties to the first in reading order.
pub fn target(player: &Player, map: &Map, trees: &[Tree]) -> Option<usize> {
    let feet = player.body.center();
    let across = |cell: Cell| {
        let center = map.cell_rect(cell).center();
        if player.facing.is_across() {
            (center.y - feet.y).abs()
        } else {
            (center.x - feet.x).abs()
        }
    };
    let mut best: Option<(f32, Cell)> = None;
    for (cell, kind) in map.cells_in(reach(player)) {
        if kind == TRUNK_KIND && best.is_none_or(|(off, _)| across(cell) < off) {
            best = Some((across(cell), cell));
        }
    }
    let (_, cell) = best?;
    trees.iter().position(|tree| tree.trunk == cell)
}

/// Where `tree` would fall `toward` in `world`: its `preview`, which the cow
/// and its sled block too.
pub fn fall(world: &World, tree: &Tree, toward: Facing) -> Preview {
    let mut fall = preview(tree, toward, &world.map, &world.trunks, &world.player);
    if fall.blocked.is_none() {
        fall.blocked = crate::cow::in_the_way(world, &fall.cells).map(|cell| Blocker::Cow { cell });
    }
    fall
}

/// The preview of the tree in reach, the way the logger faces.
pub fn ghost(world: &World) -> Option<Preview> {
    let index = target(&world.player, &world.map, &world.trees)?;
    Some(fall(world, &world.trees[index], world.player.facing))
}

/// One step of felling: the swing under way goes on, its chop lands on its
/// strike step, and a held `a` facing a tree starts the next. Returns whether
/// the logger is swinging, and so stands still, this step.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let tuning = world.tuning.felling.clone();
    if let Some(chop) = world.player.chop.as_mut() {
        chop.step += 1;
        if chop.step == tuning.strike_step {
            chop.struck = true;
            if let Aim::Tree(tree) = chop.at {
                strike(world, tree, &tuning, events);
            }
        }
        let chop = world.player.chop.as_mut().expect("the swing goes on");
        if chop.step < tuning.swing_steps.max(1) {
            return true;
        }
        world.player.chop = None;
    }
    if !input.a {
        return false;
    }
    let Some(index) = target(&world.player, &world.map, &world.trees) else {
        return false;
    };
    let tree = &world.trees[index];
    if tree.chops + 1 >= tuning.chops && fall(world, tree, world.player.facing).blocked.is_some() {
        if input.newly_pressed(&world.prev_input).a {
            events.push(Event::FellRefused { tree: tree.id, toward: world.player.facing });
        }
        return false;
    }
    world.player.chop = Some(Chop {
        at: Aim::Tree(tree.id),
        step: 0,
        struck: false,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// The axe bites tree `id`: a chop, and on the last the fall, unless the way
/// it would fall has been blocked since the swing began.
fn strike(world: &mut World, id: u32, tuning: &FellingTuning, events: &mut Vec<Event>) {
    let Some(index) = world.trees.iter().position(|tree| tree.id == id) else {
        return;
    };
    let toward = world.player.facing;
    let tree = &world.trees[index];
    if tree.chops + 1 >= tuning.chops && fall(world, tree, toward).blocked.is_some() {
        events.push(Event::FellRefused { tree: id, toward });
        return;
    }
    let tree = &mut world.trees[index];
    tree.chops += 1;
    tree.shake = tuning.shake_steps;
    events.push(Event::Chopped { tree: id, chops: tree.chops });
    if tree.chops >= tuning.chops {
        fell(world, index, toward, events);
    }
}

/// Fells the tree at `index` `toward`, whatever its chops: it becomes a trunk
/// lying that way and a stump in its cell, whose map cell is ground again. The
/// way must be clear.
pub fn fell(world: &mut World, index: usize, toward: Facing, events: &mut Vec<Event>) {
    let tree = world.trees.remove(index);
    world.map.set(tree.trunk, GROUND_KIND);
    world.stumps.push(Stump::of(&tree));
    let trunk = Trunk {
        id: world.ids.next_id(),
        species: tree.species,
        tree: tree.id,
        base: tree.trunk,
        toward,
        offset: 0,
        half_meters: tree.length(),
        crown: true,
    };
    events.push(Event::TreeFelled {
        tree: tree.id,
        trunk: trunk.id,
        toward,
        meters: trunk.meters(),
    });
    world.trunks.push(trunk);
}

/// The ghost of the fall of the tree in reach, on the ground: the trunk's box a
/// shade lighter on what is under it. Drawn under the figures, so the tree being
/// chopped stands over it.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(ghost) = ghost(world) else { return };
    d.rect(ghost.rect, Color::WHITE)
        .blend(Blend::Lighter)
        .tag(GHOST_TAG, ghost.tree);
}

/// The ghost's outline, cream, or barn red when the way is blocked: drawn over
/// the figures, so it shows through the canopies.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(ghost) = ghost(world) else { return };
    let color = if ghost.blocked.is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    d.rect_outline(ghost.rect, color).tag(GHOST_TAG, ghost.tree);
}

/// The box of reach, in the debug layer.
pub fn draw_debug(player: &Player, d: &mut DrawList) {
    d.debug().rect_outline(reach(player), Color::YELLOW);
}

/// A swing is on a step of the swing, and one at a tree is at a standing tree.
pub fn check(world: &World) -> Result<(), String> {
    let Some(chop) = world.player.chop else { return Ok(()) };
    if chop.step > world.tuning.felling.swing_steps {
        return Err(format!(
            "the swing at {:?} is at step {}, past the swing's {}",
            chop.at, chop.step, world.tuning.felling.swing_steps
        ));
    }
    if let Aim::Tree(id) = chop.at
        && !chop.struck
        && !world.trees.iter().any(|tree| tree.id == id)
    {
        return Err(format!("the swing is at tree {id}, which is not standing"));
    }
    Ok(())
}

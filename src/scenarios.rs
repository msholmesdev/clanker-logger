//! The starts that tests and `sim` begin from, named by the tuning's `start`:
//! `cargo sim run --set start=by_tree`. Each sets up a small moment on the map.

use engine::prelude::*;

use crate::player::{BODY_H, BODY_W};
use crate::{Facing, Player, World, felling, map_rect};

/// Every start there is.
pub const STARTS: [&str; 6] = [
    "clearing",
    "by_tree",
    "behind_tree",
    "ready_to_fell",
    "fell_blocked",
    "tree_felled",
];

/// Sets up the start named `name` on a world just made. Panics on a name it does
/// not know, with the names it does.
pub fn build(world: &mut World, name: &str) {
    match name {
        // The map's start, in front of the warehouse door.
        "clearing" => {}
        // Facing a tree from the south, one free cell between them.
        "by_tree" => {
            let trunk = world.trees[tree_near_start(world)].trunk;
            let feet_cell = Cell::new(trunk.col, trunk.row + 2);
            world.player = Player::on_cell(&world.map, feet_cell);
            world.player.facing = crate::Facing::Up;
        }
        // Behind a tree, to its north, one free cell between them.
        "behind_tree" => {
            let trunk = world.trees[tree_near_start(world)].trunk;
            let feet_cell = Cell::new(trunk.col, trunk.row - 2);
            world.player = Player::on_cell(&world.map, feet_cell);
        }
        // In reach of a tree, facing up at it, with the way north clear.
        "ready_to_fell" => {
            let index = tree_to_fell(world, Facing::Up, true).expect("a tree to fell north");
            world.player = stand_by(world, index, Facing::Up);
        }
        // In reach of a tree, facing up at it, with the way north blocked.
        "fell_blocked" => {
            let index = tree_to_fell(world, Facing::Up, false).expect("a blocked tree");
            world.player = stand_by(world, index, Facing::Up);
        }
        // Just after felling that tree of `ready_to_fell`: its trunk lies north
        // of its stump, and the logger stands where they swung.
        "tree_felled" => {
            build(world, "ready_to_fell");
            let index = felling::target(&world.player, &world.map, &world.trees)
                .expect("the tree is in reach");
            felling::fell(world, index, Facing::Up, &mut Vec::new());
        }
        other => panic!(
            "no start `{other}`; the starts are {}",
            STARTS.join(", ")
        ),
    }
}

/// The index of the standing tree nearest the map's start with two free cells
/// above and below its trunk, so the logger can stand there; ties go to the
/// lower id. Panics if no tree has them.
pub fn tree_near_start(world: &World) -> usize {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let free = |col: u32, row: u32| !world.map.is_solid(Cell::new(col, row));
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    (world.trees.iter().enumerate())
        .filter(|(_, tree)| {
            let Cell { col, row } = tree.trunk;
            row >= 2
                && row + 2 < world.map.height()
                && [row - 2, row - 1, row + 1, row + 2]
                    .iter()
                    .all(|&r| free(col, r))
        })
        .min_by_key(|(_, tree)| (distance(tree.trunk), tree.id))
        .map(|(index, _)| index)
        .expect("a tree with room round it")
}

/// The logger standing flush against the trunk of tree `index`, on its far side
/// from `toward`, facing `toward`, so the tree is in reach.
pub fn stand_by(world: &World, index: usize, toward: Facing) -> Player {
    let trunk = world.map.cell_rect(world.trees[index].trunk);
    let (cx, bottom) = (trunk.center().x as i32, trunk.bottom() as i32);
    let feet = match toward {
        Facing::Up => (cx, bottom + BODY_H),
        Facing::Down => (cx, trunk.y as i32),
        Facing::Left => (trunk.right() as i32 + BODY_W / 2, bottom - 2),
        Facing::Right => (trunk.x as i32 - BODY_W + BODY_W / 2, bottom - 2),
    };
    let mut player = Player::standing_at(feet);
    player.facing = toward;
    player
}

/// Whether the logger could stand at `player`: on the map, on no solid cell.
pub fn can_stand(world: &World, player: &Player) -> bool {
    let rect = player.body.rect();
    map_rect(&world.map).contains_rect(rect) && !world.map.blocks(rect)
}

/// Whether no standing tree but the one at `trunk`, within 2 rows below their
/// feet and a column either side, would hide `player`, so a shot shows the
/// swing. Felling down, the tree being felled hides them all the same, and their
/// cap shows.
fn in_the_open(world: &World, player: &Player, trunk: Cell) -> bool {
    let feet = player.feet();
    let below = Rect::new(feet.x - 8.0, feet.y, 16.0, 16.0);
    (world.map.cells_in(below).iter())
        .all(|(cell, kind)| *kind != crate::trees::TRUNK_KIND || *cell == trunk)
}

/// The index of the standing tree nearest the map's start that the logger can
/// stand by in the open to fell `toward`, and whose fall that way is clear, or blocked when
/// `clear` is false; ties go to the lower id.
pub fn tree_to_fell(world: &World, toward: Facing, clear: bool) -> Option<usize> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    (0..world.trees.len())
        .filter(|&index| {
            let player = stand_by(world, index, toward);
            let tree = &world.trees[index];
            can_stand(world, &player)
                && in_the_open(world, &player, tree.trunk)
                && felling::target(&player, &world.map, &world.trees) == Some(index)
                && felling::preview(tree, toward, &world.map, &world.trunks, &player)
                    .blocked
                    .is_none()
                    == clear
        })
        .min_by_key(|&index| (distance(world.trees[index].trunk), world.trees[index].id))
}

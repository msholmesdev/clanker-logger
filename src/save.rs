//! Saving (D29): the morning that sleep brings saves the game, and a launch
//! loads it (the engine's A115). The save is `Kept`, what a player expects back:
//! the day, the money, the stock, the board, what was bought, the saplings in
//! hand, the woods as they were left (the map's pines felled, the pines grown
//! from saplings, the stumps, the saplings growing, and the trunks and pieces
//! lying on the ground), the log on the cow's sled, the pieces on the truck's
//! bed, and where ids go on.
//!
//! A load wakes the logger at home on that morning: a fresh world, the map's
//! start, not the tuning's, with the kept parts put back. What is not kept starts
//! as a new game does: the logger in front of the warehouse's door, the cow and
//! the truck, if bought, standing in the yard, and the line with its first train
//! due.

use std::collections::BTreeSet;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::planting::SAPLING_KIND;
use crate::trees::{self, GROUND_KIND, TRUNK_KIND};
use crate::{Event, Item, Look, Order, Piece, Sapling, Species, Stump, Tree, Trunk, Tuning, World, cow, truck};

/// What a save means. A change to what a field means bumps it, and `load`
/// converts from the old.
pub const VERSION: u32 = 1;

/// The start a load builds its fresh world from: the map's own, whatever the
/// tuning says, so a scenario's setup never mixes with a save.
pub const LOAD_START: &str = "clearing";

/// What the game keeps between launches. Every field has a default, so a save
/// that lacks one, written before it was added, still loads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub version: u32,
    /// The day the logger wakes to, from 1.
    pub day: u32,
    pub money: u32,
    pub stock: Vec<Piece>,
    /// The board, a row each.
    pub orders: Vec<Order>,
    pub bought: Vec<Item>,
    /// Saplings bought and not yet planted.
    pub saplings: u32,
    /// The trunk cells of the map's pines that no longer stand.
    pub felled: Vec<Cell>,
    /// The pines grown from saplings, in the order they grew.
    pub grown: Vec<Grown>,
    pub stumps: Vec<Stump>,
    /// The saplings growing.
    pub planted: Vec<Sapling>,
    /// The trunks and pieces lying on the ground.
    pub trunks: Vec<Trunk>,
    /// The log on the cow's sled.
    pub sled: Option<Piece>,
    /// The pieces on the truck's bed (D39).
    pub truck: Vec<Piece>,
    /// The next id to give out, past every id above.
    pub next_id: u32,
}

impl Default for Kept {
    /// A new game's: day 1 and nothing else.
    fn default() -> Self {
        Kept {
            version: VERSION,
            day: 1,
            money: 0,
            stock: Vec::new(),
            orders: Vec::new(),
            bought: Vec::new(),
            saplings: 0,
            felled: Vec::new(),
            grown: Vec::new(),
            stumps: Vec::new(),
            planted: Vec::new(),
            trunks: Vec::new(),
            sled: None,
            truck: Vec::new(),
            next_id: 0,
        }
    }
}

/// A standing tree that was not on the map: planted and grown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grown {
    pub id: u32,
    pub species: Species,
    /// The map cell its trunk stands on.
    pub cell: Cell,
}

/// Whether an event saves: the morning sleep brings, once the night's
/// bookkeeping is done.
pub fn saves(event: &Event) -> bool {
    matches!(event, Event::Morning { slept: true, .. })
}

/// The map's pines as a new game has them, with their ids.
fn map_trees(map: &Map) -> Vec<Tree> {
    trees::from_map(map, &mut Ids::new())
}

/// What `world` keeps.
pub fn kept(world: &World) -> Kept {
    let originals = map_trees(&world.map);
    let original = |tree: &Tree| originals.iter().any(|map| map.id == tree.id && map.trunk == tree.trunk);
    let standing: BTreeSet<u32> = (world.trees.iter()).filter(|tree| original(tree)).map(|tree| tree.id).collect();
    Kept {
        version: VERSION,
        day: world.clock.day,
        money: world.money,
        stock: world.stock.clone(),
        orders: world.orders.clone(),
        bought: world.bought.clone(),
        saplings: world.saplings,
        felled: (originals.iter()).filter(|tree| !standing.contains(&tree.id)).map(|tree| tree.trunk).collect(),
        grown: (world.trees.iter())
            .filter(|tree| !original(tree))
            .map(|tree| Grown {
                id: tree.id,
                species: tree.species,
                cell: tree.trunk,
            })
            .collect(),
        stumps: world.stumps.clone(),
        planted: world.planted.clone(),
        trunks: world.trunks.clone(),
        sled: world.cow.as_ref().and_then(|cow| cow.load.clone()),
        truck: world.truck.as_ref().map(|truck| truck.load.clone()).unwrap_or_default(),
        next_id: world.ids.count(),
    }
}

/// The world from a save: a new game at the map's start with the kept parts put
/// back, waking on the morning of the kept day.
pub fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<World, String> {
    let kept: Kept = save.read()?;
    if kept.version > VERSION {
        return Err(format!(
            "the save is of version {}, newer than this game's {VERSION}",
            kept.version
        ));
    }
    let start = tuning.start.clone();
    let mut world = World::new(
        seed,
        Tuning {
            start: LOAD_START.to_string(),
            ..tuning
        },
    );
    world.tuning.start = start;

    // The woods: clear every tree and sapling off the map, then stand the kept ones.
    for cell in (world.trees.iter().map(|tree| tree.trunk)).chain(world.planted.iter().map(|young| young.cell)) {
        world.map.set(cell, GROUND_KIND);
    }
    let felled: BTreeSet<Cell> = kept.felled.iter().copied().collect();
    world.trees = map_trees(&world.map)
        .into_iter()
        .filter(|tree| !felled.contains(&tree.trunk))
        .chain(kept.grown.iter().map(|grown| Tree {
            id: grown.id,
            species: grown.species,
            trunk: grown.cell,
            look: Look::of(grown.cell),
            chops: 0,
            shake: 0,
        }))
        .collect();
    for tree in &world.trees {
        world.map.set(tree.trunk, TRUNK_KIND);
    }
    for young in &kept.planted {
        world.map.set(young.cell, SAPLING_KIND);
    }
    world.planted = kept.planted;
    world.stumps = kept.stumps;
    world.trunks = kept.trunks;

    world.clock.day = kept.day.max(1);
    world.money = kept.money;
    world.stock = kept.stock;
    world.orders = kept.orders;
    world.bought = kept.bought;
    world.saplings = kept.saplings;
    world.cow = None;
    cow::arrive(&mut world);
    if let Some(cow) = &mut world.cow {
        cow.load = kept.sled;
    }
    world.truck = None;
    truck::arrive(&mut world);
    if let Some(truck) = &mut world.truck {
        truck.load = kept.truck;
    }
    while world.ids.count() < kept.next_id {
        world.ids.next_id();
    }
    Ok(world)
}

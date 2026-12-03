//! The warehouse's stock and its drop zone (D5, D24). The drop zone is a patch of
//! the yard right below the door, outlined on the ground. Carrying a piece in it,
//! `a` puts the piece into stock, which holds up to its `capacity`, the tuning's
//! and what the shop's bigger warehouse adds, in pieces of any length; a full
//! warehouse refuses it. The stock shows as a woodpile beside the warehouse, in
//! stacks of `PILE_ROWS`. With empty hands, `a` in the zone opens the menu
//! (`menu`), where orders take the stock.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::wood::{self, Look};
use crate::{Event, Facing, Item, World, shop};

/// The tags of the drop zone's outline and of each piece of the woodpile, by
/// the piece's id.
pub const ZONE_TAG: &str = "drop_zone";
pub const PILE_TAG: &str = "stock";

/// The tags of the warehouse's sprite and of its shadow.
pub const WAREHOUSE_TAG: &str = "warehouse";
pub const WAREHOUSE_SHADOW_TAG: &str = "warehouse_shadow";

/// How far down and right of the warehouse its shadow, its own sprite drawn
/// darker, falls (D20).
pub const WAREHOUSE_SHADOW: Vec2 = vec2(4.0, 3.0);

/// The drop zone in cells from the warehouse's spawn, its footprint's
/// bottom-left cell: right below the door, 4 cells wide and 2 deep.
pub const ZONE_CELLS: (u32, u32, u32, u32) = (1, 1, 4, 2);

/// The zone's outline, the yellow of a painted line.
pub const ZONE_COLOR: Color = Color::hex(0xe8b83f);

/// Pieces in a stack of the woodpile, how far above each other they lie, and
/// where the first stack's bottom piece's butt is from the warehouse's base,
/// right of the building on the yard.
pub const PILE_ROWS: usize = 6;
pub const PILE_STEP: f32 = 4.0;
pub const PILE_AT: Vec2 = vec2(52.0, -4.0);
/// How far right of a stack the next one starts.
pub const PILE_GAP: f32 = 20.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarehouseTuning {
    /// Pieces the stock holds, before the shop's bigger warehouse.
    pub capacity: u32,
}

/// Pieces the stock holds now.
pub fn capacity(world: &World) -> u32 {
    let more = if shop::owned(world, Item::Capacity) { world.tuning.shop.capacity_add } else { 0 };
    world.tuning.warehouse.capacity + more
}

/// The drop zone's box in the world.
pub fn drop_zone(map: &Map, warehouse: Cell) -> Rect {
    let (dc, dr, w, h) = ZONE_CELLS;
    let first = map.cell_rect(Cell::new(warehouse.col + dc, warehouse.row + dr));
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// Whether the middle of the logger's feet is in the drop zone.
pub fn in_zone(world: &World) -> bool {
    drop_zone(&world.map, world.warehouse).contains(world.player.body.rect().center())
}

/// Puts the piece carried, or else the log on the sled of a cow being led, into
/// stock, or refuses it when the stock is full.
pub fn deliver(world: &mut World, events: &mut Vec<Event>) {
    let Some(id) = crate::haul::put_piece(world).map(|piece| piece.id) else { return };
    if world.stock.len() as u32 >= capacity(world) {
        events.push(Event::StockFull { piece: id });
        return;
    }
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let Some(piece) = carried.or(sled) else { return };
    events.push(Event::Delivered {
        piece: piece.id,
        stock: world.stock.len() as u32 + 1,
    });
    world.stock.push(piece);
}

/// The drop zone's outline on the ground, its top edge `ZONE_INSET` lower than
/// the zone's, clear of the warehouse's bottom rows, which are drawn over it.
pub fn draw_zone(world: &World, d: &mut DrawList) {
    let zone = drop_zone(&world.map, world.warehouse);
    let outline = Rect::new(zone.x, zone.y + ZONE_INSET, zone.w, zone.h - ZONE_INSET);
    d.rect_outline(outline, ZONE_COLOR).tag(ZONE_TAG, 0);
}

/// How far below the zone's top its outline's top edge is drawn.
pub const ZONE_INSET: f32 = 3.0;

/// The warehouse's sprite, its origin at its base, and the workshop's lean-to
/// against it once owned (D53).
pub fn draw(world: &World, d: &mut DrawList) {
    d.sprite("warehouse", world.warehouse_base()).tag(WAREHOUSE_TAG, 0);
    crate::workshop::draw(world, d);
}

/// The warehouse's shadow: its own sprite, `WAREHOUSE_SHADOW` down and right,
/// drawn darker with the other shadows.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    d.sprite("warehouse", world.warehouse_base() + WAREHOUSE_SHADOW)
        .blend(Blend::Darker)
        .tag(WAREHOUSE_SHADOW_TAG, 0);
    crate::workshop::draw_shadow(world, d);
}

/// The stock as a woodpile beside the warehouse, flat on the ground: each piece
/// lying across, butts to the left, stacked upward in stacks of `PILE_ROWS`.
pub fn draw_pile(world: &World, d: &mut DrawList) {
    let base = world.warehouse_base() + PILE_AT;
    for (index, piece) in world.stock.iter().enumerate() {
        let stack = (index / PILE_ROWS) as f32;
        let row = (index % PILE_ROWS) as f32;
        let butt = base + vec2(stack * PILE_GAP, -row * PILE_STEP);
        wood::draw_log(&Look::of(piece), butt, Facing::Right, (PILE_TAG, piece.id), d);
    }
}

/// The stock holds no more than its capacity.
pub fn check(world: &World) -> Result<(), String> {
    let capacity = capacity(world);
    if world.stock.len() as u32 > capacity {
        return Err(format!("{} pieces in stock, over its {capacity}", world.stock.len()));
    }
    Ok(())
}

//! The orders board, scrap and money (D16, D26). The board holds the tuning's
//! `slots` orders, each for a count of pieces of one species and one length, at
//! a pay. An order is filled all at once, from the menu, when the stock holds
//! its whole count: the first such pieces leave the stock, the pay is added to
//! the money, and a new order takes its row at once, drawn from the state's
//! `Rng`, of a length no other order on the board asks for. The morning after
//! sleep, the order that has waited longest is replaced the same way (D29).
//!
//! Any piece in stock sells as scrap, one at a time, at the scrap rate a meter.
//!
//! The board asks for pine until a maple piece first reaches stock (D47); from
//! then on a new order is maple one time in `maple_one_in`, by the same `Rng`,
//! which is drawn once more only then.

use serde::{Deserialize, Serialize};

use crate::wood::Piece;
use crate::{Event, Species, World};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrdersTuning {
    /// Orders on the board.
    pub slots: u32,
    /// The lengths an order may ask for, in meters, each a whole number of half
    /// meters.
    pub lengths: Vec<f32>,
    /// The fewest and most pieces an order asks for.
    pub count_min: u32,
    pub count_max: u32,
    /// What an order pays for a meter of pine.
    pub pine_pay_per_m: u32,
    /// What a meter of pine sells for as scrap.
    pub pine_scrap_per_m: u32,
    /// What an order pays for a meter of maple, and what a meter of it sells
    /// for as scrap (D47).
    pub maple_pay_per_m: u32,
    pub maple_scrap_per_m: u32,
    /// Once maple is known, a new order asks for it one time in this many.
    pub maple_one_in: u32,
}

impl OrdersTuning {
    /// What an order pays for `count` pieces of `species`, `half_meters` long,
    /// rounded down to a dollar.
    pub fn pay(&self, species: Species, half_meters: u32, count: u32) -> u32 {
        let per_m = match species {
            Species::Pine => self.pine_pay_per_m,
            Species::Maple => self.maple_pay_per_m,
        };
        count * half_meters * per_m / 2
    }

    /// What a piece of `species`, `half_meters` long, sells for as scrap,
    /// rounded down to a dollar.
    pub fn scrap(&self, species: Species, half_meters: u32) -> u32 {
        let per_m = match species {
            Species::Pine => self.pine_scrap_per_m,
            Species::Maple => self.maple_scrap_per_m,
        };
        half_meters * per_m / 2
    }

    /// The lengths an order may ask for, in half meters, as listed.
    pub fn half_meters(&self) -> Vec<u32> {
        (self.lengths.iter())
            .map(|meters| (meters * 2.0).round().max(1.0) as u32)
            .collect()
    }
}

/// An order on the board: `count` pieces of `species`, each `half_meters` long,
/// for `pay` dollars.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub id: u32,
    pub species: Species,
    pub half_meters: u32,
    pub count: u32,
    pub pay: u32,
}

impl Order {
    /// An order at the tuning's pay.
    pub fn new(id: u32, species: Species, half_meters: u32, count: u32, tuning: &OrdersTuning) -> Order {
        Order {
            id,
            species,
            half_meters,
            count,
            pay: tuning.pay(species, half_meters, count),
        }
    }

    /// Whether `piece` is one it asks for.
    pub fn takes(&self, piece: &Piece) -> bool {
        piece.species == self.species && piece.half_meters == self.half_meters
    }

    /// How many of the pieces it asks for are in `stock`, at most its count.
    pub fn have(&self, stock: &[Piece]) -> u32 {
        (stock.iter().filter(|piece| self.takes(piece)).count() as u32).min(self.count)
    }
}

/// A new order, drawn from the state's `Rng`: of a length no order on the board
/// asks for, nor `not`, if the tuning lists such a length, and of any it lists
/// otherwise. None if it lists no length.
fn draw_order(world: &mut World, not: Option<u32>) -> Option<Order> {
    let tuning = world.tuning.orders.clone();
    let lengths = tuning.half_meters();
    let taken = |half: &u32| {
        Some(*half) == not || world.orders.iter().any(|order| order.half_meters == *half)
    };
    let fresh: Vec<u32> = lengths.iter().copied().filter(|half| !taken(half)).collect();
    let from = if fresh.is_empty() { lengths } else { fresh };
    if from.is_empty() {
        return None;
    }
    let half_meters = from[world.rng.index(from.len())];
    let low = tuning.count_min.max(1);
    let high = tuning.count_max.max(low);
    let count = world.rng.range_i32(low as i32, high as i32 + 1) as u32;
    let maple = world.known.contains(&Species::Maple) && world.rng.index(tuning.maple_one_in.max(1) as usize) == 0;
    let species = if maple { Species::Maple } else { Species::Pine };
    Some(Order::new(world.ids.next_id(), species, half_meters, count, &tuning))
}

/// Learns each species in stock that the board did not know (D47).
pub fn learn(world: &mut World) {
    for piece in &world.stock {
        if !world.known.contains(&piece.species) {
            world.known.push(piece.species);
        }
    }
}

/// Learns the species in stock, then brings the board to the tuning's `slots`
/// orders: new ones on the end, or the last ones off it.
pub fn top_up(world: &mut World) {
    learn(world);
    let slots = world.tuning.orders.slots as usize;
    world.orders.truncate(slots);
    while world.orders.len() < slots {
        let Some(order) = draw_order(world, None) else { return };
        world.orders.push(order);
    }
}

/// Fills the order in row `index` of the board, if the stock holds its count:
/// its pieces, the first in stock, leave it, its pay is added to the money, and
/// a new order takes its row. Short, it is refused. Returns whether it filled.
pub fn fill(world: &mut World, index: usize, events: &mut Vec<Event>) -> bool {
    let Some(order) = world.orders.get(index).cloned() else {
        return false;
    };
    let have = order.have(&world.stock);
    if have < order.count {
        events.push(Event::OrderRefused {
            order: order.id,
            short: order.count - have,
        });
        return false;
    }
    let mut left = order.count;
    world.stock.retain(|piece| {
        let take = left > 0 && order.takes(piece);
        left -= u32::from(take);
        !take
    });
    world.money = world.money.saturating_add(order.pay);
    events.push(Event::OrderFilled {
        order: order.id,
        pay: order.pay,
        money: world.money,
    });
    world.orders.remove(index);
    if let Some(next) = draw_order(world, Some(order.half_meters)) {
        world.orders.insert(index, next);
    }
    true
}

/// The morning's bookkeeping after sleep (D29): the order that has waited
/// longest, the lowest id, leaves the board, and a new one takes its row.
pub fn rotate(world: &mut World, events: &mut Vec<Event>) {
    let Some(index) = (world.orders.iter().enumerate())
        .min_by_key(|(_, order)| order.id)
        .map(|(index, _)| index)
    else {
        return;
    };
    let order = world.orders.remove(index);
    events.push(Event::OrderRotated { order: order.id });
    if let Some(next) = draw_order(world, Some(order.half_meters)) {
        world.orders.insert(index, next);
    }
}

/// The stock by kind: each species and length in it, shortest first, with how
/// many pieces of it there are. The rows of the menu's stock.
pub fn kinds(stock: &[Piece]) -> Vec<(Species, u32, u32)> {
    let mut kinds: Vec<(Species, u32, u32)> = Vec::new();
    for piece in stock {
        match (kinds.iter_mut()).find(|(species, half, _)| (*species, *half) == (piece.species, piece.half_meters)) {
            Some((_, _, count)) => *count += 1,
            None => kinds.push((piece.species, piece.half_meters, 1)),
        }
    }
    kinds.sort();
    kinds
}

/// Whether an order on the board asks for pieces of `species`, `half_meters`
/// long.
pub fn wanted(orders: &[Order], species: Species, half_meters: u32) -> bool {
    (orders.iter()).any(|order| order.species == species && order.half_meters == half_meters)
}

/// Sells the piece of `species`, `half_meters` long, that came into stock last,
/// as scrap. Returns whether there was one.
pub fn sell_scrap(world: &mut World, species: Species, half_meters: u32, events: &mut Vec<Event>) -> bool {
    let Some(index) = (world.stock.iter())
        .rposition(|piece| piece.species == species && piece.half_meters == half_meters)
    else {
        return false;
    };
    let piece = world.stock.remove(index);
    let pay = world.tuning.orders.scrap(species, half_meters);
    world.money = world.money.saturating_add(pay);
    events.push(Event::ScrapSold {
        piece: piece.id,
        pay,
        money: world.money,
    });
    true
}

/// The board holds no more orders than its slots, each for at least one piece
/// of some length, and each with an id of its own.
pub fn check(world: &World) -> Result<(), String> {
    let slots = world.tuning.orders.slots;
    if world.orders.len() as u32 > slots {
        return Err(format!("{} orders on a board of {slots}", world.orders.len()));
    }
    for (index, order) in world.orders.iter().enumerate() {
        if order.count == 0 || order.half_meters == 0 {
            return Err(format!(
                "order {} asks for {} pieces of {} half meters",
                order.id, order.count, order.half_meters
            ));
        }
        if world.orders[..index].iter().any(|other| other.id == order.id) {
            return Err(format!("two orders have the id {}", order.id));
        }
        if order.species != Species::Pine && !world.known.contains(&order.species) {
            return Err(format!("order {} asks for {} before any reached stock", order.id, order.species.name()));
        }
    }
    Ok(())
}

//! The shop (D5, D26): what the warehouse sells, each bought once with the
//! money orders and scrap bring. The cow and its sled is the first item; it is
//! only owned until M6 builds it. A bigger warehouse adds to the stock's
//! capacity. A purchase without the money is refused.

use serde::{Deserialize, Serialize};

use crate::{Event, World};

/// Something the shop sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// The cow and its sled, which drags a whole log (M6).
    Cow,
    /// A bigger warehouse: `capacity_add` more pieces of stock.
    Capacity,
}

impl Item {
    /// Every item, in the order the shop lists them.
    pub const ALL: [Item; 2] = [Item::Cow, Item::Capacity];

    /// Its price.
    pub fn price(self, tuning: &ShopTuning) -> u32 {
        match self {
            Item::Cow => tuning.cow_price,
            Item::Capacity => tuning.capacity_price,
        }
    }

    /// Its name in the shop's list.
    pub fn name(self, tuning: &ShopTuning) -> String {
        match self {
            Item::Cow => "Cow and sled".to_string(),
            Item::Capacity => format!("Bigger warehouse +{}", tuning.capacity_add),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopTuning {
    /// The price of the cow and its sled.
    pub cow_price: u32,
    /// The price of the bigger warehouse, and the pieces of stock it adds.
    pub capacity_price: u32,
    pub capacity_add: u32,
}

/// Whether `item` has been bought.
pub fn owned(world: &World, item: Item) -> bool {
    world.bought.contains(&item)
}

/// Buys `item`, taking its price from the money, or refuses for want of it.
/// Nothing happens to one already owned. Returns whether it was bought.
pub fn buy(world: &mut World, item: Item, events: &mut Vec<Event>) -> bool {
    if owned(world, item) {
        return false;
    }
    let price = item.price(&world.tuning.shop);
    if world.money < price {
        events.push(Event::PurchaseRefused {
            item,
            price,
            money: world.money,
        });
        return false;
    }
    world.money -= price;
    world.bought.push(item);
    crate::cow::arrive(world);
    events.push(Event::Bought {
        item,
        price,
        money: world.money,
    });
    true
}

/// Nothing is owned twice.
pub fn check(world: &World) -> Result<(), String> {
    for (index, item) in world.bought.iter().enumerate() {
        if world.bought[..index].contains(item) {
            return Err(format!("{item:?} was bought twice"));
        }
    }
    Ok(())
}

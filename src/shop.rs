//! The shop (D5, D26): what the warehouse sells with the money orders and
//! scrap bring. The cow and its sled, a bigger warehouse, which adds to the
//! stock's capacity, the bow saw and the chainsaw (D34) and the small truck
//! (D39) are each bought
//! once; saplings, by the bundle, as often as there is money (D31). A purchase
//! without the money is refused. The chainsaw is on sale only once the bow saw
//! is owned: till then the shop does not list it.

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
    /// A bundle of `saplings_bundle` pine saplings, to plant (D31).
    Saplings,
    /// The bow saw, which cuts at the mark faster than the axe (D34).
    BowSaw,
    /// The chainsaw, which fells and cuts fastest (D34).
    Chainsaw,
    /// The small truck, which takes several pieces home (D39).
    Truck,
}

impl Item {
    /// Every item, in the order the shop lists them.
    pub const ALL: [Item; 6] = [
        Item::Cow,
        Item::Capacity,
        Item::Saplings,
        Item::BowSaw,
        Item::Truck,
        Item::Chainsaw,
    ];

    /// Its price.
    pub fn price(self, tuning: &ShopTuning) -> u32 {
        match self {
            Item::Cow => tuning.cow_price,
            Item::Capacity => tuning.capacity_price,
            Item::Saplings => tuning.saplings_price,
            Item::BowSaw => tuning.bow_saw_price,
            Item::Chainsaw => tuning.chainsaw_price,
            Item::Truck => tuning.truck_price,
        }
    }

    /// Its name in the shop's list.
    pub fn name(self, tuning: &ShopTuning) -> String {
        match self {
            Item::Cow => "Cow and sled".to_string(),
            Item::Capacity => format!("Bigger warehouse +{}", tuning.capacity_add),
            Item::Saplings => format!("{} pine saplings", tuning.saplings_bundle),
            Item::BowSaw => "Bow saw".to_string(),
            Item::Chainsaw => "Chainsaw".to_string(),
            Item::Truck => "Small truck".to_string(),
        }
    }

    /// Whether it is bought once and owned, or bought again and again.
    pub fn once(self) -> bool {
        self != Item::Saplings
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
    /// The price of a bundle of saplings, and the saplings in it.
    pub saplings_price: u32,
    pub saplings_bundle: u32,
    /// The price of the bow saw, and of the chainsaw (D34).
    pub bow_saw_price: u32,
    pub chainsaw_price: u32,
    /// The price of the small truck (D39).
    pub truck_price: u32,
}

/// Whether `item` has been bought.
pub fn owned(world: &World, item: Item) -> bool {
    world.bought.contains(&item)
}

/// Whether `item` is on sale: the chainsaw once the bow saw is owned, the rest
/// always.
pub fn on_sale(world: &World, item: Item) -> bool {
    item != Item::Chainsaw || owned(world, Item::BowSaw)
}

/// What the shop lists, in its order.
pub fn for_sale(world: &World) -> Vec<Item> {
    Item::ALL.into_iter().filter(|&item| on_sale(world, item)).collect()
}

/// Buys `item`, taking its price from the money, or refuses for want of it.
/// Nothing happens to one already owned or not on sale. Saplings go into the logger's hands,
/// the others into what is owned. Returns whether it was bought.
pub fn buy(world: &mut World, item: Item, events: &mut Vec<Event>) -> bool {
    if owned(world, item) || !on_sale(world, item) {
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
    if item.once() {
        world.bought.push(item);
    } else {
        world.saplings += world.tuning.shop.saplings_bundle;
    }
    crate::cow::arrive(world);
    crate::truck::arrive(world);
    events.push(Event::Bought {
        item,
        price,
        money: world.money,
    });
    true
}

/// Nothing is owned twice, only what is bought once is owned, and the
/// chainsaw only with the bow saw.
pub fn check(world: &World) -> Result<(), String> {
    if owned(world, Item::Chainsaw) && !owned(world, Item::BowSaw) {
        return Err("the chainsaw is owned without the bow saw".to_string());
    }
    for (index, item) in world.bought.iter().enumerate() {
        if !item.once() {
            return Err(format!("{item:?} is among what is owned"));
        }
        if world.bought[..index].contains(item) {
            return Err(format!("{item:?} was bought twice"));
        }
    }
    Ok(())
}

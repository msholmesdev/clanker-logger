//! The shop (D5, D26): a purchase takes its price from the money and is owned
//! from then on; one without the money is refused; the bigger warehouse adds to
//! the stock's capacity.

mod common;

use common::{A, press, priced};
use engine::prelude::*;
use logger::shop::{buy, owned};
use logger::warehouse::{PILE_TAG, capacity};
use logger::{Event, Item, World};

#[test]
fn a_purchase_without_the_money_is_refused() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 499;
    let before = world.clone();
    let mut events = Vec::new();
    assert!(!buy(&mut world, Item::Cow, &mut events));
    assert_eq!(events, [Event::PurchaseRefused { item: Item::Cow, price: 500, money: 499 }]);
    assert!(!owned(&world, Item::Cow));
    assert_eq!(world, before, "nothing is taken");
}

#[test]
fn a_purchase_takes_its_price_and_is_owned_once() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 620;
    let mut events = Vec::new();
    assert!(buy(&mut world, Item::Cow, &mut events));
    assert_eq!(events, [Event::Bought { item: Item::Cow, price: 500, money: 120 }]);
    assert!(owned(&world, Item::Cow));
    assert_eq!(world.bought, [Item::Cow]);
    // Owned, it is not bought again, with the money or without.
    world.money = 2000;
    assert!(!buy(&mut world, Item::Cow, &mut events));
    assert_eq!((events.len(), world.money), (1, 2000));
    world.check_invariants().unwrap();
}

#[test]
fn the_bigger_warehouse_holds_more_stock() {
    // Carrying in the zone, the stock full at 12.
    let mut world = World::new(1, priced("stock_full"));
    assert_eq!((capacity(&world), world.stock.len()), (12, 12));
    let carried = world.carry.clone().expect("carrying");
    assert_eq!(press(&mut world, A), [Event::StockFull { piece: carried.id }]);
    world.money = 150;
    assert!(buy(&mut world, Item::Capacity, &mut Vec::new()));
    assert_eq!((capacity(&world), world.money), (18, 0));
    // Now the piece goes in, and the pile draws all 13.
    assert_eq!(press(&mut world, A), [Event::Delivered { piece: carried.id, stock: 13 }]);
    let list = common::draw_list(&world);
    let mut piled: Vec<u32> = list.tagged(PILE_TAG).filter_map(|c| c.tag).map(|tag| tag.id).collect();
    piled.sort_unstable();
    piled.dedup();
    assert_eq!(piled.len(), 13);
}

#[test]
fn every_item_has_a_name_that_fits_its_row_and_a_price() {
    let tuning = priced("clearing").shop;
    for item in Item::ALL {
        let name = item.name(&tuning);
        assert!(!name.is_empty() && name.len() <= 21, "`{name}` runs into the price");
        assert!(item.price(&tuning) > 0);
    }
}

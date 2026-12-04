//! The rail station (M15, D7, D66): bought at the sign on its site and
//! standing at once; its flatcar loaded in its zone by hand, from the sled,
//! the trailer, the grapple and the truck, up to its capacity; every
//! northbound train stopping for the car's logs and taking them on its last
//! car, and bringing them into stock as its tail passes the homestead's
//! crossing, the rest sold as scrap; a bare car passed by; sleep bringing the
//! night's load home; and the car kept in a save.

mod common;

use common::{A, SHIFT, held, press, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::{Event, Facing, Item, Piece, RailTuning, World, rail, save, station, warehouse};

/// The hint bar as one line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Whether the frame draws anything tagged `kind`.
fn drawn(world: &World, kind: &str) -> bool {
    let list = common::draw_list(world);
    list.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == kind))
}

/// Steps `world` with no buttons until `event` comes, at most `steps`, every
/// step checked; the events up to it.
fn until(world: &mut World, steps: u32, event: fn(&Event) -> bool) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        events.extend(held(world, Input::NONE, 1));
        if events.iter().any(event) {
            return common::no_calls(events);
        }
    }
    panic!("no such event in {steps} steps: {:?}", common::no_calls(events));
}

/// `world` driven by a vehicle put down in the station's zone, facing down,
/// a step later, the logger seated in it.
fn park_in_zone(world: &mut World) {
    let zone = station::zone(&world.map).center();
    let at = (zone.x as i32, zone.y as i32);
    let in_truck = logger::truck::driving(world);
    if let Some(truck) = world.truck.as_mut().filter(|_| in_truck) {
        (truck.at, truck.facing) = (at, Facing::Down);
    } else if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Down);
    }
    held(world, Input::NONE, 1);
}

#[test]
fn the_station_is_bought_at_its_sign_and_stands_at_once() {
    let mut world = world_at("station");
    world.check_invariants().unwrap();
    assert!(!station::owned(&world));
    assert_eq!(bar(&world), "Z buy station $4000");
    assert!(drawn(&world, station::SIGN_TAG));
    assert!(!drawn(&world, station::STATION_TAG));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::Bought {
            item: Item::Station,
            price: 4000,
            money: 0
        }]
    );
    assert!(station::owned(&world));
    assert_eq!(world.station.as_ref().map(|station| station.car.len()), Some(0));
    for cell in station::solid(&world.map) {
        assert!(world.map.is_solid(cell), "{cell:?}");
    }
    assert!(!drawn(&world, station::SIGN_TAG));
    for kind in [station::STATION_TAG, station::SIDING_TAG, station::CAR_TAG, station::ZONE_TAG, station::STATION_SHADOW_TAG] {
        assert!(drawn(&world, kind), "{kind}");
    }
    // The siding stands beside the line, the car between the depot and the
    // ballast, and the loading zone between them.
    let track = rail::track(&world.map);
    let (car, zone) = (station::car_rect(&world.map), station::zone(&world.map));
    assert!(car.x > track.right() && car.x - track.right() < 32.0, "{car:?} {track:?}");
    assert!(zone.x >= car.right() && zone.right() < station::rect(&world.map, station::HOUSE).x);
    // Shown on the map screen as before: its site.
    assert!(!bar(&world).contains("station"), "{}", bar(&world));
}

#[test]
fn the_station_is_refused_short_of_the_money_or_with_its_site_taken() {
    let mut world = world_at("station");
    world.money = 3000;
    assert_eq!(bar(&world), "station: short $1000");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::PurchaseRefused {
            item: Item::Station,
            price: 4000,
            money: 3000
        }]
    );
    assert!(!station::owned(&world));
    // A trunk lying over the car's cells keeps it off the site.
    let mut world = world_at("station");
    let mut trunk = world_at("by_trunk").trunks.remove(0);
    let car = station::cells(&world.map, station::CAR)[0];
    trunk.base = car;
    trunk.toward = Facing::Down;
    world.trunks.push(trunk);
    let events = common::no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::LotBlocked { item: Item::Station, .. }]), "{events:?}");
    assert!(!station::owned(&world));
    assert_eq!(world.money, 4000);
}

#[test]
fn the_car_takes_logs_in_its_zone_up_to_its_capacity() {
    let mut world = world_at("station_built");
    world.check_invariants().unwrap();
    assert!(station::in_zone(&world));
    assert_eq!(bar(&world), "Z load car 0/6");
    let id = world.carry.as_ref().unwrap().id;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    assert!(world.carry.is_none());
    assert!(world.stock.is_empty(), "the car's logs are not the stock's");
    assert!(drawn(&world, station::LOAD_TAG));
    // With empty hands the zone says what is on the car and when the next
    // train north comes.
    assert!(bar(&world).starts_with("car 1/6  train "), "{}", bar(&world));
    // A full car refuses one more.
    let piece = world.station.as_ref().unwrap().car[0].clone();
    world.station.as_mut().unwrap().car = (0..6).map(|id| Piece { id: 90_000 + id, ..piece.clone() }).collect();
    world.carry = Some(Piece { id: 9999, ..piece });
    assert!(bar(&world).starts_with("car full 6/6"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarFull { piece: 9999 }]);
    assert!(world.carry.is_some());
}

#[test]
fn the_sled_the_trailer_the_grapple_and_the_truck_load_the_car() {
    // The sled's whole trunk, led into the zone.
    let mut world = world_at("hauling");
    world.bought.push(Item::Station);
    station::build(&mut world);
    let zone = station::zone(&world.map).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32));
    assert_eq!(bar(&world), "Z load car 0/6  X put down");
    let id = world.cow.as_ref().and_then(|cow| cow.load.as_ref()).unwrap().id;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    assert!(world.cow.as_ref().unwrap().load.is_none());

    // The truck's pieces, driven into the zone.
    let mut world = world_at("truck_loaded");
    world.bought.push(Item::Station);
    station::build(&mut world);
    park_in_zone(&mut world);
    assert!(station::in_zone(&world));
    assert!(bar(&world).starts_with("Z load car 4"), "{}", bar(&world));
    let first = world.truck.as_ref().unwrap().load[0].id;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: first, load: 4 }]);
    assert!(world.truck.as_ref().unwrap().load.is_empty());

    // The grapple's log, a whole trunk, carried into the zone.
    let mut world = world_at("grapple");
    world.bought.push(Item::Station);
    station::build(&mut world);
    press(&mut world, A);
    let id = logger::grapple::held(&world).expect("the grapple holds the trunk").id;
    park_in_zone(&mut world);
    assert!(bar(&world).starts_with("Z load car 0/6"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    assert!(logger::grapple::held(&world).is_none());

    // The trailer's logs, towed into the zone, as many as the car has room
    // for.
    let mut world = world_at("trailer");
    world.bought.push(Item::Station);
    station::build(&mut world);
    let pieces: Vec<Piece> = world_at("pieces").trunks.iter().map(Piece::of).take(3).collect();
    logger::trailer::hitch(&mut world, pieces.clone());
    assert!(world.trailer.is_some(), "the trailer is on");
    let filler = pieces[0].clone();
    world.station.as_mut().unwrap().car = (0..4).map(|id| Piece { id: 90_000 + id, ..filler.clone() }).collect();
    park_in_zone(&mut world);
    assert!(logger::trailer::at_car(&world));
    assert!(bar(&world).starts_with("Shift load car 2"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::CarLoaded { piece: pieces[0].id, load: 6 }]);
    assert_eq!(world.trailer.as_ref().unwrap().load, pieces[2..]);
}

#[test]
fn a_northbound_train_stops_for_the_cars_logs_and_brings_them_home() {
    let mut world = world_at("station_loaded");
    world.check_invariants().unwrap();
    let loaded: Vec<u32> = world.station.as_ref().unwrap().car.iter().map(|piece| piece.id).collect();
    assert_eq!(loaded.len(), 4);
    assert_eq!(bar(&world), "car 4/6  train 0:01");
    let events = until(&mut world, 900, |event| matches!(event, Event::TrainCalled { .. }));
    assert!(!events.iter().any(|event| matches!(event, Event::TrainHeld { .. })));
    // It stands with its last car beside the station's, and whistles.
    let train = world.rail.train.clone().expect("the train is out");
    assert_eq!(train.heading, Facing::Up);
    let parts = rail::parts(&train, &world.map, &world.tuning.rail);
    let (last, _) = parts.last().unwrap();
    assert_eq!(last.center().y, station::car_rect(&world.map).center().y);
    let wait = RailTuning::steps(world.tuning.station.wait);
    let nose = train.nose;
    let events = until(&mut world, wait + 2, |event| matches!(event, Event::Shipped { .. }));
    assert!(events.contains(&Event::Shipped { pieces: 4 }), "{events:?}");
    assert_eq!(world.rail.train.as_ref().unwrap().nose, nose, "it stood the whole wait");
    // The logs ride on its last car, drawn there, and the car is bare.
    let cargo: Vec<u32> = world.rail.train.as_ref().unwrap().cargo.iter().map(|piece| piece.id).collect();
    assert_eq!(cargo, loaded);
    assert_eq!(station::load(&world), 0);
    assert!(drawn(&world, station::LOAD_TAG));
    // They come into stock as its tail passes the crossing, and it runs on.
    let events = until(&mut world, 1200, |event| matches!(event, Event::ShipmentIn { .. }));
    assert_eq!(
        events.last(),
        Some(&Event::ShipmentIn {
            pieces: 4,
            stock: 4,
            scrapped: 0,
            pay: 0,
            money: 0
        })
    );
    let crossing = rail::crossing(&world.map).y;
    let train = world.rail.train.clone().unwrap();
    assert!((train.nose + world.tuning.rail.length()) as f32 + rail::CLEAR <= crossing + 2.0);
    let stock: Vec<u32> = world.stock.iter().map(|piece| piece.id).collect();
    assert_eq!(stock, loaded);
    assert!(train.cargo.is_empty());
    until(&mut world, 600, |event| matches!(event, Event::TrainPassed { .. }));
}

#[test]
fn a_bare_car_is_passed_by_and_a_train_south_never_stops() {
    // North with the car bare: it never stops at the station.
    let mut world = world_at("station_loaded");
    world.station.as_mut().unwrap().car.clear();
    let mut events = Vec::new();
    let mut stood = false;
    for _ in 0..900 {
        events.extend(held(&mut world, Input::NONE, 1));
        stood |= world.rail.train.as_ref().is_some_and(|train| train.moved == 0 && train.bells == 0 && train.age > 0);
        if events.iter().any(|event| matches!(event, Event::TrainPassed { .. })) {
            break;
        }
    }
    assert!(!stood, "the train stood still");
    assert!(!events.iter().any(|event| matches!(event, Event::TrainCalled { .. } | Event::Shipped { .. })));
    // South with the car loaded: it runs past, and the logs wait.
    let mut world = world_at("station_loaded");
    world.rail.next = Facing::Down;
    let events = until(&mut world, 1500, |event| matches!(event, Event::TrainPassed { .. }));
    assert!(!events.iter().any(|event| matches!(event, Event::TrainCalled { .. } | Event::Shipped { .. })));
    assert_eq!(station::load(&world), 4);
}

#[test]
fn what_the_stock_has_no_room_for_sells_as_scrap() {
    let mut world = world_at("station_loaded");
    let capacity = warehouse::capacity(&world) as usize;
    let filler = world.station.as_ref().unwrap().car[0].clone();
    world.stock = (0..capacity as u32 - 1).map(|id| Piece { id: 90_000 + id, ..filler.clone() }).collect();
    let car = world.station.as_ref().unwrap().car.clone();
    let pay: u32 = car[1..].iter().map(|piece| world.tuning.orders.scrap(piece.species, piece.half_meters)).sum();
    assert!(pay > 0);
    let events = until(&mut world, 2000, |event| matches!(event, Event::ShipmentIn { .. }));
    assert_eq!(
        events.last(),
        Some(&Event::ShipmentIn {
            pieces: 4,
            stock: capacity as u32,
            scrapped: 3,
            pay,
            money: pay
        })
    );
    assert_eq!(world.stock.last().map(|piece| piece.id), Some(car[0].id));
    assert_eq!(world.money, pay);
}

#[test]
fn sleep_brings_the_nights_load_home_and_a_save_keeps_the_car() {
    let mut world = world_at("station_loaded");
    until(&mut world, 900, |event| matches!(event, Event::Shipped { .. }));
    let mut events = Vec::new();
    logger::clock::morning(&mut world, true, &mut events);
    assert!(events.iter().any(|event| matches!(event, Event::ShipmentIn { pieces: 4, stock: 4, .. })), "{events:?}");
    assert_eq!(world.stock.len(), 4);
    assert!(world.rail.train.is_none());
    world.check_invariants().unwrap();
    // Logs left on the car are there after a load, the station standing.
    let pieces: Vec<Piece> = world.stock.drain(..2).collect();
    world.station.as_mut().unwrap().car = pieces.clone();
    let kept = save::kept(&world);
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    assert!(station::owned(&loaded));
    assert_eq!(loaded.station.as_ref().unwrap().car, pieces);
    for cell in station::solid(&loaded.map) {
        assert!(loaded.map.is_solid(cell), "{cell:?}");
    }
    // A save without the station loads without it.
    let bare = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world_at("clearing")))).unwrap();
    assert!(bare.station.is_none());
}

/// M15's check: from the sign with its price, the station bought, a piece
/// carried into its zone and loaded on the car, and the next train north
/// bringing it into stock.
#[test]
fn a_piece_loaded_at_the_station_reaches_stock_by_train() {
    let mut world = world_at("station");
    press(&mut world, A);
    assert!(station::owned(&world));
    let piece = world_at("carrying").carry.expect("a piece carried");
    let id = piece.id;
    world.carry = Some(piece);
    let zone = station::cells(&world.map, station::ZONE)[7];
    common::walk_to(&mut world, zone, &mut |world| world.check_invariants().unwrap());
    assert!(station::in_zone(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    // Waited for, whatever the schedule says, the next train north takes it
    // and brings it home.
    let steps = station::due(&world) + RailTuning::steps(world.tuning.rail.every) * 2;
    until(&mut world, steps, |event| matches!(event, Event::ShipmentIn { pieces: 1, .. }));
    assert_eq!(world.stock.iter().map(|piece| piece.id).collect::<Vec<_>>(), [id]);
    assert_eq!(station::load(&world), 0);
}

//! The rail station (D7, D66), a late purchase on its site far south on the
//! line, over the river, that ships logs home and never the logger. Before it
//! is bought a sign stands on the site, and a fresh `a` there pays the
//! tuning's price for it (`Item::Station`), as at the bridge's sign; it stands
//! at once: a depot, and between it and the line a siding with a flatcar on
//! it and a loading zone beside the car, outlined as the warehouse's drop
//! zone is.
//!
//! The zone takes logs onto the car as the drop zone takes them into stock:
//! the piece carried, the sled's log, the trailer's logs, the grapple's log,
//! and the pieces on the truck's bed, up to `capacity` logs of any length,
//! whole trunks too. Goods are not shipped.
//!
//! Every northbound train stops at the station if the car has logs on it when
//! it comes, its last car beside the station's, waits `wait` seconds, and
//! takes them, drawn on its last car (`Train::cargo`); whatever is on the car
//! then goes. The logs go into stock as the train's tail passes the
//! homestead's crossing, as many as the stock has room for, and the rest sells
//! as scrap. A train the night takes away with sleep delivers its logs at the
//! morning. The car's logs are kept in a save.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barn::{BUILDING_KIND, Blocker};
use crate::wood::Piece;
use crate::{Event, Facing, Item, World, cow, rail, shop, town, warehouse};

/// The map's place for the station: a cell of its site, under the sign.
pub const SITE: &str = "station_site";

/// The tags of the depot, the siding, the car on it, their shadows, the
/// loading zone's outline, the logs on the car and the sign.
pub const STATION_TAG: &str = "station";
pub const STATION_SHADOW_TAG: &str = "station_shadow";
pub const SIDING_TAG: &str = "siding";
pub const CAR_TAG: &str = "station_car";
pub const ZONE_TAG: &str = "station_zone";
pub const LOAD_TAG: &str = "station_load";
pub const SIGN_TAG: &str = "station_sign";

/// The depot's footprint: its top-left cell from the site's, and its size.
pub const HOUSE: ((i32, i32), (u32, u32)) = ((-2, -5), (5, 4));
/// The siding, drawn flat: its top-left cell from the site's, and its size.
pub const SIDING: ((i32, i32), (u32, u32)) = ((-10, -4), (2, 8));
/// The cells the car stands on, solid: its top-left cell and size.
pub const CAR: ((i32, i32), (u32, u32)) = ((-10, -2), (2, 4));
/// The loading zone beside the car: its top-left cell and size.
pub const ZONE: ((i32, i32), (u32, u32)) = ((-8, -3), (3, 5));
/// The sign's cell, a row below the site's.
pub const SIGN: (i32, i32) = (0, 1);

/// How near the logger's feet are to the sign's foot to pay at it, in pixels.
pub const SIGN_REACH: f32 = 14.0;

/// How far down and right of the depot and the car their shadows fall.
pub const SHADOW: Vec2 = vec2(4.0, 3.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationTuning {
    /// Logs the car takes, of any length.
    pub capacity: u32,
    /// Seconds a northbound train waits at the station to take them.
    pub wait: f32,
}

/// The station, once bought: the logs on its car.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub car: Vec<Piece>,
}

/// Whether the station has been bought.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Station)
}

/// The site's cell, if the map has one.
pub fn site(map: &Map) -> Option<Cell> {
    map.spawns_of(SITE).next()
}

/// The cells of a part, `((dc, dr), (w, h))` from the site's, in reading
/// order; none on a map without a site.
pub fn cells(map: &Map, ((dc, dr), (w, h)): ((i32, i32), (u32, u32))) -> Vec<Cell> {
    let Some(site) = site(map) else { return Vec::new() };
    let (col, row) = ((site.col as i32 + dc) as u32, (site.row as i32 + dr) as u32);
    (row..row + h).flat_map(|row| (col..col + w).map(move |col| Cell::new(col, row))).collect()
}

/// A part's box in the world; empty on a map without a site.
pub fn rect(map: &Map, part: ((i32, i32), (u32, u32))) -> Rect {
    let cells = cells(map, part);
    let (Some(first), Some(last)) = (cells.first(), cells.last()) else { return Rect::new(0.0, 0.0, 0.0, 0.0) };
    let (first, last) = (map.cell_rect(*first), map.cell_rect(*last));
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// The cells the station makes solid: the depot's and the car's.
pub fn solid(map: &Map) -> Vec<Cell> {
    let mut cells = cells(map, HOUSE);
    cells.extend(cells_of_car(map));
    cells
}

fn cells_of_car(map: &Map) -> Vec<Cell> {
    cells(map, CAR)
}

/// The car's box: the flatcar's, 12 by 28, in the middle of its cells.
pub fn car_rect(map: &Map) -> Rect {
    let cells = rect(map, CAR);
    let (w, h) = (rail::WIDTH as f32, rail::CAR_LEN as f32);
    Rect::new(cells.center().x - w / 2.0, cells.center().y - h / 2.0, w, h)
}

/// The loading zone's box.
pub fn zone(map: &Map) -> Rect {
    rect(map, ZONE)
}

/// Whether the middle of the logger's feet is in the loading zone of a
/// station bought, at home.
pub fn in_zone(world: &World) -> bool {
    world.station.is_some() && !town::here(world) && zone(&world.map).contains(world.player.body.rect().center())
}

/// Logs the car takes, and the room left on it.
pub fn capacity(world: &World) -> u32 {
    world.tuning.station.capacity
}

pub fn room(world: &World) -> usize {
    let load = world.station.as_ref().map_or(0, |station| station.car.len());
    (capacity(world) as usize).saturating_sub(load)
}

/// The logs on the car.
pub fn load(world: &World) -> usize {
    world.station.as_ref().map_or(0, |station| station.car.len())
}

/// The sign's foot, the bottom middle of its cell; none on a map without a
/// site.
pub fn sign(map: &Map) -> Option<Vec2> {
    let site = site(map)?;
    let cell = Cell::new((site.col as i32 + SIGN.0) as u32, (site.row as i32 + SIGN.1) as u32);
    let rect = map.cell_rect(cell);
    Some(vec2(rect.x + rect.w / 2.0, rect.bottom()))
}

/// Whether the logger, at home, stands at the sign of a station not bought.
pub fn at_sign(world: &World) -> bool {
    !town::here(world)
        && !owned(world)
        && sign(&world.map).is_some_and(|foot| foot.distance(world.player.feet()) <= SIGN_REACH)
}

/// What `a` does at the sign: buy the station, or why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The price, which the money covers.
    Buy(u32),
    /// The money short of the price.
    Poor(u32),
}

/// What `a` would do at the sign, if the logger stands at it.
pub fn offer(world: &World) -> Option<Offer> {
    if !at_sign(world) {
        return None;
    }
    let price = Item::Station.price(&world.tuning.shop);
    Some(if world.money >= price { Offer::Buy(price) } else { Offer::Poor(price - world.money) })
}

/// A fresh `a` at the sign buys the station, or is refused. Whether it was
/// taken.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !at_sign(world) {
        return false;
    }
    shop::buy(world, Item::Station, events);
    true
}

/// What keeps the station off its site: anyone or anything on the depot's
/// or the car's cells.
pub fn blocker(world: &World) -> Option<Blocker> {
    let cells = solid(&world.map);
    let boxes: Vec<Rect> = cells.iter().map(|&cell| world.map.cell_rect(cell)).collect();
    let on = |rect: Rect| boxes.iter().any(|cell| cell.overlaps(rect));
    if on(world.player.body.rect()) {
        return Some(Blocker::Logger);
    }
    if let Some(cow) = &world.cow
        && (on(cow::body_at(cow.at())) || on(cow.sled_rect(&world.tuning.cow)))
    {
        return Some(Blocker::Cow);
    }
    let truck = world.truck.as_ref().map(|truck| truck.rect());
    let tractor = world.tractor.as_ref().map(|tractor| tractor.rect());
    if truck.into_iter().chain(tractor).any(on) {
        return Some(Blocker::Vehicle);
    }
    for trunk in &world.trunks {
        if trunk.cells(&world.map).iter().any(|cell| cells.contains(cell)) {
            return Some(Blocker::Wood { trunk: trunk.id });
        }
    }
    (cells.iter().copied()).find(|&cell| world.map.is_solid(cell)).map(|cell| Blocker::Solid { cell })
}

/// Stands the station on its site: the depot's and the car's cells solid, a
/// stump there cleared and an animal moved off, and the car empty unless it
/// stood already.
pub fn build(world: &mut World) {
    let cells = solid(&world.map);
    for &cell in &cells {
        world.map.set(cell, BUILDING_KIND);
    }
    world.stumps.retain(|stump| !cells.contains(&stump.cell));
    crate::barn::move_animals(world);
    if world.station.is_none() {
        world.station = Some(Station::default());
    }
}

/// Puts the piece carried, or else the log on the sled of a cow being led,
/// on the car, or refuses it when the car is full.
pub fn load_piece(world: &mut World, events: &mut Vec<Event>) {
    let Some(id) = crate::haul::put_piece(world).map(|piece| piece.id) else { return };
    if room(world) == 0 {
        events.push(Event::CarFull { piece: id });
        return;
    }
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let (Some(piece), Some(station)) = (carried.or(sled), world.station.as_mut()) else { return };
    station.car.push(piece);
    events.push(Event::CarLoaded {
        piece: id,
        load: station.car.len() as u32,
    });
}

/// Moves logs from `from`, the oldest first, onto the car, as many as it has
/// room for, or refuses with it full. Returns how many moved.
pub fn take(world: &mut World, from: &mut Vec<Piece>, events: &mut Vec<Event>) -> usize {
    let room = room(world);
    let Some(first) = from.first().map(|piece| piece.id) else { return 0 };
    if room == 0 {
        events.push(Event::CarFull { piece: first });
        return 0;
    }
    let Some(station) = world.station.as_mut() else { return 0 };
    let count = room.min(from.len());
    station.car.extend(from.drain(..count));
    events.push(Event::CarLoaded {
        piece: first,
        load: station.car.len() as u32,
    });
    count
}

/// The y the nose of a northbound train stops at, with logs on the car, once
/// the station stands: its last car beside the station's.
pub fn stop_nose(world: &World) -> Option<i32> {
    world.station.as_ref()?;
    let car = car_rect(&world.map);
    let len = world.tuning.rail.length();
    Some((car.center().y - (len - rail::CAR_LEN / 2) as f32).round() as i32)
}

/// The car's logs go onto the train, its last car.
pub fn ship(world: &mut World, events: &mut Vec<Event>) {
    let (Some(station), Some(train)) = (world.station.as_mut(), world.rail.train.as_mut()) else { return };
    let pieces = station.car.len() as u32;
    train.cargo.append(&mut station.car);
    events.push(Event::Shipped { pieces });
}

/// The train's logs come home: into stock, as many as it has room for, and
/// the rest sold as scrap.
pub fn arrive(world: &mut World, events: &mut Vec<Event>) {
    let Some(train) = world.rail.train.as_mut() else { return };
    let cargo = std::mem::take(&mut train.cargo);
    deliver(world, cargo, events);
}

/// Puts `cargo` into stock, as many as it has room for, and sells the rest
/// as scrap.
pub fn deliver(world: &mut World, cargo: Vec<Piece>, events: &mut Vec<Event>) {
    if cargo.is_empty() {
        return;
    }
    let pieces = cargo.len() as u32;
    let room = (warehouse::capacity(world) as usize).saturating_sub(world.stock.len());
    let (mut scrapped, mut pay) = (0, 0);
    for (index, piece) in cargo.into_iter().enumerate() {
        if index < room {
            world.stock.push(piece);
        } else {
            scrapped += 1;
            pay += world.tuning.orders.scrap(piece.species, piece.half_meters);
        }
    }
    world.money = world.money.saturating_add(pay);
    events.push(Event::ShipmentIn {
        pieces,
        stock: world.stock.len() as u32,
        scrapped,
        pay,
        money: world.money,
    });
}

/// Steps until the next northbound train comes onto the line: 0 while one is
/// out on its way to the station.
pub fn due(world: &World) -> u32 {
    let rail = &world.rail;
    if rail.train.as_ref().is_some_and(|train| train.heading == Facing::Up && !train.called) {
        return 0;
    }
    let every = crate::RailTuning::steps(world.tuning.rail.every);
    if rail.next == Facing::Up { rail.until } else { rail.until + every }
}

/// `steps` as minutes and seconds, "2:05".
pub fn clock_text(steps: u32) -> String {
    let seconds = steps.div_ceil(60);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The sign's foot, for the figures' order, while the station is not bought.
pub fn sign_foot(world: &World) -> Option<i32> {
    (!owned(world)).then(|| sign(&world.map)).flatten().map(|foot| foot.y as i32)
}

/// The sign, among the figures, while the station is not bought.
pub fn draw_sign(world: &World, d: &mut DrawList) {
    if let Some(foot) = sign(&world.map).filter(|_| !owned(world)) {
        d.sprite("bridge_sign", foot).tag(SIGN_TAG, 0);
    }
}

/// The depot's base, the bottom-left of its footprint, where its sprite's
/// origin goes.
pub fn house_base(map: &Map) -> Vec2 {
    let house = rect(map, HOUSE);
    vec2(house.x, house.bottom())
}

/// The feet of the depot and of the car, for the figures' order, once the
/// station stands.
pub fn feet(world: &World) -> Option<(i32, i32)> {
    world.station.as_ref()?;
    Some((house_base(&world.map).y as i32, car_rect(&world.map).bottom() as i32))
}

/// The siding and the loading zone, flat on the ground, once the station
/// stands.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    if world.station.is_none() {
        return;
    }
    d.sprite("siding", rect(&world.map, SIDING).pos()).tag(SIDING_TAG, 0);
    d.rect_outline(zone(&world.map), warehouse::ZONE_COLOR).tag(ZONE_TAG, 0);
}

/// The depot's and the car's shadows, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    if world.station.is_none() {
        return;
    }
    d.sprite("station", house_base(&world.map) + SHADOW).blend(Blend::Darker).tag(STATION_SHADOW_TAG, 0);
    d.sprite("flatcar_empty", car_rect(&world.map).pos() + rail::SHADOW)
        .blend(Blend::Darker)
        .tag(STATION_SHADOW_TAG, 1);
}

/// The depot, among the figures.
pub fn draw_house(world: &World, d: &mut DrawList) {
    d.sprite("station", house_base(&world.map)).tag(STATION_TAG, 0);
}

/// The car on its siding, and its logs, among the figures.
pub fn draw_car(world: &World, d: &mut DrawList) {
    let Some(station) = &world.station else { return };
    let car = car_rect(&world.map);
    d.sprite("flatcar_empty", car.pos()).tag(CAR_TAG, 0);
    draw_logs(&station.car, car, d);
}

/// Logs lying along a car whose box is `car`, two side by side, each pair a
/// layer higher than the last, their middles on the car's.
pub fn draw_logs(pieces: &[Piece], car: Rect, d: &mut DrawList) {
    for (index, piece) in pieces.iter().enumerate() {
        let layer = (index / 2) as f32;
        let x = car.x + if index % 2 == 0 { 3.0 } else { 9.0 };
        let long = (piece.half_meters * crate::wood::PX_PER_M / 2) as f32;
        let butt = vec2(x, (car.center().y - long / 2.0 - layer * 2.0).round());
        cow::draw_log(butt, vec2(0.0, 1.0), piece, (LOAD_TAG, piece.id), d);
    }
}

/// A station there is has been bought, and one bought is there; its cells
/// are building; the car holds no more than it takes.
pub fn check(world: &World) -> Result<(), String> {
    if world.station.is_some() != owned(world) {
        return Err(format!("the station is {} but bought {}", world.station.is_some(), owned(world)));
    }
    let Some(station) = &world.station else { return Ok(()) };
    if let Some(cell) = solid(&world.map).into_iter().find(|&cell| world.map.kind(cell) != Some(BUILDING_KIND)) {
        return Err(format!("the station's cell ({}, {}) is not building", cell.col, cell.row));
    }
    if station.car.len() as u32 > capacity(world) {
        return Err(format!("{} logs on the station's car, over its {}", station.car.len(), capacity(world)));
    }
    Ok(())
}

//! The town (D45, D46): a small place of its own, off the homestead's west
//! edge. The west road runs from the yard out the edge; walking into the edge
//! there fades the world out, puts the logger in town, on the street by its own
//! way home, and fades it in, as sleep fades. Walking into the town's east
//! edge goes home the same way. Only the logger goes: with a piece carried or
//! the cow's lead in hand, the edge refuses.
//!
//! The town is a second map, `town` in `assets/town.map`, far west of the
//! homestead in the world, so nothing at home (the animals, the bell, the
//! train) is near the logger while they are there; the clock runs on. Its three
//! shopfronts, a farm, a hardware store and a garage, each open a menu like
//! the warehouse's at their door, of what they sell. The cow and the truck
//! bought there wait on the homestead's side at the west road's end.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Facing, Menu, Player, Tab, Tree, World, camera, player, trees, truck};

/// The town's map, in `assets/town.map`.
pub const MAP: &str = "town";

/// The homestead's spawns: the west road's last cells, where the logger goes to
/// town; where they come back; and where the cow and the truck bought in town
/// wait.
pub const WEST: &str = "west";
pub const FROM_TOWN: &str = "from_town";
pub const COW_ROAD: &str = "cow_road";
pub const TRUCK_ROAD: &str = "truck_road";

/// The town's spawns: the street's last cells, where the logger goes home, and
/// where they come in.
pub const EAST: &str = "east";
pub const ARRIVE: &str = "arrive";

/// The tags of a shopfront's sprite, its shadow and its sign, by its place in
/// `Store::TOWN`.
pub const SHOP_TAG: &str = "shop";
pub const SHOP_SHADOW_TAG: &str = "shop_shadow";
pub const SIGN_TAG: &str = "sign";

/// The tag of the town's tiles; the homestead's are `map` 0.
pub const MAP_ID: u32 = 1;

/// A shopfront's size and its shadow, down and right of it (D20), as the
/// warehouse's.
pub const SHOP_W: f32 = 56.0;
pub const SHOP_H: f32 = 48.0;
pub const SHOP_SHADOW: Vec2 = vec2(4.0, 3.0);

/// The top of a sign's text, up from the shopfront's base, on its board.
pub const SIGN_UP: f32 = 28.0;

/// A door's zone in cells from its shopfront's spawn, the bottom-left cell of
/// its footprint: right below the door, 3 cells wide and 2 deep.
pub const DOOR_CELLS: (u32, u32, u32, u32) = (2, 1, 3, 2);

/// The ink of the signs' letters.
const SIGN_COLOR: Color = Color::hex(0x1a1c2c);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownTuning {
    /// Seconds the trip fades the world out, and then in.
    pub fade: f32,
}

impl TownTuning {
    pub fn fade_steps(&self) -> u32 {
        (self.fade * 60.0).round().max(1.0) as u32
    }
}

/// Where the logger is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Home,
    Town,
}

impl Place {
    pub fn other(self) -> Place {
        match self {
            Place::Home => Place::Town,
            Place::Town => Place::Home,
        }
    }

    /// The spawn of the edge's cells that go to the other place, and the arrow
    /// that walks into it, along x.
    pub fn exit(self) -> (&'static str, i32) {
        match self {
            Place::Home => (WEST, -1),
            Place::Town => (EAST, 1),
        }
    }

    /// Where the logger comes in, and the way they face, into the place.
    pub fn entry(self) -> (&'static str, Facing) {
        match self {
            Place::Home => (FROM_TOWN, Facing::Right),
            Place::Town => (ARRIVE, Facing::Left),
        }
    }
}

/// Who sells (D46): the warehouse at home, and the town's three shopfronts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Store {
    #[default]
    Warehouse,
    Farm,
    Hardware,
    Garage,
}

impl Store {
    /// The town's shopfronts, from west to east.
    pub const TOWN: [Store; 3] = [Store::Farm, Store::Hardware, Store::Garage];

    /// Its spawn: the bottom-left cell of its footprint.
    pub fn spawn(self) -> &'static str {
        match self {
            Store::Warehouse => "warehouse",
            Store::Farm => "farm",
            Store::Hardware => "hardware",
            Store::Garage => "garage",
        }
    }

    /// Its name at the top of its menu.
    pub fn title(self) -> &'static str {
        match self {
            Store::Warehouse => "WAREHOUSE",
            Store::Farm => "FARM",
            Store::Hardware => "HARDWARE",
            Store::Garage => "GARAGE",
        }
    }

    /// The word on its sign, which fits the board, and in the hint at its door.
    pub fn sign(self) -> &'static str {
        match self {
            Store::Warehouse => "warehouse",
            Store::Farm => "FARM",
            Store::Hardware => "TOOLS",
            Store::Garage => "GARAGE",
        }
    }

    /// The tabs of its menu: the warehouse's four, and a shopfront's one.
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            Store::Warehouse => &Tab::ALL,
            _ => &[Tab::Shop],
        }
    }

    /// Its sprite in `town.sprites`.
    pub fn sprite(self) -> &'static str {
        match self {
            Store::Warehouse => "warehouse",
            Store::Farm => "farm",
            Store::Hardware => "hardware",
            Store::Garage => "garage",
        }
    }
}

/// The town and the trip there and back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    /// The town's cells, copied from the assets at the start.
    pub map: Map,
    /// The pines round the town, drawn and never felled.
    pub pines: Vec<Tree>,
    /// Where the logger is.
    pub place: Place,
    /// Steps of the trip's fade, out and then in, while it runs.
    pub trip: Option<u32>,
    /// Whether walking into the edge does anything: not again after a
    /// refusal until the arrow is let go, so it is refused once a push.
    pub ready: bool,
}

impl Town {
    pub fn new() -> Town {
        let map = Map::load::<World>(MAP);
        let pines = trees::from_map(&map, &mut Ids::new());
        Town {
            map,
            pines,
            place: Place::Home,
            trip: None,
            ready: true,
        }
    }
}

impl Default for Town {
    fn default() -> Self {
        Town::new()
    }
}

/// What keeps the logger from going: only they cross (D46).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Burden {
    /// A piece in their arms.
    Carrying,
    /// The cow's lead in hand, and the sled with it.
    Leading,
    /// At the wheel of the truck.
    Driving,
}

impl Burden {
    /// What the hint bar says.
    pub fn hint(self) -> &'static str {
        match self {
            Burden::Carrying => "put the wood down first",
            Burden::Leading => "let go of cow first",
            Burden::Driving => "town is on foot",
        }
    }
}

/// Whether the logger is in town.
pub fn here(world: &World) -> bool {
    world.town.place == Place::Town
}

/// The map the logger is on.
pub fn map(world: &World) -> &Map {
    if here(world) { &world.town.map } else { &world.map }
}

/// Whether the trip's fade is under way, when the buttons do nothing.
pub fn traveling(world: &World) -> bool {
    world.town.trip.is_some()
}

/// The cell the middle of the logger's feet is in, on the map they are on.
fn feet_cell(world: &World) -> Option<Cell> {
    map(world).cell_at(world.player.body.rect().center())
}

/// Whether the logger's feet are on the edge's way to the other place.
pub fn at_exit(world: &World) -> bool {
    let (spawn, _) = world.town.place.exit();
    feet_cell(world).is_some_and(|cell| map(world).spawns_of(spawn).any(|exit| exit == cell))
}

/// Whether the logger is within two cells of the way out, where the hint bar
/// names it.
pub fn near_exit(world: &World) -> bool {
    let (spawn, _) = world.town.place.exit();
    let Some(at) = feet_cell(world) else { return false };
    (map(world).spawns_of(spawn)).any(|exit| exit.col.abs_diff(at.col) <= 2 && exit.row.abs_diff(at.row) <= 2)
}

/// What the logger would have to leave behind to go, if anything.
pub fn burden(world: &World) -> Option<Burden> {
    if truck::driving(world) {
        Some(Burden::Driving)
    } else if world.carry.is_some() {
        Some(Burden::Carrying)
    } else if world.cow.as_ref().is_some_and(|cow| cow.led) {
        Some(Burden::Leading)
    } else {
        None
    }
}

/// Whether the logger is walking freely: no menu, cut mode, press or stroke,
/// so the arrows walk them.
fn walking(world: &World) -> bool {
    world.menu.is_none() && world.cut.is_none() && world.press.is_none() && world.player.chop.is_none()
}

/// The town's part of a step, first after the clock: the trip's fade, which
/// puts the logger in the other place halfway, or the logger walking into the
/// way out, which starts it, or is refused for what they have with them.
/// Returns whether the trip has the buttons this step.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if let Some(trip) = world.town.trip {
        let fade = world.tuning.town.fade_steps();
        let trip = trip + 1;
        world.town.trip = (trip < 2 * fade).then_some(trip);
        if trip == fade {
            arrive(world);
        }
        return true;
    }
    let (_, way) = world.town.place.exit();
    if input.axis_x() as i32 != way {
        world.town.ready = true;
        return false;
    }
    if !world.town.ready || !walking(world) || !at_exit(world) {
        return false;
    }
    world.town.ready = false;
    if let Some(why) = burden(world) {
        events.push(Event::TripRefused { why });
        return false;
    }
    world.town.trip = Some(0);
    events.push(Event::Traveled { to: world.town.place.other() });
    true
}

/// Halfway through the trip, in the dark: the logger stands at the other
/// place's way in, facing into it, and the view follows them there.
fn arrive(world: &mut World) {
    let to = world.town.place.other();
    world.town.place = to;
    let (spawn, facing) = to.entry();
    let map = map(world);
    let cell = (map.spawns_of(spawn).next()).unwrap_or_else(|| panic!("the map has a `{spawn}`"));
    let player = Player {
        facing,
        ..Player::on_cell(map, cell)
    };
    let camera = camera::follow(player.feet(), map);
    (world.player, world.camera) = (player, camera);
}

/// How bright the world is through the trip's fade, from 1 down to 0 and back.
pub fn brightness(world: &World) -> f32 {
    let fade = world.tuning.town.fade_steps() as f32;
    match world.town.trip {
        None => 1.0,
        Some(trip) => ((trip as f32 - fade).abs() / fade).min(1.0),
    }
}

/// The bottom-left of a shopfront's footprint in the town, where its sprite's
/// origin goes.
pub fn base(map: &Map, store: Store) -> Vec2 {
    let cell = (map.spawns_of(store.spawn()).next()).unwrap_or_else(|| panic!("town.map has a {store:?}"));
    let rect = map.cell_rect(cell);
    vec2(rect.x, rect.bottom())
}

/// A shopfront's door zone in the world: where `a` opens its menu.
pub fn door_zone(map: &Map, store: Store) -> Rect {
    let (dc, dr, w, h) = DOOR_CELLS;
    let spawn = (map.spawns_of(store.spawn()).next()).unwrap_or_else(|| panic!("town.map has a {store:?}"));
    let first = map.cell_rect(Cell::new(spawn.col + dc, spawn.row + dr));
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// The shopfront at whose door the middle of the logger's feet is, in town.
pub fn door(world: &World) -> Option<Store> {
    if !here(world) {
        return None;
    }
    let feet = world.player.body.rect().center();
    Store::TOWN.into_iter().find(|&store| door_zone(&world.town.map, store).contains(feet))
}

/// In town, a fresh press of `a` at a door opens that shopfront's menu, and the
/// logger stands still. Returns whether it opened.
pub fn press(world: &mut World, input: &Input) -> bool {
    if !input.newly_pressed(&world.prev_input).a || world.menu.is_some() {
        return false;
    }
    let Some(store) = door(world) else { return false };
    world.menu = Some(Menu {
        tab: Tab::Shop,
        row: 0,
        store,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// A shopfront of the town or a pine there, sorted by the y of its foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Shop(usize),
    Pine(usize),
    Player,
}

/// The town's frame in the world, under the light layer: the ground, the
/// shadows, and the shopfronts, the pines and the logger sorted by the y of
/// their feet, each shopfront with its sign.
pub fn draw(world: &World, d: &mut DrawList) {
    let map = &world.town.map;
    let view = camera::view(world.camera);
    d.tiles(map).tag("map", MAP_ID);
    for (index, store) in Store::TOWN.into_iter().enumerate() {
        d.sprite(store.sprite(), base(map, store) + SHOP_SHADOW)
            .blend(Blend::Darker)
            .tag(SHOP_SHADOW_TAG, index as u32);
    }
    trees::draw_shadows(&world.town.pines, &[], map, view, d);
    player::draw_shadow(&world.player, d);
    let mut things: Vec<(i32, Thing)> = Vec::new();
    for (index, store) in Store::TOWN.into_iter().enumerate() {
        things.push((base(map, store).y as i32, Thing::Shop(index)));
    }
    for (index, pine) in world.town.pines.iter().enumerate() {
        let root = trees::root(map, pine);
        if trees::may_show(root, view) {
            things.push((root.y as i32, Thing::Pine(index)));
        }
    }
    things.push((world.player.feet().y as i32, Thing::Player));
    things.sort();
    for (_, thing) in things {
        match thing {
            Thing::Shop(index) => {
                let store = Store::TOWN[index];
                let at = base(map, store);
                d.sprite(store.sprite(), at).tag(SHOP_TAG, index as u32);
                let sign = store.sign();
                let left = at.x + (SHOP_W - 8.0 * sign.len() as f32) / 2.0;
                d.text(vec2(left, at.y - SIGN_UP), sign, SIGN_COLOR).tag(SIGN_TAG, index as u32);
            }
            Thing::Pine(index) => trees::draw(&world.town.pines[index], map, d),
            Thing::Player => player::draw(&world.player, &world.tuning.player, d),
        }
    }
}

/// The trip's fade runs no longer than its two halves; a shopfront's menu is
/// open only in town, on its one tab, and the warehouse's only at home; no
/// cow is led and no truck driven in town.
pub fn check(world: &World) -> Result<(), String> {
    if let Some(trip) = world.town.trip
        && trip >= 2 * world.tuning.town.fade_steps()
    {
        return Err(format!("the trip's fade is at {trip}, past its {}", 2 * world.tuning.town.fade_steps()));
    }
    if let Some(menu) = world.menu {
        if (menu.store == Store::Warehouse) == here(world) {
            return Err(format!("the {:?}'s menu is open with the logger at {:?}", menu.store, world.town.place));
        }
        if !menu.store.tabs().contains(&menu.tab) {
            return Err(format!("the {:?}'s menu is on its tab {:?}", menu.store, menu.tab));
        }
    }
    if here(world) && burden(world).is_some() {
        return Err(format!("in town with {:?}", burden(world)));
    }
    Ok(())
}

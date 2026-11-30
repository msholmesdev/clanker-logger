//! The game: a logger in a clearing of pine woods, with the warehouse, a pond and
//! the rail line (M1 to M9 of `docs/plan.md`). The logger walks, standing trees
//! and buildings stop them, and the camera follows. Facing a tree they chop it
//! down with the axe, the way they face, onto the cells a ghost shows; at a
//! trunk lying down they buck it into pieces at a mark they slide along it; and
//! they carry the pieces one at a time to the warehouse's stock. There, a menu
//! fills orders from the stock for money, sells the rest as scrap, and has a
//! shop. The shop's cow, led, follows their trail with a sled that takes a
//! whole trunk, and its saplings, planted, grow each morning into pines.
//!
//! Each system is a module with its types, its step and its draw: `player`,
//! `trees`, `felling`, `wood`, `bucking`, `haul`, `cow`, `warehouse`, `orders`,
//! `shop`, `planting`, `menu`, `rail`, `smoke`, `clock`, `sound`, `camera`, `hud`
//! (the hint bar), `save` (what a save keeps, D29), and `scenarios`, the starts that
//! tests and `sim` begin from. Its tuning is `tuning.toml`, its asset files are in `assets/`, and its
//! tests are in `tests/`. `cargo sim` runs it headless; `cargo play` opens its
//! window.

pub mod bucking;
pub mod camera;
pub mod clock;
pub mod cow;
pub mod felling;
pub mod haul;
pub mod hud;
pub mod menu;
pub mod orders;
pub mod planting;
pub mod player;
pub mod rail;
pub mod save;
pub mod scenarios;
pub mod shop;
pub mod smoke;
pub mod sound;
pub mod trees;
pub mod warehouse;
pub mod wood;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub use bucking::{BuckingTuning, Cut};
pub use clock::{Clock, ClockTuning};
pub use cow::{Cow, CowTuning};
pub use felling::FellingTuning;
pub use haul::HaulTuning;
pub use hud::HudTuning;
pub use menu::{Menu, Tab};
pub use orders::{Order, OrdersTuning};
pub use planting::{PlantingTuning, Sapling};
pub use shop::{Item, ShopTuning};
pub use player::{Facing, Player, PlayerTuning};
pub use rail::{Rail, RailTuning, Train};
pub use save::Kept;
pub use trees::{Look, Species, Stump, Tree};
pub use warehouse::WarehouseTuning;
pub use wood::{Piece, Trunk};

/// The one map, in `assets/homestead.map`.
pub const MAP: &str = "homestead";

/// The tag of the warehouse's sprite, of its shadow, and of the player's.
pub const WAREHOUSE_TAG: &str = "warehouse";
pub const WAREHOUSE_SHADOW_TAG: &str = "warehouse_shadow";

/// How far down and right of the warehouse its shadow, its own sprite drawn
/// darker, falls (D20).
pub const WAREHOUSE_SHADOW: Vec2 = vec2(4.0, 3.0);
pub const PLAYER_TAG: &str = "player";

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: a scenario of `scenarios.rs`.
    pub start: String,
    /// The clear color, seen only past the map's edge.
    pub bg_color: Color,
    pub player: PlayerTuning,
    pub felling: FellingTuning,
    pub bucking: BuckingTuning,
    pub haul: HaulTuning,
    pub warehouse: WarehouseTuning,
    pub orders: OrdersTuning,
    pub shop: ShopTuning,
    pub cow: CowTuning,
    pub rail: RailTuning,
    pub clock: ClockTuning,
    pub planting: PlantingTuning,
    pub hud: HudTuning,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The axe bit tree `tree`, which has now taken `chops`.
    Chopped { tree: u32, chops: u32 },
    /// The last chop of tree `tree` was refused: its fall `toward` is blocked.
    FellRefused { tree: u32, toward: Facing },
    /// Tree `tree` fell `toward` and is now trunk `trunk`, `meters` long, and a
    /// stump.
    TreeFelled {
        tree: u32,
        trunk: u32,
        toward: Facing,
        meters: f32,
    },
    /// The axe bit at the cut mark on trunk `trunk`, `bites` times now.
    CutStruck { trunk: u32, bites: u32 },
    /// Trunk `trunk` was cut in two: `into` the butt side, which keeps its id,
    /// and the tip side, `meters` long each.
    Bucked {
        trunk: u32,
        into: [u32; 2],
        meters: [f32; 2],
    },
    /// The logger lifted piece `trunk`, which weighs `kg`.
    Lifted { trunk: u32, kg: u32 },
    /// Piece `trunk`, which weighs `kg`, is over the limit and stays down.
    LiftRefused { trunk: u32, kg: u32 },
    /// The logger put piece `trunk` down on the ground.
    PutDown { trunk: u32 },
    /// Piece `trunk` would lie where it is blocked, and stays carried.
    PutDownRefused { trunk: u32 },
    /// Piece `piece` went into stock, which now holds `stock` pieces.
    Delivered { piece: u32, stock: u32 },
    /// The stock is full, and piece `piece` stays carried.
    StockFull { piece: u32 },
    /// Order `order` was filled from stock and paid `pay`; there is `money` now.
    OrderFilled { order: u32, pay: u32, money: u32 },
    /// The stock is `short` pieces of what order `order` asks for.
    OrderRefused { order: u32, short: u32 },
    /// Piece `piece` was sold from stock as scrap for `pay`; there is `money` now.
    ScrapSold { piece: u32, pay: u32, money: u32 },
    /// `item` was bought for `price`, leaving `money`.
    Bought { item: Item, price: u32, money: u32 },
    /// `item` costs `price`, more than the `money` there is.
    PurchaseRefused { item: Item, price: u32, money: u32 },
    /// The logger took the cow's lead.
    LeadTaken,
    /// The logger let go of the cow's lead.
    LeadDropped,
    /// Piece `trunk`, which weighs `kg`, went onto the cow's sled.
    Loaded { trunk: u32, kg: u32 },
    /// A train running `heading` is due: the signals flash and the track closes.
    TrainDue { heading: Facing },
    /// The crossing's lamps changed while it warns of a train: the bell rings.
    Bell,
    /// The train stopped short of something on the track.
    TrainHeld,
    /// The train running `heading` has left the map, and the track is open.
    TrainPassed { heading: Facing },
    /// The logger went to sleep on day `day`.
    Slept { day: u32 },
    /// Day `day` began, after sleep or not.
    Morning { day: u32, slept: bool },
    /// Order `order`, the one that had waited longest, left the board in the
    /// morning's bookkeeping.
    OrderRotated { order: u32 },
    /// Sapling `sapling` was planted in `cell`, leaving `left` in hand.
    Planted { sapling: u32, cell: Cell, left: u32 },
    /// `cell` takes no sapling, `why`, and none was planted.
    PlantRefused { cell: Cell, why: planting::Refusal },
    /// Sapling `tree` grew into a standing tree, with the same id, in the
    /// morning.
    TreeGrown { tree: u32 },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The homestead, copied from the assets at the start. Standing trees set
    /// their trunk's cell to the solid kind `trunk` (A101).
    pub map: Map,
    pub ids: Ids,
    pub player: Player,
    /// The standing trees, in the order they came, each owning one cell of the
    /// hidden tree grid.
    pub trees: Vec<Tree>,
    /// The stumps of felled trees, in the order they fell.
    pub stumps: Vec<Stump>,
    /// The saplings planted and growing, in the order they were planted, each
    /// owning one cell of the tree grid as a tree does.
    pub planted: Vec<Sapling>,
    /// Saplings bought and not yet planted.
    pub saplings: u32,
    /// The felled trunks and the pieces bucked from them, lying on the ground:
    /// in the order the trees fell, each trunk's pieces in order along it.
    pub trunks: Vec<Trunk>,
    /// Cut mode, while it is open.
    pub cut: Option<Cut>,
    /// Steps `a` has been held at a piece, until it is let go as a tap or held
    /// long enough to lift.
    pub press: Option<u32>,
    /// The piece the logger carries, if any.
    pub carry: Option<Piece>,
    /// The pieces in the warehouse's stock, in the order they came.
    pub stock: Vec<Piece>,
    /// The orders on the board, a row each.
    pub orders: Vec<Order>,
    /// Dollars, from orders and scrap.
    pub money: u32,
    /// What has been bought at the shop, in the order it was.
    pub bought: Vec<Item>,
    /// The warehouse's menu, while it is open.
    pub menu: Option<Menu>,
    /// The cow and its sled, once bought.
    pub cow: Option<Cow>,
    /// The rail line: the schedule, the train out on it, and its smoke.
    pub rail: Rail,
    /// The day's count, the step of the day, and sleep.
    pub clock: Clock,
    /// The warehouse's spawn: the bottom-left cell of its footprint.
    pub warehouse: Cell,
    /// The top-left of the view in the world, in whole pixels.
    pub camera: Vec2,
    /// The input of the last step, for the buttons newly pressed.
    pub prev_input: Input,
}

impl World {
    /// The bottom-left corner of the warehouse's footprint, where its sprite's
    /// origin goes.
    pub fn warehouse_base(&self) -> Vec2 {
        let cell = self.map.cell_rect(self.warehouse);
        vec2(cell.x, cell.bottom())
    }

    /// The map's area in the world.
    pub fn map_rect(&self) -> Rect {
        map_rect(&self.map)
    }
}

/// A map's area in the world.
pub fn map_rect(map: &Map) -> Rect {
    let (x, y) = map.at();
    let (w, h) = map.cell_size();
    Rect::new(
        x as f32,
        y as f32,
        (map.width() * w) as f32,
        (map.height() * h) as f32,
    )
}

/// A sprite of the world, in the order they are drawn: by the y of their foot,
/// so what is nearer the bottom of the screen is in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Warehouse,
    Stump(usize),
    Sapling(usize),
    Tree(usize),
    Cow,
    Player,
    /// A car of the train or a signal: an index into `rail::drawables`.
    Rail(usize),
}

impl Game for World {
    const NAME: &'static str = "logger";
    const TITLE: &'static str = "Logger";

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "logger.sprites",
            bytes: include_bytes!("../assets/logger.sprites"),
        },
        AssetFile {
            name: "world.sprites",
            bytes: include_bytes!("../assets/world.sprites"),
        },
        AssetFile {
            name: "cow.sprites",
            bytes: include_bytes!("../assets/cow.sprites"),
        },
        AssetFile {
            name: "train.sprites",
            bytes: include_bytes!("../assets/train.sprites"),
        },
        AssetFile {
            name: "homestead.map",
            bytes: include_bytes!("../assets/homestead.map"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let map = Map::load::<World>(MAP);
        let mut ids = Ids::new();
        let trees = trees::from_map(&map, &mut ids);
        let start = map.spawns_of("start").next().expect("homestead.map has a start");
        let warehouse = (map.spawns_of("warehouse").next())
            .expect("homestead.map has a warehouse");
        let player = Player::on_cell(&map, start);
        let rail = Rail::new(&tuning.rail);
        let mut world = World {
            rng: Rng::new(seed),
            camera: camera::follow(player.feet(), &map),
            tuning,
            map,
            ids,
            player,
            trees,
            stumps: Vec::new(),
            planted: Vec::new(),
            saplings: 0,
            trunks: Vec::new(),
            cut: None,
            press: None,
            carry: None,
            stock: Vec::new(),
            orders: Vec::new(),
            money: 0,
            bought: Vec::new(),
            menu: None,
            cow: None,
            rail,
            clock: Clock::new(),
            warehouse,
            prev_input: Input::NONE,
        };
        let start = world.tuning.start.clone();
        scenarios::build(&mut world, &start);
        cow::arrive(&mut world);
        orders::top_up(&mut world);
        world.camera = camera::follow(world.player.feet(), &world.map);
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        // Asleep, the buttons do nothing; the last step's buttons are still the
        // ones held, so a button held through sleep is not pressed anew after it.
        let held = *input;
        let asleep = clock::asleep(self);
        let input = if asleep { &Input::NONE } else { input };
        clock::step(self, events);
        trees::step(&mut self.trees);
        orders::top_up(self);
        let busy = if self.menu.is_some() {
            menu::step(self, input, events);
            true
        } else if self.cut.is_some() {
            bucking::step(self, input, events)
        } else if self.carry.is_some() {
            haul::step_loaded(self, input, events);
            false
        } else {
            felling::step(self, input, events)
                || haul::step(self, input, events)
                || cow::press(self, input, events)
                || menu::open(self, input)
                || planting::press(self, input, events)
        };
        self.rail.held_back = false;
        if !busy {
            let heavy = haul::heavy(self);
            let (before, fences) = (self.player.body, rail::fences(self));
            player::step(&mut self.player, &self.map, input, &self.tuning.player, heavy);
            self.rail.held_back = rail::gate(&mut self.player.body, before, &self.map, &fences);
        }
        cow::step(self);
        // The line keeps to the clock, which stands still through sleep's fade.
        if !asleep {
            rail::step(self, events);
        }
        self.camera = camera::follow(self.player.feet(), &self.map);
        self.prev_input = held;
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
        d.camera(self.camera);
        d.tiles(&self.map).tag("map", 0);
        warehouse::draw_zone(self, d);
        let view = camera::view(self.camera);
        // Shadows lie on the ground, under every figure, all in one run so two
        // that overlap darken once (D20); then the trunks lying on it, which
        // every figure stands over.
        d.sprite("warehouse", self.warehouse_base() + WAREHOUSE_SHADOW)
            .blend(Blend::Darker)
            .tag(WAREHOUSE_SHADOW_TAG, 0);
        trees::draw_shadows(&self.trees, &self.stumps, &self.map, view, d);
        planting::draw_shadows(self, view, d);
        wood::draw_shadows(&self.trunks, &self.map, view, d);
        cow::draw_shadow(self, d);
        rail::draw_shadows(self, view, d);
        player::draw_shadow(&self.player, d);
        wood::draw(&self.trunks, &self.map, view, d);
        warehouse::draw_pile(self, d);
        cow::draw_ground(self, d);
        felling::draw_ground(self, d);
        haul::draw_ground(self, d);
        planting::draw_ground(self, d);

        let mut things: Vec<(i32, Thing)> = Vec::new();
        things.push((self.warehouse_base().y as i32, Thing::Warehouse));
        for (index, tree) in self.trees.iter().enumerate() {
            let root = trees::root(&self.map, tree);
            if trees::may_show(root, view) {
                things.push((root.y as i32, Thing::Tree(index)));
            }
        }
        for (index, stump) in self.stumps.iter().enumerate() {
            let root = trees::stump_root(&self.map, stump);
            if trees::may_show(root, view) {
                things.push((root.y as i32, Thing::Stump(index)));
            }
        }
        for (index, young) in self.planted.iter().enumerate() {
            let root = planting::root(&self.map, young);
            if trees::may_show(root, view) {
                things.push((root.y as i32, Thing::Sapling(index)));
            }
        }
        if let Some(cow) = &self.cow {
            things.push((cow.at().1, Thing::Cow));
        }
        things.push((self.player.feet().y as i32, Thing::Player));
        for (index, (foot, at, ..)) in rail::drawables(self).into_iter().enumerate() {
            let tall = (foot as f32 - at.y).max(0.0);
            if Rect::new(at.x - 10.0, foot as f32 - tall - 32.0, 30.0, tall + 36.0).overlaps(view) {
                things.push((foot, Thing::Rail(index)));
            }
        }
        things.sort();

        // A tree drawn after the logger whose canopy covers the middle row of
        // their head from side to side hides them: their cap is drawn over it. A
        // head only partly behind a tree shows itself, so it gets no cap.
        let head = player::head(&self.player, &self.tuning.player).center();
        let across = [head - vec2(3.0, 0.0), head, head + vec2(3.0, 0.0)];
        let mut behind = false;
        let mut hidden = false;
        for (_, thing) in &things {
            match thing {
                Thing::Player => behind = true,
                Thing::Tree(index) if behind => {
                    let tree = &self.trees[*index];
                    hidden |= across.iter().all(|&at| trees::hides(&self.map, tree, at));
                }
                _ => {}
            }
        }

        for (_, thing) in things {
            match thing {
                Thing::Warehouse => {
                    d.sprite("warehouse", self.warehouse_base()).tag(WAREHOUSE_TAG, 0);
                }
                Thing::Stump(index) => trees::draw_stump(&self.stumps[index], &self.map, d),
                Thing::Sapling(index) => planting::draw(&self.planted[index], &self.map, d),
                Thing::Tree(index) => trees::draw(&self.trees[index], &self.map, d),
                Thing::Cow => cow::draw(self, d),
                Thing::Rail(index) => rail::draw_one(self, index, d),
                Thing::Player => {
                    player::draw_axe(&self.player, true, d);
                    haul::draw_load(self, true, d);
                    player::draw(&self.player, &self.tuning.player, d);
                    player::draw_axe(&self.player, false, d);
                    haul::draw_load(self, false, d);
                }
            }
        }
        if hidden {
            player::draw_cap(&self.player, &self.tuning.player, d);
        }
        felling::draw(self, d);
        bucking::draw(self, d);
        haul::draw(self, d);
        planting::draw_ghost(self, d);
        smoke::draw(self, d);
        clock::draw_lights(self, d);

        player::draw_debug(&self.player, d);
        felling::draw_debug(&self.player, d);
        trees::draw_debug(&self.trees, &self.map, view, d);
        cow::draw_debug(self, d);
        rail::draw_debug(self, d);
        d.camera(vec2(0.0, 0.0));
        menu::draw(self, d);
        hud::draw(self, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        player::check(&self.player, &self.map)?;
        trees::check(&self.trees, &self.map)?;
        trees::check_stumps(&self.stumps, &self.map)?;
        planting::check(self)?;
        wood::check(&self.trunks, &self.map)?;
        felling::check(self)?;
        bucking::check(self)?;
        haul::check(self)?;
        warehouse::check(self)?;
        orders::check(self)?;
        shop::check(self)?;
        menu::check(self)?;
        cow::check(self)?;
        rail::check(self)?;
        clock::check(self)?;
        camera::check(self.camera, &self.map)
    }

    fn sound(event: &Event) -> Option<&'static str> {
        sound::of(event)
    }

    fn saves(event: &Event) -> bool {
        save::saves(event)
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&save::kept(self)))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        save::load(seed, tuning, save)
    }
}

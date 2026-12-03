//! The warehouse's menu (D5, D26), worked with the buttons alone. In the drop
//! zone with empty hands and nothing at hand, `a` opens it and the logger stands
//! still. It has four tabs, which left and right turn through: the orders
//! board, the stock by kind, the shop, and sleep (D29). Up and down pick a row,
//! and `a` acts on it: fills the order, sells one piece of that kind as scrap,
//! buys the item, or sleeps till morning. `b` closes it. What `a` would do is `offer`, which the hint bar names.
//!
//! A shopfront in town (D46) opens the same menu at its door, `town::press`,
//! with one tab, its shop, of what it sells, and its name for a title.
//!
//! On the shop's tab, the item picked is described at the panel's foot, under
//! a rule, in a line or two (`about`, D48), so the player knows what it does
//! before buying it.
//!
//! It is drawn in screen space, a panel of ink over the world, as rows of text
//! `rows` lays out, so a test reads the same rows the frame draws.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::bucking::meters_text;
use crate::hud::{BAND_COLOR, HUD_TAG, KEY_COLOR, TEXT_COLOR};
use crate::{Event, Store, World, clock, felling, orders, shop, warehouse};

/// The id of the menu's draw commands under the `hud` tag; the hint bar's is 0.
pub const MENU_ID: u32 = 1;

/// The panel, the left edge of its text, and the columns of text across it.
pub const PANEL: Rect = Rect::new(24.0, 16.0, 272.0, 128.0);
pub const TEXT_LEFT: f32 = 32.0;
pub const COLUMNS: usize = 32;

/// The tops of the title, the tabs, the rule under them and the first row, and
/// the height of a row.
pub const TITLE_Y: f32 = 22.0;
pub const TABS_Y: f32 = 34.0;
pub const RULE_Y: f32 = 45.0;
pub const ROWS_Y: f32 = 50.0;
pub const ROW_H: f32 = 10.0;

/// The rule over the item's description at the panel's foot, the top of its
/// first line, and the most lines it takes.
pub const ABOUT_RULE_Y: f32 = 117.0;
pub const ABOUT_Y: f32 = 122.0;
pub const ABOUT_LINES: usize = 2;

/// Text that is not the point of its row, and a price out of reach: the
/// palette's light stone and light red.
pub const DIM_COLOR: Color = Color::hex(0x9a9ba3);
pub const SHORT_COLOR: Color = Color::hex(0xd4594a);

/// A tab of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    Orders,
    Stock,
    Shop,
    Sleep,
}

impl Tab {
    /// The tabs from left to right.
    pub const ALL: [Tab; 4] = [Tab::Orders, Tab::Stock, Tab::Shop, Tab::Sleep];

    /// The tab `way` to the right of this one, round the ends.
    pub fn turned(self, way: i32) -> Tab {
        let count = Tab::ALL.len() as i32;
        let index = Tab::ALL.iter().position(|&tab| tab == self).unwrap_or(0) as i32;
        Tab::ALL[(index + way).rem_euclid(count) as usize]
    }
}

/// The menu, while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Menu {
    pub tab: Tab,
    /// The row picked, from the top; 0 on a tab with none.
    pub row: u32,
    /// Whose menu it is: the warehouse's, or a shopfront's in town (D46).
    #[serde(default)]
    pub store: Store,
}

/// Whose menu is open, the warehouse's when none is.
pub fn store(world: &World) -> Store {
    world.menu.map_or(Store::Warehouse, |menu| menu.store)
}

/// What `a` would do on the row picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Fill the order: the stock holds its count.
    Fill,
    /// The order is this many pieces short.
    Short(u32),
    /// Sell one piece of the kind as scrap, for this much.
    Sell(u32),
    /// Buy the item.
    Buy,
    /// The item costs this much more than the money there is.
    Poor(u32),
    /// The item is owned already.
    Owned,
    /// Sleep till morning.
    Sleep,
    /// It is day: no sleep till dusk.
    NotTired,
    /// The tab has no rows.
    Nothing,
}

/// How many rows `tab` has.
pub fn row_count(world: &World, tab: Tab) -> u32 {
    match tab {
        Tab::Orders => world.orders.len() as u32,
        Tab::Stock => orders::kinds(&world.stock).len() as u32,
        Tab::Shop => shop::for_sale(world, store(world)).len() as u32,
        Tab::Sleep => 1,
    }
}

/// What `a` would do now, with the menu open; `Nothing` with it shut.
pub fn offer(world: &World) -> Offer {
    let Some(menu) = world.menu else { return Offer::Nothing };
    let row = menu.row as usize;
    match menu.tab {
        Tab::Orders => match world.orders.get(row) {
            Some(order) => match order.count - order.have(&world.stock) {
                0 => Offer::Fill,
                short => Offer::Short(short),
            },
            None => Offer::Nothing,
        },
        Tab::Stock => match orders::kinds(&world.stock).get(row) {
            Some(&(species, half_meters, _)) => Offer::Sell(world.tuning.orders.scrap(species, half_meters)),
            None => Offer::Nothing,
        },
        Tab::Shop => match shop::for_sale(world, menu.store).get(row) {
            Some(&item) if shop::owned(world, item) => Offer::Owned,
            Some(&item) => match item.price(&world.tuning.shop).saturating_sub(world.money) {
                0 => Offer::Buy,
                short => Offer::Poor(short),
            },
            None => Offer::Nothing,
        },
        Tab::Sleep if clock::can_sleep(world) => Offer::Sleep,
        Tab::Sleep => Offer::NotTired,
    }
}

/// Whether a fresh press of `a` would open the menu: in the drop zone, with
/// empty hands, no tree in reach, no piece at hand, and no cow to lead or sled
/// to unload first.
pub fn can_open(world: &World) -> bool {
    world.menu.is_none()
        && !crate::town::here(world)
        && world.carry.is_none()
        && world.cut.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
        && warehouse::in_zone(world)
        && felling::target(&world.player, &world.map, &world.trees).is_none()
        && crate::haul::piece_at_hand(world).is_none()
        && !crate::truck::driving(world)
        && !crate::truck::can_board(world)
        && crate::cow::offer(world).is_none()
}

/// Opens the menu on a fresh press of `a` where it can open, after felling and
/// lifting have had the press. Returns whether it opened.
pub fn open(world: &mut World, input: &Input) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !can_open(world) {
        return false;
    }
    world.menu = Some(Menu {
        tab: Tab::Orders,
        row: 0,
        store: Store::Warehouse,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// One step with the menu open: `b` closes it, left and right turn the tabs of
/// a menu that has more than one, up and down pick a row, and `a` acts on it.
/// Each on a fresh press. The logger stands still throughout.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let Some(mut menu) = world.menu else { return };
    let pressed = input.newly_pressed(&world.prev_input);
    world.player.idle = world.player.idle.saturating_add(1);
    if pressed.b {
        world.menu = None;
        return;
    }
    let turn = i32::from(pressed.right) - i32::from(pressed.left);
    if turn != 0 && menu.store.tabs().len() > 1 {
        menu.tab = menu.tab.turned(turn);
        menu.row = 0;
    }
    if pressed.up {
        menu.row = menu.row.saturating_sub(1);
    }
    if pressed.down {
        menu.row += 1;
    }
    menu.row = menu.row.min(row_count(world, menu.tab).saturating_sub(1));
    if pressed.a {
        let row = menu.row as usize;
        match menu.tab {
            Tab::Orders => {
                orders::fill(world, row, events);
            }
            Tab::Stock => {
                if let Some(&(species, half_meters, _)) = orders::kinds(&world.stock).get(row) {
                    orders::sell_scrap(world, species, half_meters, events);
                }
            }
            Tab::Shop => {
                if let Some(&item) = shop::for_sale(world, menu.store).get(row) {
                    shop::buy(world, item, events);
                }
            }
            Tab::Sleep => {
                // Asleep, the menu is shut.
                if clock::sleep(world, events) {
                    return;
                }
            }
        }
        menu.row = menu.row.min(row_count(world, menu.tab).saturating_sub(1));
    }
    world.menu = Some(menu);
}

/// A run of text in a row: the column it starts at, and its color.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub col: usize,
    pub text: String,
    pub color: Color,
}

fn part(col: usize, text: impl Into<String>, color: Color) -> Part {
    Part {
        col,
        text: text.into(),
        color,
    }
}

/// The rows of `tab`, each a few runs of text, without the mark on the row
/// picked. A tab with nothing in it has one row saying so.
pub fn rows(world: &World, tab: Tab) -> Vec<Vec<Part>> {
    let rows: Vec<Vec<Part>> = match tab {
        Tab::Orders => (world.orders.iter())
            .map(|order| {
                let have = order.have(&world.stock);
                let wood = format!(
                    "{} {} {} m",
                    order.count,
                    order.species.name(),
                    meters_text(order.half_meters)
                );
                let ready = if have >= order.count { KEY_COLOR } else { DIM_COLOR };
                vec![
                    part(2, wood, TEXT_COLOR),
                    part(17, format!("${}", order.pay), TEXT_COLOR),
                    part(23, format!("have {have}/{}", order.count), ready),
                ]
            })
            .collect(),
        Tab::Stock => (orders::kinds(&world.stock).into_iter())
            .map(|(species, half_meters, count)| {
                let wood = format!("{count} {} {} m", species.name(), meters_text(half_meters));
                let scrap = world.tuning.orders.scrap(species, half_meters);
                let mut row = vec![
                    part(2, wood, TEXT_COLOR),
                    part(16, format!("${scrap} each"), TEXT_COLOR),
                ];
                if orders::wanted(&world.orders, species, half_meters) {
                    row.push(part(26, "wanted", KEY_COLOR));
                }
                row
            })
            .collect(),
        Tab::Shop => (shop::for_sale(world, store(world)).into_iter())
            .map(|item| {
                let price = item.price(&world.tuning.shop);
                let cost = if shop::owned(world, item) {
                    part(24, "owned", DIM_COLOR)
                } else if world.money >= price {
                    part(24, format!("${price}"), TEXT_COLOR)
                } else {
                    part(24, format!("${price}"), SHORT_COLOR)
                };
                vec![part(2, item.name(&world.tuning.shop), TEXT_COLOR), cost]
            })
            .collect(),
        Tab::Sleep if clock::can_sleep(world) => vec![vec![part(2, "Sleep till morning", TEXT_COLOR)]],
        Tab::Sleep => vec![vec![part(2, "Sleep after dusk", DIM_COLOR)]],
    };
    if !rows.is_empty() {
        return rows;
    }
    let empty = match tab {
        Tab::Orders => "No orders.",
        Tab::Stock => "No wood in stock.",
        Tab::Shop => "Nothing for sale.",
        Tab::Sleep => "",
    };
    vec![vec![part(2, empty, DIM_COLOR)]]
}

/// The description of the item picked on the shop's tab, wrapped to the
/// panel's columns; none on another tab or with the menu shut.
pub fn about(world: &World) -> Vec<String> {
    let Some(menu) = world.menu else { return Vec::new() };
    if menu.tab != Tab::Shop {
        return Vec::new();
    }
    let Some(&item) = shop::for_sale(world, menu.store).get(menu.row as usize) else {
        return Vec::new();
    };
    wrap(&item.about(&world.tuning), COLUMNS)
}

/// `text` broken into lines of at most `columns` glyphs, at spaces.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= columns => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// The title's runs: the name, the day and its part, and the money at the
/// right edge.
pub fn title(world: &World) -> Vec<Part> {
    let money = format!("${}", world.money);
    vec![
        part(0, store(world).title(), TEXT_COLOR),
        part(11, clock::label(world), DIM_COLOR),
        part(COLUMNS.saturating_sub(money.len()), money, KEY_COLOR),
    ]
}

/// The tabs' runs, the open one in the keys' yellow: the stock's with how full
/// it is. A shopfront's one tab is what it has for sale.
pub fn tabs(world: &World, open: Tab) -> Vec<Part> {
    if store(world) != Store::Warehouse {
        return vec![part(0, "For sale", KEY_COLOR)];
    }
    let color = |tab: Tab| if tab == open { KEY_COLOR } else { DIM_COLOR };
    let stock = format!("Stock {}/{}", world.stock.len(), warehouse::capacity(world));
    vec![
        part(0, "Orders", color(Tab::Orders)),
        part(8, stock, color(Tab::Stock)),
        part(21, "Shop", color(Tab::Shop)),
        part(27, "Sleep", color(Tab::Sleep)),
    ]
}

/// A row's runs as one line of plain text, each at its column.
pub fn line(parts: &[Part]) -> String {
    let mut line = String::new();
    for part in parts {
        while line.len() < part.col {
            line.push(' ');
        }
        line.push_str(&part.text);
    }
    line
}

/// The open menu as plain text, as it is drawn: the title, the tabs, the open
/// tab's rows, the one picked marked `>`, and on the shop's tab the item
/// picked described. Empty with the menu shut.
pub fn lines(world: &World) -> Vec<String> {
    let Some(menu) = world.menu else { return Vec::new() };
    let mut lines = vec![line(&title(world)), line(&tabs(world, menu.tab))];
    let picked = (row_count(world, menu.tab) > 0).then_some(menu.row as usize);
    for (index, row) in rows(world, menu.tab).iter().enumerate() {
        let mark = if picked == Some(index) { ">" } else { "" };
        lines.push(format!("{mark}{}", &line(row)[mark.len()..]));
    }
    lines.extend(about(world));
    lines
}

/// The menu, in screen space, under the hint bar: the panel, the title with the
/// money, the tabs, the open tab's rows, a `>` before the one picked, and the
/// item picked described at the foot under a rule.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(menu) = world.menu else { return };
    d.rect(PANEL, BAND_COLOR).tag(HUD_TAG, MENU_ID);
    d.rect_outline(PANEL, TEXT_COLOR).tag(HUD_TAG, MENU_ID);
    let put = |d: &mut DrawList, y: f32, parts: &[Part]| {
        for part in parts {
            let at = vec2(TEXT_LEFT + 8.0 * part.col as f32, y);
            d.text(at, part.text.as_str(), part.color).tag(HUD_TAG, MENU_ID);
        }
    };
    put(d, TITLE_Y, &title(world));
    put(d, TABS_Y, &tabs(world, menu.tab));
    let rule = Rect::new(TEXT_LEFT, RULE_Y, 8.0 * COLUMNS as f32, 1.0);
    d.rect(rule, DIM_COLOR).tag(HUD_TAG, MENU_ID);
    let picked = (row_count(world, menu.tab) > 0).then_some(menu.row as usize);
    for (index, row) in rows(world, menu.tab).iter().enumerate() {
        let y = ROWS_Y + ROW_H * index as f32;
        if picked == Some(index) {
            put(d, y, &[part(0, ">", KEY_COLOR)]);
        }
        put(d, y, row);
    }
    let about = about(world);
    if !about.is_empty() {
        let rule = Rect::new(TEXT_LEFT, ABOUT_RULE_Y, 8.0 * COLUMNS as f32, 1.0);
        d.rect(rule, DIM_COLOR).tag(HUD_TAG, MENU_ID);
        for (index, text) in about.iter().enumerate() {
            put(d, ABOUT_Y + ROW_H * index as f32, &[part(0, text.as_str(), DIM_COLOR)]);
        }
    }
}

/// The menu is open only with empty hands, cut mode shut, no press and no swing
/// under way, and its row is one its tab has.
pub fn check(world: &World) -> Result<(), String> {
    let Some(menu) = world.menu else { return Ok(()) };
    if world.carry.is_some() || world.cut.is_some() || world.press.is_some() {
        return Err("the menu is open while carrying, cutting or pressing at a piece".to_string());
    }
    if world.player.chop.is_some() {
        return Err("the menu is open during a swing".to_string());
    }
    let rows = row_count(world, menu.tab);
    if menu.row > rows.saturating_sub(1) {
        return Err(format!(
            "the menu's row {} is past the {rows} rows of {:?}",
            menu.row, menu.tab
        ));
    }
    Ok(())
}

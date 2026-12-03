//! The townsfolk (D54): five people of the town, Mabel and Otto, who share a
//! home, June, Hank and Rosa, each in a home of their own on the square. Each
//! keeps a day: at home through the night, out by morning to the spots of
//! their day in turn, a bench, the old tree's shade, the well, the notice
//! board, the pond or a shopfront, and home again at dusk, their windows lit
//! while they are in. They walk the town's cells by the shortest way round
//! what is solid, at a stroll, and wait for the logger rather than walk into
//! them; the logger cannot walk through them either.
//!
//! Facing one, a fresh press of `a` talks: a box over the hint bar with their
//! name and a line, a different one each time, which `a` or `b` closes; they
//! stop and face the logger while it is open. The notice board on the square
//! reads the same way, blank for now: the town's asks will go up there.
//!
//! The day's spots are content, here in code; the stroll's speed is
//! `[town] folk_speed`. Nothing of it is saved (D46): a load wakes at home on
//! a morning, when the town is at home too.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::{BODY_H, BODY_W, DOWN_FRAMES, IDLE_FRAMES, SIDE_FRAMES, STEPS_PER_S, UP_FRAMES, WALK_FRAMES};
use crate::{Event, Facing, Store, World, town, trees};

/// The tag of a person's sprite and of their shadow, by their place in
/// `Who::ALL`.
pub const FOLK_TAG: &str = "folk";
pub const FOLK_SHADOW_TAG: &str = "folk_shadow";

/// The frame of a person sitting, facing down, and how far up and right of
/// the seat in front of a bench they are drawn, onto its middle.
pub const SIT_FRAME: u32 = 18;
pub const SIT_UP: f32 = 7.0;
pub const SIT_RIGHT: f32 = 4.0;

/// How far ahead of the logger's feet a person may be to be talked to, and
/// how wide to either side.
const REACH: f32 = 12.0;
const REACH_SIDE: f32 = 5.0;

/// Steps a person waits for the logger in their way before they go round.
pub const WAIT: u32 = 60;

/// Steps a person stands looking one way at a spot before they may glance
/// aside, which they do two spells in five.
const GLANCE: u32 = 150;

/// The board's spawn on the town's map, and the spot before it.
pub const BOARD: &str = "board";
pub const BOARD_FRONT: &str = "board_front";

/// What the board says while nothing is posted.
pub const BOARD_BLANK: &str = "Nothing posted yet. The town's asks will go up here.";

/// A person of the town.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Mabel,
    Otto,
    June,
    Hank,
    Rosa,
}

impl Who {
    pub const ALL: [Who; 5] = [Who::Mabel, Who::Otto, Who::June, Who::Hank, Who::Rosa];

    /// Their name, at the top of the talk box.
    pub fn name(self) -> &'static str {
        match self {
            Who::Mabel => "Mabel",
            Who::Otto => "Otto",
            Who::June => "June",
            Who::Hank => "Hank",
            Who::Rosa => "Rosa",
        }
    }

    /// Their sprite in `folk.sprites`.
    pub fn sprite(self) -> &'static str {
        match self {
            Who::Mabel => "mabel",
            Who::Otto => "otto",
            Who::June => "june",
            Who::Hank => "hank",
            Who::Rosa => "rosa",
        }
    }

    /// Their home, from 0 to 3: the spawn `home_1` to `home_4`. Mabel and Otto
    /// share the first.
    pub fn home(self) -> usize {
        match self {
            Who::Mabel | Who::Otto => 0,
            Who::June => 1,
            Who::Hank => 2,
            Who::Rosa => 3,
        }
    }

    /// Their day: from each time, in seconds from morning, the spot they go
    /// to, until the next. The first is home, at morning; the last home, at
    /// dusk. No two people are bound for one spot at once.
    pub fn day(self) -> &'static [(f32, Spot)] {
        match self {
            Who::Mabel => &[
                (0.0, Spot::Home),
                (30.0, Spot::Board),
                (120.0, Spot::Seat(0)),
                (300.0, Spot::Door(Store::Goods)),
                (420.0, Spot::Shade),
                (590.0, Spot::Home),
            ],
            Who::Otto => &[
                (0.0, Spot::Home),
                (45.0, Spot::Well),
                (200.0, Spot::Door(Store::Hardware)),
                (330.0, Spot::Seat(2)),
                (500.0, Spot::Board),
                (595.0, Spot::Home),
            ],
            Who::June => &[
                (0.0, Spot::Home),
                (20.0, Spot::Shade),
                (150.0, Spot::Door(Store::Farm)),
                (280.0, Spot::Seat(1)),
                (480.0, Spot::Well),
                (600.0, Spot::Home),
            ],
            Who::Hank => &[
                (0.0, Spot::Home),
                (10.0, Spot::Pond),
                (360.0, Spot::Well),
                (480.0, Spot::Door(Store::Garage)),
                (610.0, Spot::Home),
            ],
            Who::Rosa => &[
                (0.0, Spot::Home),
                (60.0, Spot::Seat(1)),
                (260.0, Spot::Shade),
                (420.0, Spot::Door(Store::Goods)),
                (560.0, Spot::Seat(1)),
                (620.0, Spot::Home),
            ],
        }
    }

    /// What they say, a line a time, round and round.
    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Who::Mabel => &[
                "Morning, dear! Otto says you're the one felling pines out east.",
                "My roses want a proper fence. Fence posts, that's what I need.",
                "The general store pays well for a good bench. We do love to sit.",
                "Otto and I have lived on this square forty years. It was busier once.",
            ],
            Who::Otto => &[
                "A train every three minutes, like clockwork. I drove them once.",
                "That bridge south over the river? Two thousand to mend, they say.",
                "Maple grows past the river. Twice the pay of pine, and heavy with it.",
                "Mabel keeps on about a fence. Don't tell her I told you.",
            ],
            Who::June => &[
                "The children counted eleven birds this morning!",
                "A birdhouse by every door. That's my dream for this town.",
                "The hardware store has a bow saw. Twice as quick as an axe.",
                "Do you hear the owl at night, out in your woods?",
            ],
            Who::Hank => &[
                "Fish aren't biting. Never are, but I come every morning.",
                "A cow wades the ford fine. A truck won't, mind.",
                "A chainsaw would make short work of those pines of yours.",
                "This pond's deeper than it looks. Don't ask how I know.",
            ],
            Who::Rosa => &[
                "This square had a market once. Wagons from three valleys.",
                "The town needs timber to grow again. Maybe you're the one.",
                "The notice board's bare. It won't stay that way, I reckon.",
                "Sit a while. The bench is warm in the afternoon.",
            ],
        }
    }
}

/// Where a person spends part of their day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spot {
    /// Their home: in at the door, unseen.
    Home,
    /// On a bench, by its place among the `seat` spawns.
    Seat(u8),
    /// Under the old tree.
    Shade,
    /// By the well.
    Well,
    /// Reading the notice board.
    Board,
    /// On the path into the pond.
    Pond,
    /// Before a shopfront's window, beside its door.
    Door(Store),
}

impl Spot {
    /// The way they face there.
    pub fn facing(self) -> Facing {
        match self {
            Spot::Seat(_) | Spot::Shade | Spot::Pond => Facing::Down,
            Spot::Home | Spot::Well | Spot::Board | Spot::Door(_) => Facing::Up,
        }
    }
}

/// One of the townsfolk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folk {
    pub who: Who,
    /// The point between their feet, in whole pixels, as the logger's.
    pub feet: (i32, i32),
    pub facing: Facing,
    /// At home, unseen.
    pub inside: bool,
    /// The spot they are bound for, or at.
    pub goal: Spot,
    /// The cells still to walk through to it, the next first.
    pub path: Vec<Cell>,
    /// Steps walking, or 0 while standing; steps standing, or 0 while walking.
    pub walk: u32,
    pub idle: u32,
    /// How far toward the next pixel the stroll has gone, in sixtieths, as the
    /// logger's beat.
    pub beat: u32,
    /// Times they have been talked to today, which picks the next line.
    pub heard: u32,
    /// Steps they have waited for the logger in their way, until they go
    /// round.
    pub waited: u32,
}

impl Folk {
    /// The box round their feet, the logger's size.
    pub fn body(&self) -> Rect {
        body_at(self.feet)
    }

    /// Whether they sit, at a seat with nowhere left to walk.
    pub fn sitting(&self) -> bool {
        matches!(self.goal, Spot::Seat(_)) && self.path.is_empty() && !self.inside
    }

    /// The frame of their sprite, as the logger's: the way they face, then
    /// the idle breath or the walk.
    pub fn frame(&self, walk_steps: u32, idle_steps: u32) -> u32 {
        if self.sitting() {
            return SIT_FRAME;
        }
        let first = match self.facing {
            Facing::Down => DOWN_FRAMES,
            Facing::Up => UP_FRAMES,
            Facing::Left | Facing::Right => SIDE_FRAMES,
        };
        if self.walk > 0 {
            first + IDLE_FRAMES + ((self.walk - 1) / walk_steps.max(1)) % WALK_FRAMES
        } else {
            first + (self.idle / idle_steps.max(1)) % IDLE_FRAMES
        }
    }
}

/// The box round feet at `feet`.
fn body_at(feet: (i32, i32)) -> Rect {
    Rect::new(
        (feet.0 - BODY_W / 2) as f32,
        (feet.1 - BODY_H) as f32,
        BODY_W as f32,
        BODY_H as f32,
    )
}

/// What the logger talks to: a person, or the notice board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Listener {
    Folk(Who),
    Board,
}

/// The talk box, while it is open: who, and the line they said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Talk {
    pub to: Listener,
    /// The line, an index into their `lines`; 0 for the board.
    pub line: u32,
}

impl Talk {
    /// The name at the top of the box.
    pub fn title(self) -> &'static str {
        match self.to {
            Listener::Folk(who) => who.name(),
            Listener::Board => "Notice board",
        }
    }

    /// What is said.
    pub fn text(self) -> &'static str {
        match self.to {
            Listener::Folk(who) => {
                let lines = who.lines();
                lines[self.line as usize % lines.len()]
            }
            Listener::Board => BOARD_BLANK,
        }
    }
}

/// The feet of someone standing in `cell`, as `Player::on_cell` puts them.
pub fn feet_in(map: &Map, cell: Cell) -> (i32, i32) {
    let rect = map.cell_rect(cell);
    (rect.center().x as i32, rect.bottom() as i32)
}

/// The cell feet at `feet` stand in.
fn cell_of(map: &Map, feet: (i32, i32)) -> Option<Cell> {
    map.cell_at(vec2(feet.0 as f32, feet.1 as f32 - 1.0))
}

/// The cell before a home's door: its spawn is the bottom-left of its
/// footprint, 5 cells wide, and its door is in the middle of its front.
pub fn home_door(map: &Map, home: usize) -> Cell {
    let spawn = format!("home_{}", home + 1);
    let cell = (map.spawns_of(&spawn).next()).unwrap_or_else(|| panic!("town.map has a `{spawn}`"));
    Cell::new(cell.col + 2, cell.row + 1)
}

/// The cell of a spot on the town's map, for `who`.
pub fn spot_cell(map: &Map, who: Who, spot: Spot) -> Cell {
    let first = |name: &str, nth: usize| {
        (map.spawns_of(name).nth(nth)).unwrap_or_else(|| panic!("town.map has a `{name}` {nth}"))
    };
    match spot {
        Spot::Home => home_door(map, who.home()),
        Spot::Seat(index) => first("seat", index as usize),
        Spot::Shade => first("shade", 0),
        Spot::Well => first("well_side", 0),
        Spot::Board => first(BOARD_FRONT, 0),
        Spot::Pond => first("pond_side", 0),
        Spot::Door(store) => {
            // Before the shopfront's first window, a cell left of its door.
            let cell = first(store.spawn(), 0);
            Cell::new(cell.col + 1, cell.row + 1)
        }
    }
}

/// Where `who` is bound at `tick` of the day.
pub fn goal_at(who: Who, tick: u32) -> Spot {
    let seconds = tick as f32 / STEPS_PER_S as f32;
    let mut goal = Spot::Home;
    for &(from, spot) in who.day() {
        if seconds >= from {
            goal = spot;
        }
    }
    goal
}

/// The shortest way over the cells that are not solid from `from` to `to`,
/// both included, each a neighbor of the last; empty if there is none. The
/// neighbors are tried in one order, so the way is the same every time.
pub fn route(map: &Map, from: Cell, to: Cell) -> Vec<Cell> {
    route_round(map, from, to, None)
}

/// `route`, kept off the cells `avoid` overlaps, such as the logger's.
pub fn route_round(map: &Map, from: Cell, to: Cell, avoid: Option<Rect>) -> Vec<Cell> {
    let (w, h) = (map.width(), map.height());
    let index = |cell: Cell| (cell.row * w + cell.col) as usize;
    let mut came: Vec<Option<Cell>> = vec![None; (w * h) as usize];
    let mut seen = vec![false; (w * h) as usize];
    let mut queue = std::collections::VecDeque::new();
    seen[index(from)] = true;
    queue.push_back(from);
    while let Some(cell) = queue.pop_front() {
        if cell == to {
            let mut way = vec![cell];
            let mut at = cell;
            while let Some(back) = came[index(at)] {
                way.push(back);
                at = back;
            }
            way.reverse();
            return way;
        }
        let (col, row) = (cell.col as i64, cell.row as i64);
        for (dc, dr) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let (c, r) = (col + dc, row + dr);
            if c < 0 || r < 0 || c >= w as i64 || r >= h as i64 {
                continue;
            }
            let next = Cell::new(c as u32, r as u32);
            let kept_off = avoid.is_some_and(|rect| map.cell_rect(next).overlaps(rect));
            if seen[index(next)] || map.is_solid(next) || kept_off {
                continue;
            }
            seen[index(next)] = true;
            came[index(next)] = Some(cell);
            queue.push_back(next);
        }
    }
    Vec::new()
}

/// The town's people as the day has them at `tick`: at home, or already at
/// the spot they are bound for. For a new world, and each morning.
pub fn settle(map: &Map, tick: u32) -> Vec<Folk> {
    (Who::ALL.into_iter())
        .map(|who| {
            let goal = goal_at(who, tick);
            let cell = spot_cell(map, who, goal);
            Folk {
                who,
                feet: feet_in(map, cell),
                facing: goal.facing(),
                inside: goal == Spot::Home,
                goal,
                path: Vec::new(),
                walk: 0,
                idle: 0,
                beat: STEPS_PER_S / 2,
                heard: 0,
                waited: 0,
            }
        })
        .collect()
}

/// The box ahead of the logger's feet that a person must be in to be talked to.
fn reach(world: &World) -> Rect {
    let feet = world.player.feet();
    let (w, h) = (2.0 * REACH_SIDE, REACH);
    match world.player.facing {
        Facing::Up => Rect::new(feet.x - REACH_SIDE, feet.y - BODY_H as f32 - h, w, h),
        Facing::Down => Rect::new(feet.x - REACH_SIDE, feet.y, w, h),
        Facing::Left => Rect::new(feet.x - BODY_W as f32 / 2.0 - h, feet.y - BODY_H as f32 - REACH_SIDE + 2.0, h, w),
        Facing::Right => Rect::new(feet.x + BODY_W as f32 / 2.0, feet.y - BODY_H as f32 - REACH_SIDE + 2.0, h, w),
    }
}

/// The board's front, where the logger reads it facing up: the two cells
/// below it.
pub fn board_front(map: &Map) -> Rect {
    let cell = (map.spawns_of(BOARD).next()).expect("town.map has a board");
    let rect = map.cell_rect(Cell::new(cell.col, cell.row + 1));
    Rect::new(rect.x, rect.y, 2.0 * rect.w, rect.h)
}

/// What a fresh `a` would talk to in town, if anything: the nearest person
/// out of doors ahead of the logger, or the board they face.
pub fn ahead(world: &World) -> Option<Listener> {
    if !town::here(world) || town::traveling(world) {
        return None;
    }
    let zone = reach(world);
    let feet = world.player.feet();
    let near = (world.town.folk.iter())
        .filter(|folk| !folk.inside && folk.body().overlaps(zone))
        .min_by_key(|folk| {
            let d = vec2(folk.feet.0 as f32, folk.feet.1 as f32).distance(feet);
            ((d * 16.0) as u32, folk.who)
        });
    if let Some(folk) = near {
        return Some(Listener::Folk(folk.who));
    }
    let front = board_front(&world.town.map);
    (world.player.facing == Facing::Up && front.contains(world.player.body.rect().center())).then_some(Listener::Board)
}

/// Whether the talk box is open.
pub fn talking(world: &World) -> bool {
    world.town.talk.is_some()
}

/// In town, with no menu open: a fresh `a` or `b` closes the talk box, and a
/// fresh `a` facing someone, or the board, opens it. Returns whether the box
/// is open, which holds the logger still.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let fresh = input.newly_pressed(&world.prev_input);
    if world.town.talk.is_some() {
        if fresh.a || fresh.b {
            world.town.talk = None;
            return false;
        }
        world.player.walk = 0;
        return true;
    }
    if !fresh.a {
        return false;
    }
    let Some(to) = ahead(world) else { return false };
    let line = match to {
        Listener::Folk(who) => {
            let day = world.clock.day;
            let folk = (world.town.folk.iter_mut().find(|folk| folk.who == who)).expect("everyone is in the town");
            let line = (day + folk.heard) % who.lines().len() as u32;
            folk.heard += 1;
            events.push(Event::Talked { who, line });
            line
        }
        Listener::Board => {
            events.push(Event::ReadBoard);
            0
        }
    };
    world.town.talk = Some(Talk { to, line });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// The boxes of the people out of doors, which the logger's walk is gated by.
pub fn fences(world: &World) -> Vec<Rect> {
    (world.town.folk.iter()).filter(|folk| !folk.inside).map(Folk::body).collect()
}

/// The way from `from` to `to`, a neighbor away.
fn toward(from: (i32, i32), to: (i32, i32)) -> Facing {
    if to.0 > from.0 {
        Facing::Right
    } else if to.0 < from.0 {
        Facing::Left
    } else if to.1 < from.1 {
        Facing::Up
    } else {
        Facing::Down
    }
}

/// The town's part of a step: each morning everyone is at home again; then
/// each person, unless being talked to, sets off when their day moves them on,
/// walks a pixel at a time at the stroll's beat along their way, waiting
/// where a step would walk into the logger, and at the end of it goes in or
/// stands at their spot, glancing aside now and then.
pub fn step(world: &mut World) {
    if world.town.day != world.clock.day {
        world.town.day = world.clock.day;
        world.town.folk = settle(&world.town.map, 0);
    }
    let tick = world.clock.tick;
    let speed = world.tuning.town.folk_speed.round().max(0.0) as u32;
    let logger = (town::here(world) && !town::traveling(world)).then(|| world.player.body.rect());
    let listening = match world.town.talk {
        Some(Talk { to: Listener::Folk(who), .. }) => Some(who),
        _ => None,
    };
    let me = world.player.feet();
    let map = &world.town.map;
    for folk in &mut world.town.folk {
        if listening == Some(folk.who) {
            folk.facing = toward(folk.feet, (me.x as i32, me.y as i32));
            folk.walk = 0;
            folk.idle += 1;
            continue;
        }
        let goal = goal_at(folk.who, tick);
        if goal != folk.goal {
            folk.goal = goal;
            let at = if folk.inside {
                folk.inside = false;
                folk.facing = Facing::Down;
                spot_cell(map, folk.who, Spot::Home)
            } else {
                cell_of(map, folk.feet).unwrap_or_else(|| spot_cell(map, folk.who, Spot::Home))
            };
            folk.path = route(map, at, spot_cell(map, folk.who, goal));
        }
        if folk.inside {
            continue;
        }
        let Some(&next) = folk.path.first() else {
            if folk.goal == Spot::Home {
                folk.inside = true;
                folk.walk = 0;
                folk.idle = 0;
                continue;
            }
            folk.walk = 0;
            folk.idle += 1;
            let glance = trees::hash(folk.who as u32 + 1, folk.idle / GLANCE);
            folk.facing = match (folk.sitting(), glance % 5) {
                (false, 0) => Facing::Left,
                (false, 1) => Facing::Right,
                _ => folk.goal.facing(),
            };
            continue;
        };
        let target = feet_in(map, next);
        if folk.feet == target {
            folk.path.remove(0);
            continue;
        }
        folk.facing = toward(folk.feet, target);
        folk.beat += speed;
        let whole = folk.beat / STEPS_PER_S;
        folk.beat %= STEPS_PER_S;
        if whole == 0 {
            folk.walk += 1;
            folk.idle = 0;
            continue;
        }
        let way = match folk.facing {
            Facing::Right => (1, 0),
            Facing::Left => (-1, 0),
            Facing::Up => (0, -1),
            Facing::Down => (0, 1),
        };
        let moved = (folk.feet.0 + way.0, folk.feet.1 + way.1);
        let blocked = logger.is_some_and(|me| body_at(moved).overlaps(me) && !folk.body().overlaps(me));
        if blocked {
            folk.walk = 0;
            folk.idle += 1;
            folk.waited += 1;
            // Waited long enough, they go round the logger if there is a way
            // that does not pass their cells, from the cell they are in.
            if folk.waited >= WAIT
                && let (Some(me), Some(at)) = (logger, cell_of(map, folk.feet))
            {
                folk.waited = 0;
                let round = route_round(map, at, spot_cell(map, folk.who, folk.goal), Some(me));
                if !round.is_empty() {
                    folk.path = round;
                }
            }
        } else {
            folk.feet = moved;
            folk.walk += 1;
            folk.idle = 0;
            folk.waited = 0;
        }
    }
}

/// Each person out of doors, with the y of their feet, for the town's sort.
pub fn standing(world: &World) -> Vec<(i32, usize)> {
    (world.town.folk.iter().enumerate())
        .filter(|(_, folk)| !folk.inside)
        .map(|(index, folk)| (folk.feet.1, index))
        .collect()
}

/// The shadows of the people out of doors, the logger's shadow under each.
pub fn draw_shadows(world: &World, d: &mut DrawList) {
    for (index, folk) in world.town.folk.iter().enumerate() {
        if folk.inside {
            continue;
        }
        d.sprite("logger_shadow", vec2(folk.feet.0 as f32, folk.feet.1 as f32))
            .blend(Blend::Darker)
            .tag(FOLK_SHADOW_TAG, index as u32);
    }
}

/// A person, by their place in the list.
pub fn draw(world: &World, index: usize, d: &mut DrawList) {
    let folk = &world.town.folk[index];
    let tuning = &world.tuning.player;
    let mut at = vec2(folk.feet.0 as f32, folk.feet.1 as f32);
    if folk.sitting() {
        at += vec2(SIT_RIGHT, -SIT_UP);
    }
    d.sprite(folk.who.sprite(), at)
        .frame(folk.frame(2 * tuning.walk_frame_steps, tuning.idle_frame_steps))
        .flip_x(folk.facing == Facing::Left)
        .tag(FOLK_TAG, index as u32);
}

/// The talk box's place on the screen: over the hint bar, the width of it.
pub const BOX: Rect = Rect::new(4.0, 124.0, 312.0, 42.0);
/// The columns of a line of the box's text.
pub const BOX_COLUMNS: usize = 37;
/// The tag of the talk box, under the HUD's tag.
pub const TALK_ID: u32 = 3;

/// `text` cut at spaces into lines of at most `columns`.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > columns {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// The talk box, in screen space, over the menu and under the hint bar.
pub fn draw_talk(world: &World, d: &mut DrawList) {
    use crate::hud::{BAND_COLOR, HUD_TAG, KEY_COLOR, TEXT_COLOR};
    let Some(talk) = world.town.talk else { return };
    d.rect(BOX, BAND_COLOR).tag(HUD_TAG, TALK_ID);
    d.rect_outline(BOX, TEXT_COLOR).tag(HUD_TAG, TALK_ID);
    let left = BOX.x + 6.0;
    d.text(vec2(left, BOX.y + 4.0), talk.title(), KEY_COLOR).tag(HUD_TAG, TALK_ID);
    for (index, line) in wrap(talk.text(), BOX_COLUMNS).iter().enumerate() {
        d.text(vec2(left, BOX.y + 16.0 + 10.0 * index as f32), line, TEXT_COLOR).tag(HUD_TAG, TALK_ID);
    }
}

/// Everyone in the town once, at home or out on a cell that is not solid,
/// walking only to a neighbor of the cell they are in; the talk box open only
/// in town, and to someone out of doors.
pub fn check(world: &World) -> Result<(), String> {
    let map = &world.town.map;
    if world.town.folk.len() != Who::ALL.len() {
        return Err(format!("{} townsfolk, not {}", world.town.folk.len(), Who::ALL.len()));
    }
    for (folk, who) in world.town.folk.iter().zip(Who::ALL) {
        if folk.who != who {
            return Err(format!("{:?} is where {who:?} should be", folk.who));
        }
        if folk.inside {
            continue;
        }
        let Some(cell) = cell_of(map, folk.feet) else {
            return Err(format!("{who:?} at {:?} is off the town's map", folk.feet));
        };
        if map.blocks(folk.body()) {
            return Err(format!("{who:?} at {:?} stands in something solid", folk.feet));
        }
        if let Some(next) = folk.path.first() {
            let (dc, dr) = (next.col.abs_diff(cell.col), next.row.abs_diff(cell.row));
            if dc + dr > 1 {
                return Err(format!("{who:?} in {cell:?} walks to {next:?}, not a neighbor"));
            }
        }
    }
    if let Some(talk) = world.town.talk {
        if !town::here(world) {
            return Err("the talk box is open with the logger at home".to_string());
        }
        if let Listener::Folk(who) = talk.to
            && (world.town.folk.iter()).any(|folk| folk.who == who && folk.inside)
        {
            return Err(format!("talking to {who:?}, who is at home"));
        }
    }
    Ok(())
}

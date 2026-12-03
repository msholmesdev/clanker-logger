//! The tractor (D3, D56), heavy equipment kept at the barn. The garage sells it
//! once the barn stands; bought, it waits at the west road's end past the
//! truck's spot, and a load stands it on the barn's apron. It is driven as the
//! truck is (D41): with empty hands, `a` at it gets in and `b` gets out; its
//! box is long the way it faces and turns only where it fits, so it never gets
//! stuck; it is held off the closed track and out of the ford, and the train
//! waits for it. It goes at the walk's pace.
//!
//! It carries one `Attachment` at a time (D56, D60). On the barn's apron a
//! fresh `a` puts on the next one owned, in the order of `Attachment::ALL`,
//! refused while the trailer is loaded or the grapple holds a log. The
//! felling head: facing a standing tree from the seat, the ghost shows where
//! it will fall, the way the tractor faces; holding `a` grips it and fells it
//! in `grip_steps`, the tree shaking all the while, and letting go lets go. A
//! blocked fall is refused as on foot. The trailer (D58, `trailer`), with its
//! own winch; the grapple (`grapple`), which carries a log in its jaws; and
//! the processor (`processor`), which cuts at the mark in `saw_steps`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::BEAT_START;
use crate::trees::TRUNK_KIND;
use crate::truck::{self, Size};
use crate::wood::Piece;
use crate::{Event, Facing, Item, World, barn, felling, shop, town};

/// The tags of the tractor and its shadow.
pub const TRACTOR_TAG: &str = "tractor";
pub const TRACTOR_SHADOW_TAG: &str = "tractor_shadow";

/// The footprint, in whole pixels, facing along x and along y: shorter than
/// the truck's and broader, for its wheels.
pub const ACROSS: (i32, i32) = (20, 10);
pub const ALONG: (i32, i32) = (12, 16);
pub const SIZE: Size = Size { across: ACROSS, along: ALONG };

/// How far down and right its shadow, its own sprite drawn darker, falls.
pub const SHADOW: Vec2 = vec2(3.0, 2.0);

/// How far in front of the footprint a trunk is in the head's reach, in pixels.
pub const REACH: i32 = 3;

/// How many cells east of the truck's spot at the west road's end it waits,
/// bought in town.
pub const ROAD_EAST: u32 = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TractorTuning {
    /// Pixels a second along x or y, and along each on a diagonal: 60 is 1 a
    /// step, the walk's pace and the even beat (D21).
    pub speed: f32,
    /// Steps `a` is held at a tree for the felling head to fell it.
    pub grip_steps: u32,
    /// Steps `a` is held at the mark for the processor to cut there (D60).
    pub saw_steps: u32,
}

/// What the tractor carries, one at a time, swapped on the barn's apron
/// (D56, D60).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Attachment {
    /// The felling head (M13a), which comes with the tractor.
    #[default]
    Head,
    /// The log trailer, with its winch (D58).
    Trailer,
    /// The grapple, which carries a log in its jaws (D60).
    Grapple,
    /// The processor, which cuts to length at the mark (D60).
    Processor,
}

impl Attachment {
    /// Every attachment, in the order the apron swaps them.
    pub const ALL: [Attachment; 4] = [Attachment::Head, Attachment::Trailer, Attachment::Grapple, Attachment::Processor];

    /// Its name in the hint bar.
    pub fn name(self) -> &'static str {
        match self {
            Attachment::Head => "head",
            Attachment::Trailer => "trailer",
            Attachment::Grapple => "grapple",
            Attachment::Processor => "processor",
        }
    }

    /// What buys it: none for the head, which comes with the tractor.
    pub fn item(self) -> Option<Item> {
        match self {
            Attachment::Head => None,
            Attachment::Trailer => Some(Item::Trailer),
            Attachment::Grapple => Some(Item::Grapple),
            Attachment::Processor => Some(Item::Processor),
        }
    }
}

/// The felling head's grip on a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grip {
    /// The tree gripped.
    pub tree: u32,
    /// Steps held so far.
    pub step: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tractor {
    /// The middle of its footprint, which it turns on, in whole pixels.
    pub at: (i32, i32),
    /// The way it faces, and so drives and fells.
    pub facing: Facing,
    /// Whether the logger is in it, driving.
    pub driven: bool,
    /// How far toward the next pixel it has gone, in sixtieths of a pixel.
    pub beat: u32,
    /// The head's grip on a tree, while `a` is held at one.
    pub grip: Option<Grip>,
    /// What it carries (D60).
    #[serde(default)]
    pub attachment: Attachment,
    /// The log in the grapple's jaws.
    #[serde(default)]
    pub jaws: Option<Piece>,
    /// Steps `a` has been held at the mark, the processor cutting.
    #[serde(default)]
    pub saw: u32,
}

impl Tractor {
    /// The tractor standing with its middle at `at`, facing right.
    pub fn standing_at(at: (i32, i32)) -> Tractor {
        Tractor {
            at,
            facing: Facing::Right,
            driven: false,
            beat: BEAT_START,
            grip: None,
            attachment: Attachment::Head,
            jaws: None,
            saw: 0,
        }
    }

    /// Its footprint on the ground.
    pub fn rect(&self) -> Rect {
        truck::footprint_of(SIZE, self.at, self.facing)
    }

    /// The middle of its footprint.
    pub fn middle(&self) -> Vec2 {
        vec2(self.at.0 as f32, self.at.1 as f32)
    }
}

/// The tractor, if the logger is driving it.
pub fn driven(world: &World) -> Option<&Tractor> {
    world.tractor.as_ref().filter(|tractor| tractor.driven)
}

/// Whether the logger is in the tractor.
pub fn driving(world: &World) -> bool {
    driven(world).is_some()
}

/// What the tractor carries, if there is one.
pub fn attachment(world: &World) -> Option<Attachment> {
    world.tractor.as_ref().map(|tractor| tractor.attachment)
}

/// Whether the tractor is driven with `attachment` on.
pub fn working(world: &World, attachment: Attachment) -> bool {
    driven(world).is_some_and(|tractor| tractor.attachment == attachment)
}

/// Whether `attachment` is owned: the head with the tractor, the rest once
/// bought.
pub fn owned(world: &World, attachment: Attachment) -> bool {
    attachment.item().is_none_or(|item| shop::owned(world, item))
}

/// The attachment a swap would put on: the next owned after the one on, in
/// the order of `Attachment::ALL`.
pub fn next(world: &World) -> Option<Attachment> {
    let on = attachment(world)?;
    let at = Attachment::ALL.iter().position(|&one| one == on)?;
    (1..Attachment::ALL.len())
        .map(|k| Attachment::ALL[(at + k) % Attachment::ALL.len()])
        .find(|&one| owned(world, one))
}

/// Whether the tractor, driven, stands with the barn's apron under its
/// footprint, the barn built and an attachment besides the head owned: where
/// a fresh `a` swaps.
pub fn at_barn(world: &World) -> bool {
    let Some(tractor) = driven(world) else { return false };
    let (x, y) = barn::apron(world);
    barn::built(world) && next(world).is_some() && tractor.rect().contains(vec2(x as f32, y as f32))
}

/// What keeps the attachment on from coming off, as the logs it holds: the
/// trailer's load, or the log in the grapple's jaws.
pub fn holding(world: &World) -> u32 {
    let trailer = world.trailer.as_ref().map_or(0, |trailer| trailer.load.len() as u32);
    let jaws = world.tractor.as_ref().map_or(0, |tractor| u32::from(tractor.jaws.is_some()));
    trailer + jaws
}

/// Swaps what the tractor carries for the next one owned: the trailer
/// hitched behind it or left in the barn as it comes or goes. Refused while
/// the trailer is loaded or the grapple holds a log.
pub fn swap(world: &mut World, events: &mut Vec<Event>) {
    let logs = holding(world);
    if logs > 0 {
        events.push(Event::SwapRefused { logs });
        return;
    }
    let Some(next) = next(world) else { return };
    put_on(world, next);
    events.push(Event::Attached { attachment: next });
}

/// Puts `attachment` on the tractor, hitching the trailer behind it or
/// leaving it in the barn: a swap's, a load's and a start's.
pub fn put_on(world: &mut World, attachment: Attachment) {
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.attachment = attachment;
    tractor.grip = None;
    tractor.saw = 0;
    world.trailer = None;
    if attachment == Attachment::Trailer {
        crate::trailer::hitch(world, Vec::new());
    }
}

/// Whether the tractor stands within the logger's reach: its footprint under
/// their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    let Some(tractor) = &world.tractor else { return false };
    let rect = tractor.rect();
    !tractor.driven && (rect.overlaps(world.player.body.rect()) || rect.overlaps(felling::reach(&world.player)))
}

/// Whether a fresh `a` would get into the tractor: at it, idle, the cow not
/// led, and the truck not at hand first.
pub fn can_board(world: &World) -> bool {
    at_hand(world) && truck::idle(world) && !truck::leading(world) && !truck::can_board(world)
}

/// Whether the tractor is at hand but the cow's lead keeps the logger out.
pub fn held_by_lead(world: &World) -> bool {
    at_hand(world) && truck::idle(world) && truck::leading(world)
}

/// Stands the tractor on the barn's apron, once it is owned and not standing
/// already: where a load and a new game find it.
pub fn arrive(world: &mut World) {
    if world.tractor.is_some() || !shop::owned(world, Item::Tractor) {
        return;
    }
    world.tractor = Some(Tractor::standing_at(barn::apron(world)));
}

/// Stands the tractor at the west road's end, `ROAD_EAST` cells past the
/// truck's spot, facing east: bought in town (D46).
pub fn arrive_at_road(world: &mut World) {
    if world.tractor.is_some() || !shop::owned(world, Item::Tractor) {
        return;
    }
    let cell = (world.map.spawns_of(town::TRUCK_ROAD).next()).expect("homestead.map has a `truck_road`");
    let center = world.map.cell_rect(Cell::new(cell.col + ROAD_EAST, cell.row)).center();
    world.tractor = Some(Tractor::standing_at((center.x as i32, center.y as i32)));
}

/// The tractor's part of a step with empty hands: a fresh `a` at it gets in.
/// Returns whether it used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !can_board(world) {
        return false;
    }
    board(world, events);
    true
}

/// Gets the logger into the tractor, and its engine starts.
pub fn board(world: &mut World, events: &mut Vec<Event>) {
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.driven = true;
    tractor.beat = BEAT_START;
    tractor.grip = None;
    tractor.saw = 0;
    if let Some(trailer) = world.trailer.as_mut() {
        trailer.winch = None;
    }
    let (at, facing) = (tractor.at, tractor.facing);
    truck::seat_at(&mut world.player, at, facing);
    events.push(Event::TractorStarted);
}

/// Where the logger would stand, got out: as the truck's `exit_spot`.
pub fn exit_spot(world: &World) -> Option<((i32, i32), Facing)> {
    let tractor = world.tractor.as_ref()?;
    truck::exit_from(world, tractor.rect(), tractor.at)
}

/// Gets the logger out at `exit_spot`, or refuses where there is no room.
pub fn get_out(world: &mut World, events: &mut Vec<Event>) {
    let Some((feet, facing)) = exit_spot(world) else {
        events.push(Event::GetOutRefused);
        return;
    };
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.driven = false;
    tractor.beat = BEAT_START;
    tractor.grip = None;
    tractor.saw = 0;
    if let Some(trailer) = world.trailer.as_mut() {
        trailer.winch = None;
    }
    world.player = crate::Player::standing_at(feet);
    world.player.facing = facing;
    events.push(Event::GotOut);
}

/// The box in front of the tractor's footprint the way it faces, `REACH` deep.
pub fn reach(tractor: &Tractor) -> Rect {
    front(tractor, REACH)
}

/// The middle of the tractor's front edge, a pixel inside its footprint:
/// where the grapple holds a log and the processor's mark starts.
pub fn nose(tractor: &Tractor) -> Vec2 {
    let (rect, middle) = (tractor.rect(), tractor.middle());
    match tractor.facing {
        Facing::Right => vec2(rect.right() - 1.0, middle.y),
        Facing::Left => vec2(rect.x, middle.y),
        Facing::Down => vec2(middle.x, rect.bottom() - 1.0),
        Facing::Up => vec2(middle.x, rect.y),
    }
}

/// The box in front of the tractor's footprint the way it faces, `depth`
/// deep.
pub fn front(tractor: &Tractor, depth: i32) -> Rect {
    let rect = tractor.rect();
    let r = depth as f32;
    match tractor.facing {
        Facing::Up => Rect::new(rect.x, rect.y - r, rect.w, r),
        Facing::Down => Rect::new(rect.x, rect.bottom(), rect.w, r),
        Facing::Left => Rect::new(rect.x - r, rect.y, r, rect.h),
        Facing::Right => Rect::new(rect.right(), rect.y, r, rect.h),
    }
}

/// The index of the standing tree in the head's reach, if any: of the trunk
/// cells in front of the tractor, the one nearest its middle across the way it
/// faces. None while another attachment is on in the head's place.
pub fn target(world: &World) -> Option<usize> {
    let tractor = world.tractor.as_ref()?;
    if tractor.attachment != Attachment::Head {
        return None;
    }
    let cell = felling::nearest_in(&world.map, reach(tractor), tractor.middle(), tractor.facing, |kind| {
        kind == TRUNK_KIND
    })?;
    world.trees.iter().position(|tree| tree.trunk == cell)
}

/// The preview of the tree in the head's reach, the way the tractor faces.
pub fn ghost(world: &World) -> Option<felling::Preview> {
    let tractor = driven(world)?;
    let index = target(world)?;
    Some(felling::fall(world, &world.trees[index], tractor.facing))
}

/// One step in the tractor: a fresh `b` gets out; on the barn's apron a
/// fresh `a` swaps; the attachment on has `a` (the trailer's winch, the
/// grapple's jaws, the processor opening on a log); with the head, `a` held
/// at a tree in reach grips it, and on the last step of the grip fells it,
/// unless its fall is blocked, which a fresh press hears refused; and
/// otherwise the arrows drive it as the truck is driven, at the tractor's
/// speed.
pub fn drive(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.b {
        get_out(world, events);
        return;
    }
    world.player.idle = world.player.idle.saturating_add(1);
    let still = if pressed.a && at_barn(world) {
        swap(world, events);
        true
    } else {
        match attachment(world) {
            Some(Attachment::Trailer) => crate::trailer::drive(world, input, events),
            Some(Attachment::Grapple) => crate::grapple::drive(world, input, events),
            Some(Attachment::Processor) => crate::processor::press(world, input),
            _ => false,
        }
    };
    if still {
        world.rail.held_back = false;
        return;
    }
    if input.a
        && let Some(index) = target(world)
    {
        grip(world, index, pressed.a, events);
        world.rail.held_back = false;
        return;
    }
    let Some(tractor) = world.tractor.clone() else { return };
    let mut others: Vec<Rect> = world.ford.into_iter().collect();
    others.extend(world.truck.as_ref().map(|truck| truck.rect()));
    let (at, facing, beat, held_back) = truck::travel(
        world,
        SIZE,
        &others,
        (tractor.at, tractor.facing, tractor.beat),
        world.tuning.tractor.speed,
        input,
    );
    world.rail.held_back = held_back;
    world.tractor = Some(Tractor {
        at,
        facing,
        beat,
        grip: None,
        ..tractor
    });
    truck::seat_at(&mut world.player, at, facing);
}

/// A step of the head's grip on the tree at `index`: started on the first step
/// `a` is held at it, kept while it is held, and on the last step the tree
/// falls the way the tractor faces. A blocked fall lets go, and a fresh press
/// at it is refused out loud.
fn grip(world: &mut World, index: usize, fresh: bool, events: &mut Vec<Event>) {
    let Some(tractor) = world.tractor.as_ref() else { return };
    let (toward, held) = (tractor.facing, tractor.grip);
    let tree = &world.trees[index];
    let id = tree.id;
    if felling::fall(world, tree, toward).blocked.is_some() {
        if fresh {
            events.push(Event::FellRefused { tree: id, toward });
        }
        if let Some(tractor) = world.tractor.as_mut() {
            tractor.grip = None;
        }
        return;
    }
    let step = match held {
        Some(grip) if grip.tree == id => grip.step + 1,
        _ => {
            events.push(Event::Gripped { tree: id });
            1
        }
    };
    world.trees[index].shake = world.tuning.felling.shake_steps;
    let done = step >= world.tuning.tractor.grip_steps;
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.grip = (!done).then_some(Grip { tree: id, step });
    }
    if done {
        felling::fell(world, index, toward, events);
    }
}

/// The first of `cells` the tractor stands on: no tree falls and no piece is
/// put down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let rect = world.tractor.as_ref()?.rect();
    (cells.iter().copied()).find(|&cell| world.map.cell_rect(cell).overlaps(rect))
}

/// Whether `cell` is under the tractor or next to its footprint: no sapling
/// goes there, so it always has room to leave the way it came.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    let Some(tractor) = &world.tractor else { return false };
    let (w, h) = world.map.cell_size();
    let rect = tractor.rect();
    let round = Rect::new(rect.x - w as f32, rect.y - h as f32, rect.w + 2.0 * w as f32, rect.h + 2.0 * h as f32);
    world.map.cell_rect(cell).overlaps(round)
}

/// The sprite the tractor shows facing `facing`: from the side, flipped to
/// face left, from the front, or from behind; with its felling head, bare
/// with the trailer on in its place (D58), or with the grapple or the
/// processor out front (D60).
pub fn sprite(facing: Facing, attachment: Attachment) -> &'static str {
    let views = match attachment {
        Attachment::Head => ["tractor_side", "tractor_front", "tractor_back"],
        Attachment::Trailer => ["tractor_side_bare", "tractor_front_bare", "tractor_back_bare"],
        Attachment::Grapple => ["tractor_side_grapple", "tractor_front_grapple", "tractor_back_grapple"],
        Attachment::Processor => ["tractor_side_processor", "tractor_front_processor", "tractor_back_processor"],
    };
    match facing {
        Facing::Left | Facing::Right => views[0],
        Facing::Down => views[1],
        Facing::Up => views[2],
    }
}

/// The y of the tractor's foot, for the world's sort.
pub fn foot(tractor: &Tractor) -> i32 {
    tractor.rect().bottom() as i32
}

/// The tractor's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(tractor) = &world.tractor else { return };
    d.sprite(sprite(tractor.facing, tractor.attachment), tractor.middle() + SHADOW)
        .flip_x(tractor.facing == Facing::Left)
        .blend(Blend::Darker)
        .tag(TRACTOR_SHADOW_TAG, 0);
}

/// The tractor among the figures, shaking a pixel while its head grips or
/// its processor cuts, and the log in the grapple's jaws over it.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(tractor) = &world.tractor else { return };
    let working = tractor.grip.map(|grip| grip.step).or((tractor.saw > 0).then_some(tractor.saw));
    let shake = match working {
        Some(step) if step % 4 < 2 => vec2(0.0, -1.0),
        _ => Vec2::ZERO,
    };
    d.sprite(sprite(tractor.facing, tractor.attachment), tractor.middle() + shake)
        .flip_x(tractor.facing == Facing::Left)
        .tag(TRACTOR_TAG, 0);
    crate::grapple::draw_held(tractor, d);
}

/// The footprint and the head's reach, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(tractor) = &world.tractor else { return };
    d.debug().rect_outline(tractor.rect(), Color::CYAN);
    d.debug().rect_outline(reach(tractor), Color::YELLOW);
}

/// A tractor there is has been bought, with the barn; its footprint fits; it
/// grips only while driven, a standing tree, short of its last step; and
/// driving, the logger sits at its middle with nothing else under way.
pub fn check(world: &World) -> Result<(), String> {
    let Some(tractor) = &world.tractor else { return Ok(()) };
    if !shop::owned(world, Item::Tractor) || !barn::owned(world) {
        return Err("a tractor that was never bought, or with no barn".to_string());
    }
    if !truck::fits(&world.map, tractor.rect()) {
        return Err(format!(
            "the tractor at {:?} facing {:?} is off the map or on a solid cell",
            tractor.at, tractor.facing
        ));
    }
    if !owned(world, tractor.attachment) {
        return Err(format!("the {} on, never bought", tractor.attachment.name()));
    }
    if (tractor.attachment == Attachment::Trailer) != world.trailer.is_some() {
        return Err(format!("the {} on, and the trailer hitched {}", tractor.attachment.name(), world.trailer.is_some()));
    }
    if tractor.jaws.is_some() && tractor.attachment != Attachment::Grapple {
        return Err(format!("a log in the grapple's jaws with the {} on", tractor.attachment.name()));
    }
    if tractor.grip.is_some() && tractor.attachment != Attachment::Head {
        return Err(format!("the head grips with the {} on", tractor.attachment.name()));
    }
    let cutting = tractor.driven && world.cut.is_some();
    if cutting && tractor.attachment != Attachment::Processor {
        return Err(format!("cut mode open in the tractor with the {} on", tractor.attachment.name()));
    }
    if tractor.saw > 0 && (!cutting || tractor.saw >= world.tuning.tractor.saw_steps) {
        return Err(format!("the processor saws {} steps, in cut mode {cutting}", tractor.saw));
    }
    if let Some(grip) = tractor.grip {
        if !tractor.driven || grip.step >= world.tuning.tractor.grip_steps {
            return Err(format!("the head grips {grip:?}, driven {}", tractor.driven));
        }
        if !world.trees.iter().any(|tree| tree.id == grip.tree) {
            return Err(format!("the head grips tree {}, which is not standing", grip.tree));
        }
    }
    if tractor.driven {
        if truck::driving(world) {
            return Err("driving the tractor and the truck at once".to_string());
        }
        let seat = world.player.body.rect().center();
        if seat != tractor.middle() {
            return Err(format!("driving with the logger at {seat:?}, not the tractor's middle {:?}", tractor.middle()));
        }
        if world.carry.is_some() || world.menu.is_some() || world.player.chop.is_some() {
            return Err("driving while carrying, in the menu or swinging".to_string());
        }
    }
    Ok(())
}

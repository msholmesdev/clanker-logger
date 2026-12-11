//! Bucking (D16, D22): cutting a trunk lying down into pieces. Standing on or
//! facing a trunk, with no tree in reach, a tap of `a` opens cut mode when it is
//! let go (a hold lifts the piece: `haul`), and the logger stands
//! still. A mark lies across the trunk at the half meter nearest them; the arrows
//! along the trunk slide it a half meter a press, repeating when held, over the
//! cuts already made to the next place a cut may go. `a` swings the axe at the
//! mark, or saws with the best saw owned (D34), held it keeps on, and the
//! tuning's `bites` cut the piece in two.
//! Moving the mark starts the count again. `b` leaves.
//!
//! The mode is on a trunk's line, the pieces of one tree lying end to end, so
//! one mode cuts a trunk at 3, 6 and 9 m. A piece is never cut shorter than a half meter, and
//! the crown's tip never shorter than `CROWN_MIN`. After a cut the mark rests on
//! it, red, and `a` does nothing until it moves. Yellow ticks show where a cut
//! would make a piece an order on the board asks for.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::felling::{self, BLOCKED_COLOR, CLEAR_COLOR};
use crate::player::{Aim, Chop};
use crate::tools::{self, Job, Tool};
use crate::wood::{self, Line, THICK, Trunk};
use crate::{Event, Facing, Species, World};

/// The tag of the mark, its ticks and its lengths, with the id of the tree whose
/// line it is on.
pub const CUT_TAG: &str = "cut";

/// The tag of the ticks where a cut would make a piece an order asks for, with
/// that length in half meters, and their color, the keys' yellow.
pub const ORDER_TICK_TAG: &str = "cut_order";
pub const ORDER_COLOR: Color = Color::hex(0xe8b83f);

/// The shortest the piece with the crown's tip is cut, in half meters: 2 m, the
/// length of the tip's sprite.
pub const CROWN_MIN: u32 = 4;

/// The ground behind the lengths shown, so they read over grass and bark alike.
pub const INK: Color = Color::hex(0x1a1c2c);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuckingTuning {
    /// Bites at the mark that cut a trunk in two. Each is one stroke of the
    /// tool, timed by `ToolsTuning`.
    pub bites: u32,
    /// Steps an arrow is held before the mark slides on by itself.
    pub slide_delay: u32,
    /// Steps between slides once it does.
    pub slide_repeat: u32,
}

/// Cut mode, open on one line of pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    /// The line whose pieces the mark is on.
    pub line: Line,
    /// Where the mark is, in half meters from the base's edge along the line.
    pub mark: u32,
    /// Bites of the axe at the mark so far.
    pub bites: u32,
    /// The way along the line the arrows pressed on the last step: -1, 0 or 1.
    pub way: i32,
    /// Steps that way has been held.
    pub held: u32,
}

/// The indices in `trunks` of the pieces of `line`, in order along it from its
/// base.
pub fn line(trunks: &[Trunk], line: Line) -> Vec<usize> {
    let mut pieces: Vec<usize> = (0..trunks.len()).filter(|&i| trunks[i].line() == line).collect();
    pieces.sort_by_key(|&i| trunks[i].offset);
    pieces
}

/// The first and last mark, in half meters along the line, at which `trunk`
/// may be cut, if any: inside it, and with the crown's tip at least
/// `CROWN_MIN` long. None for a giant's log, which only the saw shed cuts
/// (D87).
pub fn cuttable(trunk: &Trunk) -> Option<(u32, u32)> {
    if wood::too_big(trunk) {
        return None;
    }
    let last = if trunk.crown {
        trunk.end().checked_sub(CROWN_MIN)?
    } else {
        trunk.end() - 1
    };
    let first = trunk.offset + 1;
    (first <= last).then_some((first, last))
}

/// The index of the piece of `line` that a cut at `mark` would split.
pub fn piece_at(trunks: &[Trunk], line: Line, mark: u32) -> Option<usize> {
    (0..trunks.len()).find(|&i| {
        trunks[i].line() == line
            && cuttable(&trunks[i]).is_some_and(|(first, last)| (first..=last).contains(&mark))
    })
}

/// The cuts or ends of `line` nearest `mark` before and after it, in half meters
/// along the line.
pub fn bounds(trunks: &[Trunk], line: Line, mark: u32) -> Option<(u32, u32)> {
    let mut before: Option<u32> = None;
    let mut after: Option<u32> = None;
    for trunk in trunks.iter().filter(|trunk| trunk.line() == line) {
        for edge in [trunk.offset, trunk.end()] {
            if edge < mark {
                before = Some(before.map_or(edge, |b| b.max(edge)));
            }
            if edge > mark {
                after = Some(after.map_or(edge, |a| a.min(edge)));
            }
        }
    }
    Some((before?, after?))
}

/// The half meter along `trunk`'s line nearest `at`, measured from the stump's
/// edge; 0 for a point behind it.
pub fn nearest_mark(map: &Map, trunk: &Trunk, at: Vec2) -> u32 {
    let start = trunk.point(map, 0);
    let along = match trunk.toward {
        Facing::Right => at.x - start.x,
        Facing::Left => start.x - at.x,
        Facing::Down => at.y - start.y,
        Facing::Up => start.y - at.y,
    };
    let px = wood::PX_PER_M as f32 / 2.0;
    (along / px).round().max(0.0) as u32
}

/// The trunk at hand, under the logger's feet or in reach in front of them, that
/// can be cut, and the mark cut mode would open at on it: the place a cut may
/// go nearest the middle of their feet. Of two, the one whose mark is nearer,
/// ties to the first. None while they face a cow they could lead (`cow::faced`).
pub fn at_hand(world: &World) -> Option<(usize, u32)> {
    if crate::cow::faced(world) {
        return None;
    }
    let body = world.player.body.rect();
    let near = felling::reach(&world.player);
    let feet = body.center();
    let mut best: Option<(f32, usize, u32)> = None;
    for (index, trunk) in world.trunks.iter().enumerate() {
        let rect = trunk.rect(&world.map);
        if !rect.overlaps(body) && !rect.overlaps(near) {
            continue;
        }
        let Some((first, last)) = cuttable(trunk) else { continue };
        let mark = nearest_mark(&world.map, trunk, feet).clamp(first, last);
        let off = (trunk.point(&world.map, mark) - feet).length();
        if best.is_none_or(|(least, _, _)| off < least) {
            best = Some((off, index, mark));
        }
    }
    best.map(|(_, index, mark)| (index, mark))
}

/// Opens cut mode on the trunk at hand, if one can be cut: `haul` calls it when
/// a tap of `a` at a piece is let go. Returns whether it opened.
pub fn open(world: &mut World) -> bool {
    let Some((index, mark)) = at_hand(world) else {
        return false;
    };
    world.cut = Some(Cut {
        line: world.trunks[index].line(),
        mark,
        bites: 0,
        way: 0,
        held: 0,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// The way along `line` the arrows press: 1 toward its tip, -1 toward its base,
/// 0 for neither or for arrows across it.
fn way_along(line: Line, input: &Input) -> i32 {
    let (x, y) = (input.axis_x() as i32, input.axis_y() as i32);
    match line.toward {
        Facing::Right => x,
        Facing::Left => -x,
        Facing::Down => y,
        Facing::Up => -y,
    }
}

/// The next place a cut may go on `line` from `mark`, `way` along it, over cuts
/// already made; none past the line's last.
pub fn slide(trunks: &[Trunk], on: Line, mark: u32, way: i32) -> Option<u32> {
    let pieces = line(trunks, on);
    let end = pieces.last().map(|&i| trunks[i].end())?;
    let mut at = i64::from(mark);
    loop {
        at += i64::from(way.signum());
        if way == 0 || at <= 0 || at >= i64::from(end) {
            return None;
        }
        if piece_at(trunks, on, at as u32).is_some() {
            return Some(at as u32);
        }
    }
}

/// The arrows along the line slide the mark a place a press, repeating when
/// held: on foot, and in the tractor with the processor on (D60). Returns
/// whether it moved.
pub fn slide_mark(trunks: &[Trunk], tuning: &BuckingTuning, cut: &mut Cut, input: &Input) -> bool {
    let way = way_along(cut.line, input);
    if way == 0 || way != cut.way {
        cut.held = 0;
    }
    if way != 0 {
        cut.held = cut.held.saturating_add(1);
    }
    cut.way = way;
    let due = cut.held == 1
        || (cut.held > tuning.slide_delay
            && (cut.held - tuning.slide_delay).is_multiple_of(tuning.slide_repeat.max(1)));
    if way != 0
        && due
        && let Some(mark) = slide(trunks, cut.line, cut.mark, way)
    {
        cut.mark = mark;
        return true;
    }
    false
}

/// One step of cut mode: `b` leaves; the swing under way goes on and bites on
/// its strike step; with no swing, the arrows slide the mark and a held `a`
/// swings at it. The logger stands still throughout. Returns whether cut mode is open, and so took the step.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let Some(mut cut) = world.cut else { return false };
    if input.newly_pressed(&world.prev_input).b {
        world.cut = None;
        world.player.chop = None;
        return true;
    }
    let tuning = world.tuning.bucking.clone();
    if let Some(mut chop) = world.player.chop {
        let stroke = world.tuning.tools.stroke(chop.tool, Job::Cut);
        chop.step += 1;
        let strike = chop.step == stroke.strike;
        chop.struck |= strike;
        let done = chop.step >= stroke.steps.max(1);
        world.player.chop = (!done).then_some(chop);
        if strike {
            bite(world, &mut cut, &tuning, chop.tool, events);
        }
        if !done {
            world.cut = Some(cut);
            return true;
        }
    }

    if slide_mark(&world.trunks, &tuning, &mut cut, input) {
        cut.bites = 0;
    }

    if input.a && piece_at(&world.trunks, cut.line, cut.mark).is_some() {
        world.player.chop = Some(Chop {
            tool: tools::best(world, Job::Cut),
            at: Aim::Mark,
            step: 0,
            struck: false,
        });
        world.player.idle = 0;
    } else if world.player.chop.is_none() {
        world.player.idle = world.player.idle.saturating_add(1);
    }
    world.cut = Some(cut);
    true
}

/// `tool` bites at the mark; on the tuning's last bite the piece there is cut.
fn bite(
    world: &mut World,
    cut: &mut Cut,
    tuning: &BuckingTuning,
    tool: Tool,
    events: &mut Vec<Event>,
) {
    let Some(index) = piece_at(&world.trunks, cut.line, cut.mark) else {
        return;
    };
    let id = world.trunks[index].id;
    cut.bites += 1;
    events.push(Event::CutStruck {
        trunk: id,
        bites: cut.bites,
        tool,
    });
    if cut.bites >= tuning.bites.max(1) {
        cut.bites = 0;
        let piece = buck(world, index, cut.mark);
        let meters = [world.trunks[index].meters(), world.trunks[index + 1].meters()];
        events.push(Event::Bucked {
            trunk: id,
            into: [id, piece],
            meters,
        });
    }
}

/// Cuts the trunk at `index` at `mark`, half meters along its line, which must
/// lie inside it. The butt side keeps the trunk's id; the tip side is a new
/// piece, with the crown if the trunk had it, just after it in `world.trunks`.
/// Returns the new piece's id.
pub fn buck(world: &mut World, index: usize, mark: u32) -> u32 {
    let id = world.ids.next_id();
    let trunk = &mut world.trunks[index];
    assert!(
        trunk.offset < mark && mark < trunk.end(),
        "a cut at {mark} is not inside trunk {}",
        trunk.id
    );
    let tip = Trunk {
        id,
        offset: mark,
        half_meters: trunk.end() - mark,
        ..trunk.clone()
    };
    trunk.half_meters = mark - trunk.offset;
    trunk.crown = false;
    world.trunks.insert(index + 1, tip);
    id
}

/// A length in half meters as meters, "3" or "3.5".
pub fn meters_text(half_meters: u32) -> String {
    if half_meters.is_multiple_of(2) {
        format!("{}", half_meters / 2)
    } else {
        format!("{}.5", half_meters / 2)
    }
}

/// The mark, over the figures: a bar across the trunk, cream where a cut may go
/// and barn red on a cut already made; a tick at each meter from the cut or end
/// before it to the one after; and the lengths either side, as text on ink, above
/// a trunk lying across or to the right of one lying up and down, or on the
/// side away from the tractor cutting it with its processor.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(cut) = world.cut else { return };
    let map = &world.map;
    let Some(&first) = line(&world.trunks, cut.line).first() else { return };
    let trunk = &world.trunks[first];
    let toward = trunk.toward;
    let across = toward.is_across();
    let color = if piece_at(&world.trunks, cut.line, cut.mark).is_some() {
        CLEAR_COLOR
    } else {
        BLOCKED_COLOR
    };
    let half = THICK / 2.0;
    let at = trunk.point(map, cut.mark);
    let bar = if across {
        Rect::new(at.x - 1.0, at.y - half - 2.0, 2.0, THICK + 4.0)
    } else {
        Rect::new(at.x - half - 2.0, at.y - 1.0, THICK + 4.0, 2.0)
    };
    d.rect(bar, color).tag(CUT_TAG, cut.line.tree);

    let Some((before, after)) = bounds(&world.trunks, cut.line, cut.mark) else { return };
    let per_m = 2;
    let mut tick = before + per_m;
    while tick < after {
        if tick != cut.mark {
            let p = trunk.point(map, tick);
            let mark = if across {
                Rect::new(p.x, p.y - half - 2.0, 1.0, 2.0)
            } else {
                Rect::new(p.x - half - 2.0, p.y, 2.0, 1.0)
            };
            d.rect(mark, CLEAR_COLOR).tag(CUT_TAG, cut.line.tree);
        }
        tick += per_m;
    }
    // Where a cut would make a piece an order asks for, measured as the meters
    // are: a yellow tick either side of the trunk, over the mark's ends too.
    for half_meters in order_lengths(world, trunk.species) {
        let tick = before + half_meters;
        if tick >= after || piece_at(&world.trunks, cut.line, tick).is_none() {
            continue;
        }
        let p = trunk.point(map, tick);
        let ends = if across {
            [
                Rect::new(p.x - 1.0, p.y - half - 3.0, 2.0, 3.0),
                Rect::new(p.x - 1.0, p.y + half, 2.0, 3.0),
            ]
        } else {
            [
                Rect::new(p.x - half - 3.0, p.y - 1.0, 3.0, 2.0),
                Rect::new(p.x + half, p.y - 1.0, 3.0, 2.0),
            ]
        };
        for end in ends {
            d.rect(end, ORDER_COLOR).tag(ORDER_TICK_TAG, half_meters);
        }
    }

    let (near, far) = (meters_text(cut.mark - before), meters_text(after - cut.mark));
    // On screen, the stump's side is left of a trunk lying right and above one
    // lying down.
    let forward = matches!(toward, Facing::Right | Facing::Down);
    let (first_text, second_text) = if forward { (near, far) } else { (far, near) };
    // From the tractor's seat (D60), on the side of the log away from it, so
    // the lengths never cover it.
    let seat = crate::tractor::driven(world).and_then(|tractor| {
        let end = tractor.end_of(crate::tractor::Attachment::Processor)?;
        Some(tractor.toward(end))
    });
    if across {
        let text = format!("{first_text}|{second_text}");
        let w = 8.0 * text.len() as f32;
        let y = if seat == Some(Facing::Down) { at.y + half + 3.0 } else { at.y - half - 2.0 - 10.0 };
        label(d, vec2(at.x - w / 2.0, y), &text, cut.line.tree);
    } else {
        let w = 8.0 * first_text.len().max(second_text.len()) as f32;
        let x = if seat == Some(Facing::Left) { at.x - half - 3.0 - w } else { at.x + half + 3.0 };
        label(d, vec2(x, at.y - 10.0), &first_text, cut.line.tree);
        label(d, vec2(x, at.y + 2.0), &second_text, cut.line.tree);
    }
}

/// The lengths the orders on the board ask for in `species`, in half meters,
/// shortest first, each once.
pub fn order_lengths(world: &World, species: Species) -> Vec<u32> {
    let mut lengths: Vec<u32> = (world.orders.iter())
        .filter(|order| order.species == species)
        .map(|order| order.half_meters)
        .collect();
    lengths.sort_unstable();
    lengths.dedup();
    lengths
}

/// `text` at `pos` in cream on a box of ink a pixel bigger round it.
fn label(d: &mut DrawList, pos: Vec2, text: &str, tree: u32) {
    let w = 8.0 * text.len() as f32;
    d.rect(Rect::new(pos.x - 1.0, pos.y - 1.0, w + 1.0, 9.0), INK)
        .tag(CUT_TAG, tree);
    d.text(pos, text, CLEAR_COLOR).tag(CUT_TAG, tree);
}

/// Cut mode is on a line that is there, its mark inside it, its bites short of a
/// cut; a swing at the mark is only in cut mode, and one at a tree never.
pub fn check(world: &World) -> Result<(), String> {
    let aim = world.player.chop.map(|chop| chop.at);
    let Some(cut) = world.cut else {
        if aim == Some(Aim::Mark) {
            return Err("a swing at the mark with cut mode shut".to_string());
        }
        return Ok(());
    };
    if let Some(Aim::Tree(tree)) = aim {
        return Err(format!("a swing at tree {tree} in cut mode"));
    }
    let pieces = line(&world.trunks, cut.line);
    let Some(&last) = pieces.last() else {
        return Err(format!("cut mode on {:?}, which has no trunk", cut.line));
    };
    let end = world.trunks[last].end();
    if cut.mark == 0 || cut.mark >= end {
        return Err(format!(
            "the mark at {} is off the line {:?}, 0 to {end}",
            cut.mark, cut.line
        ));
    }
    if cut.bites >= world.tuning.bucking.bites.max(1) {
        return Err(format!("{} bites at the mark and no cut", cut.bites));
    }
    Ok(())
}

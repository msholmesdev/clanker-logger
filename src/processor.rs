//! The processor (D56, D60), one of the tractor's attachments, sold at the
//! garage once the tractor is owned and kept in the barn, on either end (D64).
//! It cuts to length: from the seat, a fresh press of its end's key at a log
//! lying beyond that end, `REACH` deep, opens cut mode on its line
//! (`bucking::Cut`), the mark at the half meter nearest the end's tip. The
//! tractor holds still; the arrows along the log slide the mark as on foot
//! (`bucking::slide_mark`); the key held at the mark saws through in
//! `saw_steps`, a quarter second, and letting go sooner starts again; `b`
//! closes it. The choice of where to cut stays the
//! logger's, and only the waiting goes. It does not fell.

use engine::prelude::*;

use crate::bucking::{self, Cut};
use crate::tractor::{self, Attachment, Button};
use crate::{Event, World};

/// How far in front of the footprint a log is in the processor's reach, in
/// pixels.
pub const REACH: i32 = 8;

/// Whether the tractor is driven with the processor on.
pub fn on(world: &World) -> bool {
    tractor::working(world, Attachment::Processor)
}

/// The log in the processor's reach that can be cut, with cut mode shut, and
/// the mark cut mode would open at on it: the place a cut may go nearest the
/// tip of its end. Of two, the one whose mark is nearer, ties to the first.
pub fn at_hand(world: &World) -> Option<(usize, u32)> {
    if !on(world) || world.cut.is_some() {
        return None;
    }
    let tractor = world.tractor.as_ref()?;
    let end = tractor.end_of(Attachment::Processor)?;
    let (near, nose) = (tractor::edge(tractor, end, REACH), tractor::tip(tractor, end));
    let mut best: Option<(f32, usize, u32)> = None;
    for (index, trunk) in world.trunks.iter().enumerate() {
        if !trunk.rect(&world.map).overlaps(near) {
            continue;
        }
        let Some((first, last)) = bucking::cuttable(trunk) else { continue };
        let mark = bucking::nearest_mark(&world.map, trunk, nose).clamp(first, last);
        let off = (trunk.point(&world.map, mark) - nose).length();
        if best.is_none_or(|(least, _, _)| off < least) {
            best = Some((off, index, mark));
        }
    }
    best.map(|(_, index, mark)| (index, mark))
}

/// The giant's log in the processor's reach, which it cannot cut (D87), with
/// none it can.
pub fn giant_at_hand(world: &World) -> Option<u32> {
    if !on(world) || world.cut.is_some() || at_hand(world).is_some() {
        return None;
    }
    let tractor = world.tractor.as_ref()?;
    let end = tractor.end_of(Attachment::Processor)?;
    let near = tractor::edge(tractor, end, REACH);
    (world.trunks.iter())
        .find(|trunk| crate::wood::too_big(trunk) && trunk.rect(&world.map).overlaps(near))
        .map(|trunk| trunk.id)
}

/// The processor's part of a step in the tractor, after `b` and the barn's
/// swap, with the key of its end: a fresh press at a log opens cut mode on
/// it, and at a giant's log is refused out loud. Returns whether it opened,
/// the tractor standing still.
pub fn press(world: &mut World, key: Button, events: &mut Vec<Event>) -> bool {
    if !key.fresh {
        return false;
    }
    if let Some(id) = giant_at_hand(world) {
        events.push(Event::GiantRefused { id, why: crate::giants::Refusal::Shed });
        return false;
    }
    let Some((index, mark)) = at_hand(world) else { return false };
    world.cut = Some(Cut {
        line: world.trunks[index].line(),
        mark,
        bites: 0,
        way: 0,
        held: 0,
    });
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.saw = 0;
    }
    true
}

/// One step of cut mode from the seat: a fresh `b` closes it; the arrows slide
/// the mark; the key of the processor's end held at a place a cut may go
/// saws, and on the `saw_steps`th step cuts there. Returns true: the tractor
/// stands still.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let Some(mut cut) = world.cut else { return false };
    let saw = world.tractor.as_ref().map_or(0, |tractor| tractor.saw);
    if input.newly_pressed(&world.prev_input).b {
        world.cut = None;
        set_saw(world, 0);
        return true;
    }
    let tuning = world.tuning.bucking.clone();
    let mut saw = if bucking::slide_mark(&world.trunks, &tuning, &mut cut, input) { 0 } else { saw };
    world.cut = Some(cut);
    let at = bucking::piece_at(&world.trunks, cut.line, cut.mark);
    let end = world.tractor.as_ref().and_then(|tractor| tractor.end_of(Attachment::Processor));
    let held = end.is_some_and(|end| end.button(input, &world.prev_input).held);
    let (Some(index), true) = (at, held) else {
        set_saw(world, 0);
        return true;
    };
    let id = world.trunks[index].id;
    saw += 1;
    if saw == 1 {
        events.push(Event::Sawing { trunk: id });
    }
    if saw >= world.tuning.tractor.saw_steps.max(1) {
        saw = 0;
        let piece = bucking::buck(world, index, cut.mark);
        let meters = [world.trunks[index].meters(), world.trunks[index + 1].meters()];
        events.push(Event::Bucked { trunk: id, into: [id, piece], meters });
    }
    set_saw(world, saw);
    true
}

fn set_saw(world: &mut World, saw: u32) {
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.saw = saw;
    }
}

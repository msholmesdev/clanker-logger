//! Sounds (D30): every event's sound is one the assets define and every sound
//! is played by some event, the crossing's bell rings as its lamps change while
//! it warns, and the sounds of one action are heard in a run.

mod common;

use common::{held, world_at};
use engine::assets::Assets;
use engine::prelude::*;
use logger::rail::FLASH_STEPS;
use logger::scenarios::TRAIN_DUE_IN;
use logger::planting::Refusal;
use logger::{Event, Facing, Item, Tool, World};

/// One of every kind of event.
fn every_event() -> Vec<Event> {
    vec![
        Event::Chopped { tree: 1, chops: 1, tool: Tool::Axe },
        Event::Chopped { tree: 1, chops: 1, tool: Tool::Chainsaw },
        Event::FellRefused { tree: 1, toward: Facing::Up },
        Event::TreeFelled { tree: 1, trunk: 2, toward: Facing::Up, meters: 11.0 },
        Event::CutStruck { trunk: 2, bites: 1, tool: Tool::Axe },
        Event::CutStruck { trunk: 2, bites: 1, tool: Tool::BowSaw },
        Event::CutStruck { trunk: 2, bites: 1, tool: Tool::Chainsaw },
        Event::Bucked { trunk: 2, into: [2, 3], meters: [3.0, 8.0] },
        Event::Lifted { trunk: 2, kg: 60 },
        Event::LiftRefused { trunk: 3, kg: 160 },
        Event::PutDown { trunk: 2 },
        Event::PutDownRefused { trunk: 2 },
        Event::Delivered { piece: 2, stock: 1 },
        Event::StockFull { piece: 2 },
        Event::OrderFilled { order: 1, pay: 90, money: 90 },
        Event::OrderRefused { order: 1, short: 1 },
        Event::ScrapSold { piece: 2, pay: 6, money: 6 },
        Event::Bought { item: Item::Cow, price: 500, money: 0 },
        Event::PurchaseRefused { item: Item::Cow, price: 500, money: 0 },
        Event::LeadTaken,
        Event::LeadDropped,
        Event::Loaded { trunk: 3, kg: 160 },
        Event::TrainDue { heading: Facing::Down },
        Event::Bell,
        Event::TrainHeld,
        Event::TrainPassed { heading: Facing::Down },
        Event::Slept { day: 1 },
        Event::Morning { day: 2, slept: true },
        Event::OrderRotated { order: 1 },
        Event::Planted { sapling: 5, cell: Cell::new(30, 50), left: 4 },
        Event::PlantRefused { cell: Cell::new(30, 50), why: Refusal::Ground },
        Event::TreeGrown { tree: 5 },
    ]
}

fn assets() -> &'static Assets {
    Assets::cached(World::ASSETS).expect("the assets load")
}

#[test]
fn every_sound_an_event_names_is_in_the_assets_and_every_sound_is_played() {
    let events = every_event();
    if let Err(problem) = check_sounds::<World>(&events) {
        panic!("{problem:?}");
    }
    let played: Vec<&str> = events.iter().filter_map(World::sound).collect();
    for sound in assets().sounds() {
        assert!(played.contains(&sound.name.as_str()), "no event plays `{}`", sound.name);
    }
    // Only the train leaving, and the order rotated off and a pine grown in the
    // night, are silent.
    let silent: Vec<&Event> = events.iter().filter(|e| World::sound(e).is_none()).collect();
    assert_eq!(silent.len(), 3, "{silent:?}");
}

#[test]
fn a_refusal_sounds_alike_wherever_it_comes_from_and_unlike_any_success() {
    let refused = [
        "fell_refused",
        "lift_refused",
        "put_down_refused",
        "stock_full",
        "order_refused",
        "purchase_refused",
        "plant_refused",
    ];
    let events = every_event();
    for event in &events {
        let kind = event_type(event);
        let sound = World::sound(event);
        if refused.contains(&kind.as_str()) {
            assert_eq!(sound, Some("refused"), "{kind}");
        } else {
            assert_ne!(sound, Some("refused"), "{kind}");
        }
    }
}

#[test]
fn every_sound_is_short_and_none_clips() {
    for sound in assets().sounds() {
        let samples = sound.sound();
        let peak = samples.samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
        assert!(peak < 0.95, "`{}` peaks at {peak}", sound.name);
        // The longest is a tree coming down, 1.8 s.
        assert!(samples.seconds() < 2.0, "`{}` lasts {} s", sound.name, samples.seconds());
    }
    // The bell rings on under the next strike, as a bell does, but it is down
    // to a tenth before the lamps change and it rings again.
    let bell = assets().sound("bell").expect("a bell").sound().makeup();
    let ring = FLASH_STEPS as f32 / 60.0;
    assert!(bell.rise + bell.fall < ring, "the bell is at a tenth after {} s", bell.rise + bell.fall);
}

#[test]
fn the_moo_is_a_voice_heard_on_small_speakers() {
    // `moo.wav`, made by `scripts/make_moo.py` (D33): over a second, swelling
    // and sagging, its energy over the mouth's formants and not the
    // fundamental alone, which small speakers barely play, and no one band
    // ringing as a note.
    let moo = assets().sound("moo").expect("a moo").sound();
    assert!(moo.seconds() > 1.0, "the moo lasts {} s", moo.seconds());
    let makeup = moo.makeup();
    let half = makeup.half_hz.expect("a pitch");
    assert!((200.0..600.0).contains(&half), "the moo: {makeup}");
    assert!(makeup.bands[0].0 < 0.45, "the moo: {makeup}");
    assert!(makeup.rise > 0.1, "the moo swells: {makeup}");
}

#[test]
fn the_blows_on_wood_sound_of_wood_and_not_of_hiss() {
    // What the owner heard as a blow on wood, of the chop (the engine's
    // docs/sound-design.md): half the energy between 200 and 600 Hz, no third
    // of an octave holding near half, which rings hollow, and quickly down.
    for name in ["chop", "bite", "thud", "stack"] {
        let makeup = assets().sound(name).expect(name).sound().makeup();
        let half = makeup.half_hz.expect("a pitch");
        assert!((200.0..600.0).contains(&half), "`{name}`: half under {half} Hz");
        assert!(makeup.bands[0].0 < 0.45, "`{name}`: {makeup}");
        assert!(makeup.fall < 0.1, "`{name}`: {makeup}");
    }
}

#[test]
fn the_bell_rings_as_the_lamps_change_while_the_crossing_warns() {
    let mut world = world_at("train_due");
    let warn = (world.tuning.rail.warn * 60.0).round() as u32;
    let mut rings = Vec::new();
    for frame in 1..=TRAIN_DUE_IN + warn + 120 {
        for event in held(&mut world, Input::NONE, 1) {
            if World::sound(&event) == Some("bell") {
                rings.push(frame);
            }
        }
    }
    // `TrainDue` rings the first, then each change of the lamps until the
    // train enters: three times a second over the 5 s of warning.
    let due = TRAIN_DUE_IN;
    let mut want = vec![due];
    want.extend((1..warn / FLASH_STEPS).map(|n| due + n * FLASH_STEPS - 1));
    assert_eq!(rings, want);
    assert_eq!(rings.len() as u32, warn / FLASH_STEPS);
}

#[test]
fn felling_a_tree_is_heard_chop_by_chop_and_then_its_crash() {
    let run = common::run("ready_to_fell", "a:400");
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
    }
    let sounds: Vec<&str> = runner.events().iter().filter_map(|e| World::sound(&e.event)).collect();
    assert_eq!(sounds, ["chop", "chop", "chop", "chop", "chop", "chop", "fell"]);
}

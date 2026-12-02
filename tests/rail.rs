//! The passing train (D7, D28): due on a schedule, north and south by turns;
//! the signals flash and the track is closed from its bells until it has
//! passed; it stops short of the logger, the cow or the sled on the track and
//! waits until they are clear; and its smoke shows from the warehouse door.

mod common;

use common::{LEFT, RIGHT, UP, draw_list, held};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::rail::{self, SIGNAL_TAG, TRAIN_TAG};
use logger::smoke::SMOKE_TAG;
use logger::scenarios::TRAIN_DUE_IN;
use logger::{Event, Facing, Tuning, World, cow, map_rect};

/// The tuning at `start` with the numbers these tests count in: the first
/// train in 2 s, after 1 s of bells, and one every 12 s, of 4 cars at 2 px a
/// step, slowing to 1 within 32 px of a stop 12 px short.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::tuning_at(start);
    let rail = &mut tuning.rail;
    (rail.first, rail.every, rail.warn) = (2.0, 12.0, 1.0);
    (rail.cars, rail.speed, rail.slow_speed) = (4, 120.0, 60.0);
    (rail.slow_within, rail.stop_gap, rail.pull_away) = (32.0, 12.0, 0.5);
    tuning.player.speed = 60.0;
    tuning.player.diagonal_speed = 60.0;
    tuning
}

fn world_at(start: &str) -> World {
    World::new(1, tuning(start))
}

/// Steps the world `steps` times with no input, every step checked, with each
/// event and the frame it came on.
fn wait(world: &mut World, steps: u32, frame: &mut u32) -> Vec<(u32, Event)> {
    let mut out = Vec::new();
    for _ in 0..steps {
        *frame += 1;
        for event in held(world, Input::NONE, 1) {
            out.push((*frame, event));
        }
    }
    out
}

fn train(world: &World) -> &logger::Train {
    world.rail.train.as_ref().expect("a train on the line")
}

fn train_rect(world: &World) -> Rect {
    rail::train_rect(train(world), &world.map, &world.tuning.rail)
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

#[test]
fn the_track_is_the_two_rail_columns_the_whole_height_of_the_map() {
    let world = world_at("clearing");
    let track = rail::track(&world.map);
    assert_eq!((track.w, track.h), (16.0, map_rect(&world.map).h));
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            let cell = Cell::new(col, row);
            let inside = track.contains(world.map.cell_rect(cell).center());
            let rail = world.map.kind(cell) == Some(rail::RAIL_KIND);
            assert_eq!(rail, inside, "{cell:?} is rail {rail}, in the track {inside}");
        }
    }
    assert_eq!(world.map.spawns_of(rail::SIGNAL_SPAWN).count(), 2);
}

#[test]
fn trains_pass_on_schedule_north_and_south_by_turns() {
    let mut world = world_at("clearing");
    let mut frame = 0;
    let events = wait(&mut world, 60 * 26, &mut frame);
    let at = logger::rail::crossing(&world.map);
    let rail: Vec<(u32, Event)> = (events.into_iter())
        .filter(|(_, event)| matches!(event, Event::TrainDue { .. } | Event::TrainPassed { .. }))
        .collect();
    let due = |heading| Event::TrainDue { heading, x: at.x, y: at.y };
    // Due 1 s before it enters at 2 s, on frame 120; it runs 560 px of map and
    // its own 150 at 2 px a step: 355 steps, the last 354 frames on.
    let run = (560 + 150) / 2 - 1;
    let (down, up) = (Facing::Down, Facing::Up);
    assert_eq!(
        rail,
        [
            (60, due(down)),
            (120 + run, Event::TrainPassed { heading: down }),
            (60 + 720, due(up)),
            (120 + 720 + run, Event::TrainPassed { heading: up }),
            (60 + 1440, due(down)),
        ]
    );
}

#[test]
fn the_train_enters_from_past_the_map_and_runs_two_pixels_a_step_on_the_rails() {
    let mut world = world_at("train_due");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN, &mut frame);
    let area = map_rect(&world.map);
    let track = rail::track(&world.map);
    assert!(train_rect(&world).bottom() <= area.y, "it is due unseen, past the map's top");
    let mut last = train(&world).nose;
    let mut on_map = 0;
    while world.rail.train.is_some() {
        let rect = train_rect(&world);
        assert!(track.contains_rect(Rect::new(rect.x, track.y, rect.w, track.h)), "{rect:?} is on the rails");
        wait(&mut world, 1, &mut frame);
        if let Some(train) = &world.rail.train {
            assert!(train.nose - last == 0 || train.nose - last == 2, "it moved {}", train.nose - last);
            last = train.nose;
            on_map += u32::from(train_rect(&world).overlaps(area));
        }
    }
    assert!(on_map > 300, "it was on the map {on_map} steps");
}

#[test]
fn the_signals_flash_while_a_train_is_due_or_passing() {
    let mut world = world_at("train_due");
    let frames = |world: &World| -> Vec<u32> {
        (draw_list(world).tagged(SIGNAL_TAG))
            .map(|command| match command.op {
                Op::Sprite { frame, .. } => frame,
                _ => panic!("a signal is a sprite"),
            })
            .collect()
    };
    assert_eq!(frames(&world), [0, 0], "dark while the track is open");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN + 5, &mut frame);
    let lit = frames(&world);
    assert!(lit.iter().all(|&f| f > 0) && lit[0] != lit[1], "lit by turns: {lit:?}");
    wait(&mut world, rail::FLASH_STEPS, &mut frame);
    assert_eq!(frames(&world), [lit[1], lit[0]], "and the lamps swap");
    while world.rail.train.is_some() {
        wait(&mut world, 1, &mut frame);
    }
    assert_eq!(frames(&world), [0, 0], "dark again once it has passed");
}

#[test]
fn the_closed_track_holds_the_logger_back_until_the_train_has_passed() {
    let mut world = world_at("train_due");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN, &mut frame);
    assert!(world.rail.closed());
    held(&mut world, RIGHT, 60);
    let track = rail::track(&world.map);
    let body = world.player.body.rect();
    assert_eq!(body.right(), track.x, "stopped flush at the track's edge");
    assert_eq!(bar(&world), "train passing");
    // Pressing up and right, they slide north along the edge.
    let y = world.player.body.y;
    held(&mut world, Input { up: true, right: true, ..Input::NONE }, 4);
    assert_eq!((world.player.body.rect().right(), world.player.body.y), (track.x, y - 4));
    held(&mut world, Input { down: true, right: true, ..Input::NONE }, 4);
    while world.rail.train.is_some() {
        held(&mut world, RIGHT, 1);
        assert!(!world.player.body.rect().overlaps(track), "on the track while it is closed");
    }
    held(&mut world, Input::NONE, 1);
    assert_eq!(bar(&world), "");
    held(&mut world, RIGHT, 8);
    assert!(world.player.body.rect().overlaps(track), "open again, they walk onto it");
}

#[test]
fn the_train_stops_short_of_the_logger_and_goes_on_once_they_step_off() {
    let mut world = world_at("on_track");
    let mut frame = 0;
    let events = wait(&mut world, TRAIN_DUE_IN + 600, &mut frame);
    assert!(events.iter().any(|(_, event)| matches!(event, Event::TrainHeld { .. })));
    let body = world.player.body.rect();
    assert_eq!(body.y as i32 - train(&world).nose, 12, "it stands 12 px short of them");
    // Walking along the closed track is allowed, but not into the train.
    held(&mut world, UP, 30);
    assert_eq!(world.player.body.rect().y as i32, train(&world).nose, "they stop at the engine");
    held(&mut world, LEFT, 12);
    assert!(!world.player.body.rect().overlaps(rail::track(&world.map)), "off the track");
    let mut passed = false;
    for _ in 0..600 {
        passed |= wait(&mut world, 1, &mut frame).iter().any(|(_, e)| matches!(e, Event::TrainPassed { .. }));
        if passed {
            break;
        }
    }
    assert!(passed, "it went on and passed");
}

#[test]
fn the_train_waits_for_the_cow_and_its_sled_on_the_track() {
    let mut world = world_at("cow_on_track");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN + 600, &mut frame);
    // The logger steps off the track; the cow and sled, behind them on the
    // trail, are still on it, and the train comes on only as they leave it.
    let track = rail::track(&world.map);
    let mut held_for_the_cow = false;
    for _ in 0..80 {
        held(&mut world, LEFT, 1);
        let logger_off = !world.player.body.rect().overlaps(track);
        let train = train(&world);
        held_for_the_cow |= logger_off && train.moved == 0 && !rail::on_track(&world).is_empty();
    }
    assert!(held_for_the_cow, "it waited for the cow and sled after the logger was off");
    let cow = world.cow.as_ref().unwrap();
    assert!(!cow::body_at(cow.at()).overlaps(track) && !cow.sled_rect(&world.tuning.cow).overlaps(track));
    while world.rail.train.is_some() {
        wait(&mut world, 1, &mut frame);
    }
}

#[test]
fn its_smoke_shows_from_the_warehouse_door() {
    let mut world = world_at("clearing");
    let view = logger::camera::view(world.camera);
    let mut frame = 0;
    let (mut smoke, mut train) = (0, 0);
    for _ in 0..60 * 16 {
        wait(&mut world, 1, &mut frame);
        let list = draw_list(&world);
        smoke += u32::from(list.tagged(SMOKE_TAG).next().is_some());
        train += u32::from(list.tagged(TRAIN_TAG).next().is_some());
    }
    assert_eq!(world.camera, view.pos(), "the logger stood at the door");
    assert_eq!(train, 0, "the train itself is out of view");
    assert!(smoke > 60, "smoke was in view on {smoke} frames");
}

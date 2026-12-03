//! The water's glints (D51): they show on the river and the pond and keep off
//! the banks, come and go in under a second, drift east on the river and stay
//! put on the pond, run on with the clock from day to day, are drawn flat under
//! every shadow, and show on the town's pond too.

mod common;

use std::collections::BTreeMap;

use common::{draw_list, world_at};
use engine::prelude::*;
use logger::camera::view;
use logger::water::{BEAT, GLINT_TAG, Glint, WIDTHS, glints, open, time};

/// The glints of `map` in `view` at each step from `from` for `steps` steps.
fn over(map: &Map, view: Rect, from: u64, steps: u64) -> Vec<Vec<Glint>> {
    (from..from + steps).map(|t| glints(map, view, t)).collect()
}

/// The box round the homestead's pond, in the world.
fn pond() -> Rect {
    Rect::new(38.0 * 8.0, 55.0 * 8.0, 15.0 * 8.0, 9.0 * 8.0)
}

/// The pixels a glint covers: its crest and, under it, its trough.
fn pixels(glint: &Glint) -> Vec<Vec2> {
    let mut at = Vec::new();
    for dx in 0..glint.width as i32 {
        at.push(vec2((glint.x + dx) as f32 + 0.5, glint.y as f32 + 0.5));
        if dx > 0 && dx < glint.width as i32 - 1 {
            at.push(vec2((glint.x + dx) as f32 + 0.5, glint.y as f32 + 1.5));
        }
    }
    at
}

#[test]
fn glints_show_on_the_river_all_the_time_and_keep_off_its_banks() {
    let world = world_at("river");
    let frames = over(&world.map, view(world.camera), 0, 600);
    let counts: Vec<usize> = frames.iter().map(Vec::len).collect();
    let mean = counts.iter().sum::<usize>() as f32 / counts.len() as f32;
    assert!(counts.iter().all(|&n| n >= 2), "a moment with almost none: {:?}", counts.iter().min());
    assert!((6.0..40.0).contains(&mean), "{mean:.1} glints at a time on the river");
    for glint in frames.iter().flatten() {
        assert!(glint.river, "glint {} by the bridge is the river's", glint.id);
        for at in pixels(glint) {
            let cell = world.map.cell_at(at).expect("on the map");
            assert!(open(&world.map, cell), "glint {} reaches {cell}, by the bank", glint.id);
        }
    }
}

#[test]
fn a_glint_comes_and_goes_in_under_a_second_widening_and_narrowing() {
    let world = world_at("river");
    let frames = over(&world.map, view(world.camera), 0, 900);
    // Each glint's widths step by step while it shows, a run at a time.
    let mut runs: BTreeMap<u32, Vec<Vec<u32>>> = BTreeMap::new();
    let mut last: BTreeMap<u32, usize> = BTreeMap::new();
    for (step, glints) in frames.iter().enumerate() {
        for glint in glints {
            let list = runs.entry(glint.id).or_default();
            if last.get(&glint.id) != Some(&(step.wrapping_sub(1))) {
                list.push(Vec::new());
            }
            list.last_mut().unwrap().push(glint.width);
            last.insert(glint.id, step);
        }
    }
    let whole: Vec<&Vec<u32>> = (runs.values().flatten())
        .filter(|widths| widths.len() as u64 == BEAT * WIDTHS.len() as u64)
        .collect();
    assert!(whole.len() > 20, "{} glints seen whole", whole.len());
    for widths in &whole {
        let beats: Vec<u32> = widths.chunks(BEAT as usize).map(|beat| beat[0]).collect();
        assert_eq!(beats, WIDTHS, "a glint widens and narrows");
    }
    // None shows longer than its life, under a second.
    for widths in runs.values().flatten() {
        assert!(widths.len() as u64 <= BEAT * WIDTHS.len() as u64);
        assert!(widths.len() < 60);
    }
}

#[test]
fn a_glint_on_the_river_drifts_east_and_one_on_the_pond_stays_put() {
    let world = world_at("river");
    let mut drifts = Vec::new();
    for (map, view, river) in [(&world.map, view(world.camera), true), (&world.map, pond(), false)] {
        let frames = over(map, view, 0, 900);
        // Each show of each glint, a run of steps in a row: its middle each step.
        let mut shows: BTreeMap<u32, Vec<Vec<i32>>> = BTreeMap::new();
        let mut last: BTreeMap<u32, usize> = BTreeMap::new();
        for (step, glints) in frames.iter().enumerate() {
            for glint in glints {
                assert_eq!(glint.river, river, "glint {} at step {step}", glint.id);
                let list = shows.entry(glint.id).or_default();
                if last.get(&glint.id) != Some(&step.wrapping_sub(1)) {
                    list.push(Vec::new());
                }
                list.last_mut().unwrap().push(glint.x + glint.width as i32 / 2);
                last.insert(glint.id, step);
            }
        }
        let place = if river { "river" } else { "pond" };
        assert!(shows.len() > 5, "{} glints seen on the {place}", shows.len());
        for (id, path) in shows.iter().flat_map(|(id, list)| list.iter().map(move |path| (id, path))) {
            for pair in path.windows(2) {
                let step = pair[1] - pair[0];
                if river {
                    assert!((0..=1).contains(&step), "glint {id} on the river: {path:?}");
                } else {
                    assert_eq!(step, 0, "glint {id} on the pond moves: {path:?}");
                }
            }
            if river {
                drifts.push(path[path.len() - 1] - path[0]);
            }
        }
    }
    assert!(drifts.iter().any(|&drift| drift >= 8), "the river's glints drift: {drifts:?}");
}

#[test]
fn the_glints_run_on_with_the_clock_into_the_next_day() {
    let mut world = world_at("river");
    let length = world.tuning.clock.length();
    world.clock.tick = length - 1;
    let evening = time(&world);
    world.clock.day += 1;
    world.clock.tick = 0;
    assert_eq!(time(&world), evening + 1, "the morning goes on from the night before");
}

#[test]
fn the_frame_draws_the_glints_flat_on_the_water_under_every_shadow() {
    let mut world = world_at("river");
    let at = (0..600).find(|&t| glints(&world.map, view(world.camera), t).len() >= 3).expect("glints");
    world.clock.tick = at as u32;
    let list = draw_list(&world);
    let commands = list.commands();
    let drawn: Vec<usize> = (0..commands.len())
        .filter(|&i| commands[i].tag.is_some_and(|tag| tag.kind == GLINT_TAG))
        .collect();
    assert!(drawn.len() >= 3, "{} glint commands", drawn.len());
    let map = common::index_of(&list, "map", 0);
    let first_shadow = (commands.iter()).position(|c| c.blend == Blend::Darker).expect("shadows");
    for &i in &drawn {
        assert!(matches!(commands[i].op, Op::Rect { .. }), "a glint is a flat rect");
        assert!(map < i && i < first_shadow, "a glint lies on the water, under every shadow");
    }
}

#[test]
fn the_town_s_pond_glints_too() {
    let world = world_at("town");
    let frames = over(&world.town.map, view(world.camera), 0, 600);
    let seen = frames.iter().flatten().count();
    assert!(seen > 0, "no glint on the town's pond");
    assert!(frames.iter().flatten().all(|glint| !glint.river));
    let mut world = world;
    let at = frames.iter().position(|glints| !glints.is_empty()).unwrap();
    world.clock.tick = at as u32;
    let list = draw_list(&world);
    assert!(list.tagged(GLINT_TAG).count() > 0, "the town's frame draws them");
}

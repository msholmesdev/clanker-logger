//! The night's lights (D80): headlights ahead of the vehicle the logger drives
//! and no lantern while they drive it, and the cap: however many lights fall
//! on a pixel, it gets no more than `light_max` over the ambient.

mod common;

use common::{B, draw_list, press, walk_to};
use engine::assets::Assets;
use engine::prelude::*;
use engine::{Cone, pixel_lights_at};
use logger::clock::{self, HEADLIGHT_TAG, LANTERN_TAG, STREET_LAMP_TAG};
use logger::decor::{self, LAMP_LIGHT_TAG};
use logger::workshop::Good;
use logger::{Facing, World, lights};

const WAYS: [Facing; 4] = [Facing::Right, Facing::Down, Facing::Left, Facing::Up];

fn world_at(start: &str) -> World {
    common::world_at(start)
}

/// Midnight, or near it: the middle of the night.
fn night(world: &mut World) {
    let [_, night, dawn, _] = world.tuning.clock.bounds();
    world.clock.tick = (night + dawn) / 2;
}

/// The camera and the light layer of `world`'s frame alone, the camera first:
/// what lights a pixel, and nothing else to draw, so a pixel's lights are
/// quick to read.
fn light_layer(world: &World) -> DrawList {
    let mut layer = DrawList::new();
    for command in draw_list(world).commands() {
        let tag = command.tag;
        match command.op {
            Op::Camera { pos } => layer.camera(pos),
            Op::Lights { ambient } => layer.lights(ambient),
            Op::Light { center, radius, color, bands, dither, cone, .. } => {
                let light = layer.light(center, radius, color).bands(bands);
                let light = if dither { light.dither() } else { light };
                let light = match cone {
                    Some(Cone { direction, half_angle }) => light.cone(direction, half_angle),
                    None => light,
                };
                let tag = tag.expect("every light is tagged");
                light.tag(tag.kind, tag.id);
            }
            _ => {}
        }
    }
    layer
}

/// The snapped camera of `list`, its last.
fn camera(list: &DrawList) -> (i32, i32) {
    let pos = (list.commands().iter())
        .filter_map(|command| match command.op {
            Op::Camera { pos } => Some(pos),
            _ => None,
        })
        .find(|pos| *pos != Vec2::ZERO)
        .unwrap_or(Vec2::ZERO);
    ((pos.x + 0.5).floor() as i32, (pos.y + 0.5).floor() as i32)
}

fn assets() -> &'static Assets {
    Assets::cached(World::ASSETS).expect("the assets load")
}

/// What lights the world pixel `at` in `layer`: the factor, each channel, and
/// the tags of the lights that added to it. None off the canvas.
fn lit_at(layer: &DrawList, at: (i32, i32)) -> Option<([u32; 3], Vec<&'static str>)> {
    let (cx, cy) = camera(layer);
    let (x, y) = (at.0 - cx, at.1 - cy);
    let (w, h) = World::CANVAS_SIZE;
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return None;
    }
    let traces = pixel_lights_at(layer, assets(), World::CANVAS_SIZE, Overlay::Off, x as u32, y as u32);
    let trace = traces.last()?;
    let tags = (trace.lights.iter())
        .filter(|reach| reach.added != [0; 3])
        .filter_map(|reach| reach.tag.map(|tag| tag.kind))
        .collect();
    Some((trace.factor, tags))
}

fn pixel(v: Vec2) -> (i32, i32) {
    (v.x.floor() as i32, v.y.floor() as i32)
}

/// Asserts that the headlights light ahead of their start the way `way`
/// faces and nothing behind it, and that no lantern is lit.
fn shines(world: &World, way: Facing, id: u32) {
    let (start, angle, at_id) = clock::headlights(world).expect("headlights while driving");
    assert_eq!((angle, at_id), (clock::angle(way), id));
    let list = draw_list(world);
    assert!(list.tagged(HEADLIGHT_TAG).count() >= 1, "the headlights are drawn facing {way:?}");
    assert_eq!(list.tagged(LANTERN_TAG).count(), 0, "no lantern at the wheel");
    let (dx, dy) = way.delta();
    let step = vec2(dx as f32, dy as f32);
    let layer = light_layer(world);
    for ahead in [8.0, 24.0, 40.0] {
        let (_, tags) = lit_at(&layer, pixel(start + step * ahead)).expect("ahead on screen");
        assert!(tags.contains(&HEADLIGHT_TAG), "lit {ahead} px ahead facing {way:?}: {tags:?}");
    }
    for behind in [6.0, 20.0] {
        if let Some((_, tags)) = lit_at(&layer, pixel(start - step * behind)) {
            assert!(!tags.contains(&HEADLIGHT_TAG), "unlit {behind} px behind facing {way:?}");
        }
    }
}

#[test]
fn the_trucks_headlights_shine_ahead_each_way_at_night_and_not_by_day() {
    let mut world = world_at("driving");
    assert!(draw_list(&world).tagged(HEADLIGHT_TAG).next().is_none(), "no headlights by day");
    night(&mut world);
    for way in WAYS {
        world.truck.as_mut().expect("the truck").facing = way;
        shines(&world, way, 0);
    }
}

#[test]
fn the_tractors_headlights_shine_ahead_each_way_at_night_and_not_by_day() {
    let mut world = world_at("tractor");
    assert!(draw_list(&world).tagged(HEADLIGHT_TAG).next().is_none(), "no headlights by day");
    night(&mut world);
    for way in WAYS {
        world.tractor.as_mut().expect("the tractor").facing = way;
        shines(&world, way, 1);
    }
}

#[test]
fn the_truck_driven_in_town_has_its_headlights_too() {
    let mut world = world_at("town_truck");
    night(&mut world);
    let way = world.truck.as_ref().and_then(|truck| truck.errand.as_ref()).expect("in town").facing;
    shines(&world, way, 0);
}

#[test]
fn the_lantern_is_off_at_the_wheel_and_back_on_getting_out() {
    for start in ["driving", "tractor"] {
        let mut world = world_at(start);
        night(&mut world);
        assert_eq!(draw_list(&world).tagged(LANTERN_TAG).count(), 0, "{start}: no lantern at the wheel");
        press(&mut world, B);
        assert!(!logger::truck::riding(&world), "{start}: out");
        let list = draw_list(&world);
        assert!(list.tagged(LANTERN_TAG).count() >= 1, "{start}: the lantern back on foot");
        assert_eq!(list.tagged(HEADLIGHT_TAG).count(), 0, "{start}: the headlights off with no one at the wheel");
    }
}

/// The logger standing a cell below the lamp post set down in `yard`, at
/// midnight.
fn under_the_lamp() -> (World, Vec2) {
    let mut world = world_at("yard");
    let lamp = (world.yard.placed.iter()).find(|decor| decor.good == Good::Lamp).expect("a lamp post in the yard").clone();
    let below = Cell::new(lamp.cell.col, lamp.cell.row + 1);
    walk_to(&mut world, below, &mut |_| {});
    night(&mut world);
    let (_, at) = decor::lamps(&world).into_iter().find(|(id, _)| *id == lamp.id).expect("lit");
    (world, at)
}

#[test]
fn under_a_lamp_post_no_pixel_is_lit_past_one_full_light() {
    let (world, lamp) = under_the_lamp();
    let tuning = &world.tuning.clock;
    let (ambient, max) = (tuning.night_ambient, tuning.light_max);
    let cap = [ambient.r, ambient.g, ambient.b].map(u32::from);
    let cap = [cap[0] + u32::from(max.r), cap[1] + u32::from(max.g), cap[2] + u32::from(max.b)];
    let layer = light_layer(&world);
    let lantern = world.player.feet() - vec2(0.0, clock::LANTERN_UP);
    let middle = (lamp + lantern) * 0.5;
    let (mut seen, mut both) = (0, 0);
    for y in (-48..=48).step_by(2) {
        for x in (-48..=48).step_by(2) {
            let at = (middle.x as i32 + x, middle.y as i32 + y);
            let Some((factor, tags)) = lit_at(&layer, at) else { continue };
            seen += 1;
            assert!((0..3).all(|c| factor[c] <= cap[c]), "{at:?} lit {factor:?} past the cap {cap:?} by {tags:?}");
            both += usize::from(tags.contains(&LANTERN_TAG) && tags.contains(&LAMP_LIGHT_TAG));
        }
    }
    assert!(seen > 1000, "the pixels round the lamp were read: {seen}");
    // The lamp lights its pool in full, and the lantern still lights the side
    // away from it.
    let (at_lamp, tags) = lit_at(&layer, pixel(lamp)).expect("the lamp on screen");
    assert_eq!(at_lamp[0], cap[0], "the lamp's middle full, at the cap's red: {tags:?}");
    let away = lantern + (lantern - lamp).normalized() * 24.0;
    let (_, tags) = lit_at(&layer, pixel(away)).expect("away on screen");
    assert!(tags.contains(&LANTERN_TAG), "the lantern lights the side away from the lamp: {tags:?}");
    assert!(both > 0, "the lantern still reaches into the lamp's pool where there is room");
}

#[test]
fn the_square_at_night_stays_under_the_cap_too() {
    let mut world = world_at("square");
    night(&mut world);
    let tuning = &world.tuning.clock;
    let (ambient, max) = (tuning.night_ambient, tuning.light_max);
    let cap = [u32::from(ambient.r) + u32::from(max.r), u32::from(ambient.g) + u32::from(max.g), u32::from(ambient.b) + u32::from(max.b)];
    assert!(draw_list(&world).tagged(STREET_LAMP_TAG).count() >= 4, "the square's lamps lit");
    let layer = light_layer(&world);
    let feet = world.player.feet();
    for y in (-56..=56).step_by(4) {
        for x in (-56..=56).step_by(4) {
            let at = (feet.x as i32 + x, feet.y as i32 + y);
            let Some((factor, tags)) = lit_at(&layer, at) else { continue };
            assert!((0..3).all(|c| factor[c] <= cap[c]), "{at:?} lit {factor:?} past the cap {cap:?} by {tags:?}");
        }
    }
}

/// Every pixel within `radius` of a light, as halves of a pixel from it.
fn deltas(radius: f32) -> Vec<(i64, i64)> {
    let reach = (2.0 * f64::from(radius)).powi(2).floor() as i64;
    let span = radius.ceil() as i64 + 1;
    let mut all = Vec::new();
    for y in -span..=span {
        for x in -span..=span {
            let (dx, dy) = (2 * x + 1, 2 * y + 1);
            if dx * dx + dy * dy <= reach {
                all.push((dx, dy));
            }
        }
    }
    all
}

#[test]
fn a_lights_sectors_hold_each_of_its_pixels_once() {
    let tuning = world_at("clearing").tuning.clock;
    let n = tuning.light_sectors;
    let radius = tuning.headlight_radius.max(tuning.lamp_radius).max(tuning.lantern_radius);
    let pixels = deltas(radius);
    // A light every way: each pixel in one sector, no more and no fewer.
    let round = lights::sectors(None, n);
    assert_eq!(round.len(), n as usize);
    for &(dx, dy) in &pixels {
        let held = round.iter().filter(|(way, half)| lights::holds(*way, *half, dx, dy)).count();
        assert_eq!(held, 1, "({dx}, {dy}) in {held} sectors of a round light");
    }
    // A beam, the headlights' each way and the train's lamp's: each pixel of
    // the beam in one of its sectors, and none outside it in any.
    let mut beams: Vec<(f32, f32)> = WAYS.iter().map(|way| (clock::angle(*way), tuning.headlight_spread)).collect();
    beams.extend([(clock::angle(Facing::Up), 0.45), (clock::angle(Facing::Down), 0.45)]);
    for (way, half) in beams {
        let parts = lights::sectors(Some((way, half)), n);
        assert!(parts.len() > 1, "a beam of {half} is cut");
        for &(dx, dy) in &pixels {
            let held = parts.iter().filter(|(part, part_half)| lights::holds(*part, *part_half, dx, dy)).count();
            assert!(held <= 1, "({dx}, {dy}) in {held} sectors of the beam {way}");
            if held == 0 && lights::holds(way, half, dx, dy) {
                // The beam's own edge may round a pixel either way; inside, none.
                let inner = lights::holds(way, half * 0.98, dx, dy);
                assert!(!inner, "({dx}, {dy}) inside the beam {way} in no sector");
            }
        }
    }
}

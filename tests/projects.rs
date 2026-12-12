//! The town's projects (D88): the stage posted on the notice board under "The
//! town" once the workshop is owned, taken one at a time; its parts brought
//! into the zone before its lot on foot, or off the bed of the truck parked at
//! its stop, a log of a length it does not want refused; the last part framing
//! it, paid and thanked for; standing the next morning, its benches solid; its
//! show night, the townsfolk at the show and its lanterns lit; and all of it
//! kept in a save.

mod common;

use common::{A, DOWN, draw_list, held, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::errand::{self, Dest, Stop};
use logger::folk::{self, BOX_COLUMNS, Say, Spot, Who};
use logger::hud::{hints, line};
use logger::menu::{self, Offer, Tab};
use logger::projects::{self, Project};
use logger::{Armful, Event, Facing, Good, Item, Piece, Species, Store, World};

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn pine(world: &mut World, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), species: Species::Pine, tree: 0, half_meters, crown: false }
}

/// Steps with nothing held until `done`, or panics after `limit`.
fn until(world: &mut World, limit: u32, done: impl Fn(&World, &[Event]) -> bool) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..limit {
        let events = held(world, Input::NONE, 1);
        let stop = done(world, &events);
        all.extend(events);
        if stop {
            return all;
        }
    }
    panic!("not done in {limit} steps: {all:?}");
}

/// The stage taken with every part in but one 3 m pine.
fn all_but_one(world: &mut World) {
    world.projects.taken = Some(Project::Stage);
    world.projects.logs.clear();
    for half_meters in [6, 6, 6, 6, 6, 6, 6, 4, 4, 4, 4, 4, 4] {
        let piece = pine(world, half_meters);
        world.projects.logs.push(piece);
    }
    world.projects.goods = vec![(Good::Bench, 2)];
}

#[test]
fn the_stage_is_posted_for_the_town_once_the_workshop_is_owned_and_taken_one_at_a_time() {
    let mut world = world_at("asks");
    assert!(!projects::posted(&world, Project::Stage), "not before the workshop");
    world.bought.push(Item::Workshop);
    assert!(projects::posted(&world, Project::Stage));
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| (menu.store, menu.tab)), Some((Store::Board, Tab::Asks)));
    // After the townsfolk's asks, the town's.
    let rows = menu::notices(&world);
    assert_eq!(rows.last(), Some(&menu::Notice::Project(Project::Stage)));
    while (world.menu.unwrap().row as usize) < rows.len() - 1 {
        press(&mut world, DOWN);
    }
    let shown = menu::lines(&world);
    let row = shown.iter().find(|line| line.contains("Stage")).expect("the stage's row");
    assert!(row.contains("Town") && row.contains("$500"), "{row}");
    assert_eq!(menu::about(&world), menu::wrap(Project::Stage.note(), menu::COLUMNS));
    assert!(menu::about(&world).len() <= menu::ABOUT_LINES, "{:?}", menu::about(&world));
    assert_eq!(menu::offer(&world), Offer::Take);
    assert_eq!(no_calls(press(&mut world, A)), [Event::ProjectTaken { project: Project::Stage }]);
    assert_eq!(world.projects.taken, Some(Project::Stage));
    assert_eq!(menu::offer(&world), Offer::Taken);
    let shown = menu::lines(&world);
    assert!(shown.iter().any(|line| line.contains("Stage") && line.contains("0/16")), "{shown:?}");
    // Taken, June says what it still wants first.
    assert_eq!(folk::lines(&world, Who::June)[0], Project::Stage.waiting());
}

#[test]
fn a_log_it_wants_carried_into_its_zone_goes_on_the_pile_and_one_it_does_not_is_refused() {
    let mut world = world_at("stage");
    assert!(projects::in_zone(&world));
    assert_eq!(bar(&world), "Z build stage 16 left");
    let id = world.carry.as_ref().unwrap().id;
    let events = no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::SiteGiven { project: Project::Stage, piece: Some(id), good: None, count: 1, left: 15 }]
    );
    assert_eq!(world.carry, None);
    assert_eq!(world.projects.logs.len(), 1);
    assert!(draw_list(&world).tagged(projects::PILE_TAG).next().is_some(), "the pile is drawn");
    // A 1 m pine is no part of the stage.
    world.carry = Some(pine(&mut world, 2));
    assert_eq!(bar(&world), "stage needs no 1 m");
    assert_eq!(no_calls(press(&mut world, A)), [Event::SiteRefused { project: Project::Stage }]);
    assert!(world.carry.is_some());
    // Nor are stools.
    world.carry = None;
    world.arms = Some(Armful { good: Good::Stool, count: 2 });
    assert_eq!(bar(&world), "stage needs none");
    // A bench is, and goes where it will stand.
    world.arms = Some(Armful { good: Good::Bench, count: 3 });
    let events = no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::SiteGiven { project: Project::Stage, piece: None, good: Some(Good::Bench), count: 2, left: 13 }]
    );
    assert_eq!(world.arms, Some(Armful { good: Good::Bench, count: 1 }));
    assert_eq!(projects::benches(&world).len(), 2);
    world.check_invariants().unwrap();
}

#[test]
fn the_truck_parked_at_its_stop_unloads_what_it_wants_onto_its_lot() {
    let mut world = World::new(1, priced("town_truck"));
    world.projects.taken = Some(Project::Stage);
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Drive));
    let row = Dest::all().iter().position(|&dest| dest == Dest::Stop(Stop::Stage)).unwrap();
    while (world.menu.unwrap().row as usize) < row {
        press(&mut world, DOWN);
    }
    assert!(menu::lines(&world).iter().any(|line| line.contains("The stage")));
    no_calls(press(&mut world, A));
    until(&mut world, 3000, |_, events| events.contains(&Event::Parked { stop: Stop::Stage }));
    // Out on the lot's side, south.
    let truck = errand::rect(&world).unwrap();
    assert!(world.player.body.rect().y >= truck.bottom());
    world.player.facing = Facing::Up;
    assert!(errand::at_hand(&world));
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Bed));
    let rows = menu::lines(&world);
    let bench = rows.iter().find(|line| line.contains("Bench")).expect("the bench's row");
    assert!(bench.contains("for the stage"), "{rows:?}");
    let fence = rows.iter().find(|line| line.contains("Fence posts")).expect("the posts' row");
    assert!(fence.contains("for Mabel"), "{rows:?}");
    // On the bench's row, `a` unloads it onto the lot.
    while !menu::lines(&world)[2 + world.menu.unwrap().row as usize].contains("Bench") {
        press(&mut world, DOWN);
    }
    assert_eq!(menu::offer(&world), Offer::Deliver);
    let events = no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::SiteGiven { project: Project::Stage, piece: None, good: Some(Good::Bench), count: 1, left: 15 }]
    );
    assert_eq!(world.projects.goods, [(Good::Bench, 1)]);
    assert!(world.truck.as_ref().unwrap().goods.iter().all(|load| load.good != Good::Bench));
    world.check_invariants().unwrap();
}

#[test]
fn the_last_part_frames_it_paid_for_and_by_morning_it_stands_its_benches_solid() {
    let mut world = world_at("stage");
    all_but_one(&mut world);
    let money = world.money;
    let id = world.carry.as_ref().unwrap().id;
    let events = no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [
            Event::SiteGiven { project: Project::Stage, piece: Some(id), good: None, count: 1, left: 0 },
            Event::ProjectFramed { project: Project::Stage, pay: 500, money: money + 500 },
        ]
    );
    assert_eq!(world.money, money + 500);
    assert_eq!(world.projects.taken, None);
    assert_eq!(world.projects.framed, Some(Project::Stage));
    assert!(world.projects.logs.is_empty() && world.projects.goods.is_empty());
    assert_eq!(world.town.talk.map(|talk| (talk.who, talk.say)), Some((Who::June, Say::Framed(Project::Stage))));
    assert_eq!(projects::frame(&world, Project::Stage), projects::FRAME_FRAME);
    assert!(!projects::posted(&world, Project::Stage), "framed, it is off the board");
    world.check_invariants().unwrap();
    // The next morning it stands, slept or not.
    press(&mut world, A);
    let day = world.clock.day;
    let left = world.tuning.clock.length() - world.clock.tick;
    let events = held(&mut world, Input::NONE, left + 1);
    assert!(events.contains(&Event::ProjectStood { project: Project::Stage }), "{events:?}");
    assert_eq!(projects::stood(&world, Project::Stage), Some(day + 1));
    assert_eq!(projects::frame(&world, Project::Stage), projects::STANDING_FRAME);
    for cell in world.town.map.spawns_of(projects::BENCH) {
        assert!(world.town.map.is_solid(cell), "bench cell {cell:?}");
    }
    assert!(folk::lines(&world, Who::June).contains(&Project::Stage.remembered()));
    world.check_invariants().unwrap();
}

#[test]
fn on_show_night_the_townsfolk_are_at_the_stage_at_dusk_and_its_lanterns_lit() {
    let mut world = world_at("stage_built");
    assert!(projects::show_night(&world));
    for (who, spot) in [
        (Who::June, Spot::Stage),
        (Who::Mabel, Spot::StageSeat(0)),
        (Who::Otto, Spot::StageSeat(1)),
        (Who::Hank, Spot::Audience(0)),
        (Who::Rosa, Spot::Audience(1)),
    ] {
        let folk = &world.town.folk[who as usize];
        assert_eq!(folk.goal, spot, "{who:?}");
        assert!(folk.arrived(), "{who:?} at the show");
    }
    assert!(world.town.folk[Who::Mabel as usize].sitting());
    assert_eq!(folk::lines(&world, Who::June)[0], projects::show_line(Who::June));
    // By day its lanterns are dark; at nightfall they are lit, and the show
    // ends.
    assert_eq!(draw_list(&world).tagged(projects::LANTERN_TAG).count(), 0);
    let night = world.tuning.clock.bounds()[1];
    let steps = night + 60 - world.clock.tick;
    held(&mut world, Input::NONE, steps);
    assert_eq!(draw_list(&world).tagged(projects::LANTERN_TAG).count(), 2);
    let steps = (projects::SHOW_UNTIL as u32 + 60) * 60 - world.clock.tick;
    held(&mut world, Input::NONE, steps);
    assert!(world.town.folk.iter().all(|folk| folk.inside), "home after the show");
    // Not tomorrow; a week on.
    let mut next = world.clone();
    next.clock.day += 1;
    assert!(!projects::show_night(&next));
    next.clock.day += 6;
    assert!(projects::show_night(&next));
    // With the market back, three days after each market day.
    let mut market = world.clone();
    market.quests.done.push(logger::quests::Quest::Market);
    market.quests.market_from = market.clock.day + 1;
    let on = |day: u32| {
        let mut on = market.clone();
        on.clock.day = day;
        projects::show_night(&on)
    };
    let shows: Vec<u32> = (market.clock.day..market.clock.day + 15).filter(|&day| on(day)).collect();
    let from = market.quests.market_from;
    assert_eq!(shows, [from + 3, from + 10]);
}

#[test]
fn every_line_of_the_projects_fits_the_talk_box() {
    let texts = Project::ALL.into_iter().flat_map(|project| [project.waiting(), project.thanks(), project.remembered()]);
    for text in texts.chain(Who::ALL.into_iter().map(projects::show_line)) {
        let lines = folk::wrap(text, BOX_COLUMNS);
        assert!(lines.len() <= 2 && lines.iter().all(|l| l.len() <= BOX_COLUMNS), "{text}");
    }
}

#[test]
fn what_is_taken_brought_and_standing_is_kept_in_a_save() {
    let mut world = world_at("stage");
    press(&mut world, A);
    world.projects.goods.push((Good::Bench, 1));
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, common::tuning_at("stage"), &save).unwrap();
    assert_eq!(loaded.projects, world.projects);
    let mut built = world_at("stage_built");
    built.clock.day += 1;
    let save = built.save().expect("the game saves");
    let loaded = World::load(1, common::tuning_at("stage_built"), &save).unwrap();
    assert_eq!(loaded.projects, built.projects);
    for cell in loaded.town.map.spawns_of(projects::BENCH) {
        assert!(loaded.town.map.is_solid(cell), "bench cell {cell:?} after a load");
    }
}

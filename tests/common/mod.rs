//! What the game's tests share: worlds at a start, runs of a script with the
//! per-step checks, and the frame's draw list.

#![allow(dead_code)]

use engine::prelude::*;
use logger::{Tuning, World};

/// The tuning with the start `start`.
pub fn tuning_at(start: &str) -> Tuning {
    Tuning {
        start: start.to_string(),
        ..Tuning::default()
    }
}

/// The world at `start`, frame 0.
pub fn world_at(start: &str) -> World {
    World::new(1, tuning_at(start))
}

pub fn run(start: &str, script: &str) -> Run<World> {
    let script = Script::parse_inline(script).expect("a valid inline script");
    Run::new(1, tuning_at(start), script)
}

/// The world at the end of `script` from `start`, every step checked against the
/// invariants.
pub fn after(start: &str, script: &str) -> World {
    let run = run(start, script);
    let mut runner = run.runner();
    if let Err(problem) = runner.state().check_invariants() {
        panic!("frame 0 of `{start}`: {problem}");
    }
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = runner.state().check_invariants() {
            panic!("frame {} of `{script}` from `{start}`: {problem}", runner.frame());
        }
    }
    runner.into_state()
}

/// `world` after `steps` steps holding `input`, every step checked.
pub fn hold(world: &mut World, input: Input, steps: u32) {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
}

pub fn draw_list(world: &World) -> DrawList {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list
}

/// The index in the draw list of the first command tagged `kind:id`.
pub fn index_of(list: &DrawList, kind: &str, id: u32) -> usize {
    (list.commands().iter())
        .position(|command| command.tag.is_some_and(|tag| tag.kind == kind && tag.id == id))
        .unwrap_or_else(|| panic!("no command tagged {kind}:{id}"))
}

/// The body's top-left.
pub fn body_at(world: &World) -> (i32, i32) {
    (world.player.body.x, world.player.body.y)
}

pub const UP: Input = Input {
    up: true,
    ..Input::NONE
};
pub const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};
pub const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};
pub const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};
pub const A: Input = Input {
    a: true,
    ..Input::NONE
};
pub const B: Input = Input {
    b: true,
    ..Input::NONE
};

/// `world` after `steps` steps holding `input`, every step checked, with the
/// events of those steps.
pub fn held(world: &mut World, input: Input, steps: u32) -> Vec<logger::Event> {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
    events
}

/// A press of `input` for one step, then a step of nothing, with their events.
pub fn press(world: &mut World, input: Input) -> Vec<logger::Event> {
    let mut events = held(world, input, 1);
    events.extend(held(world, Input::NONE, 1));
    events
}

/// The tuning at `start` with the prices and rates the menu's tests count in:
/// $10 a meter of pine on an order and $2 as scrap, a cow at $500, and a bigger
/// warehouse, 12 pieces to 18, at $150.
pub fn priced(start: &str) -> Tuning {
    let mut tuning = tuning_at(start);
    tuning.orders.pine_pay_per_m = 10;
    tuning.orders.pine_scrap_per_m = 2;
    tuning.shop.cow_price = 500;
    tuning.shop.capacity_price = 150;
    tuning.shop.capacity_add = 6;
    tuning.warehouse.capacity = 12;
    tuning
}

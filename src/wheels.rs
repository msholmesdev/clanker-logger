//! The vehicles' wheels turning as they roll (D82): the truck's, its small
//! trailer's, the tractor's and the log trailer's bunks'. Each view of each
//! has sprites of only the pixels that move, drawn over its body with the
//! body's origin: from the side a hub's dot or a spoke round the wheel, from
//! the front, behind or above the treads' lugs running along the tire. The
//! frame is picked by how far the vehicle stands along the way it rolls, so a
//! wheel turns only as it moves, at the speed it moves, and nothing is kept.

use engine::prelude::*;

use crate::Facing;

/// The tag of a vehicle's wheels, by the vehicle's id below.
pub const WHEELS_TAG: &str = "wheels";

/// The vehicles' ids under `WHEELS_TAG`.
pub const TRUCK: u32 = 0;
pub const TRUCK_TRAILER: u32 = 1;
pub const TRACTOR: u32 = 2;
pub const BUNK_FRONT: u32 = 3;
pub const BUNK_REAR: u32 = 4;

/// A sprite of turning wheels: its name, its frames, and the pixels rolled
/// from one frame to the next. Two a frame for the treads and the small
/// wheels, so the truck at 2 pixels a step turns one frame a step, never
/// seeming to turn back; three for the tractor's big wheel, whose spoke turns
/// an eighth of a round a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spin {
    pub sprite: &'static str,
    pub frames: u32,
    pub step: i32,
}

/// The frame of `spin` with the vehicle `along` pixels along the way it rolls.
pub fn frame(spin: &Spin, along: i32) -> u32 {
    along.div_euclid(spin.step).rem_euclid(spin.frames as i32) as u32
}

/// How far a body at `middle` facing `facing` stands along the way it rolls,
/// as its wheels' sprites count it: from the side, x, or for a body flipped
/// to face left its mirror, so the wheel turns the other way on screen; from
/// the front or behind, y, whose treads run down the tire as it comes on and
/// up it as it goes away.
pub fn along(middle: Vec2, facing: Facing) -> i32 {
    let (x, y) = (middle.x.round() as i32, middle.y.round() as i32);
    match facing {
        Facing::Right => x,
        Facing::Left => -x,
        Facing::Down | Facing::Up => y,
    }
}

/// The truck's wheels facing `facing`.
pub fn truck(facing: Facing) -> &'static [Spin] {
    match facing {
        Facing::Left | Facing::Right => &[Spin { sprite: "truck_side_wheels", frames: 6, step: 2 }],
        Facing::Down => &[Spin { sprite: "truck_front_wheels", frames: 3, step: 2 }],
        Facing::Up => &[Spin { sprite: "truck_back_wheels", frames: 3, step: 2 }],
    }
}

/// The truck's small trailer's wheels facing `facing` (D67).
pub fn truck_trailer(facing: Facing) -> &'static [Spin] {
    match facing {
        Facing::Left | Facing::Right => &[Spin { sprite: "truck_trailer_side_wheels", frames: 6, step: 2 }],
        Facing::Down => &[Spin { sprite: "truck_trailer_front_wheels", frames: 3, step: 2 }],
        Facing::Up => &[Spin { sprite: "truck_trailer_back_wheels", frames: 3, step: 2 }],
    }
}

/// The tractor's wheels facing `facing` (D56).
pub fn tractor(facing: Facing) -> &'static [Spin] {
    match facing {
        Facing::Left | Facing::Right => &[
            Spin { sprite: "tractor_side_rear_wheel", frames: 4, step: 3 },
            Spin { sprite: "tractor_side_front_wheel", frames: 6, step: 2 },
        ],
        Facing::Down => &[Spin { sprite: "tractor_front_wheels", frames: 3, step: 2 }],
        Facing::Up => &[Spin { sprite: "tractor_back_wheels", frames: 3, step: 2 }],
    }
}

/// The wheels of a body at `middle` facing `facing`, with `spins` its view's
/// sprites, flipped as the body is to face left, tagged `id`.
pub fn draw(spins: &[Spin], middle: Vec2, facing: Facing, id: u32, d: &mut DrawList) {
    let along = along(middle, facing);
    for spin in spins {
        d.sprite(spin.sprite, middle)
            .frame(frame(spin, along))
            .flip_x(facing == Facing::Left)
            .tag(WHEELS_TAG, id);
    }
}

/// A log trailer's bunk's wheels (D58), from above, at `middle` running
/// `facing`: the lugs move along x or along y, the way it runs, as the bunk
/// does, whichever way it faces.
pub fn draw_bunk(middle: Vec2, facing: Facing, id: u32, d: &mut DrawList) {
    let spin = Spin { sprite: "bunk_wheels", frames: 3, step: 2 };
    let (along, first) = if facing.is_across() {
        (middle.x.round() as i32, 0)
    } else {
        (middle.y.round() as i32, 3)
    };
    d.sprite(spin.sprite, middle)
        .frame(first + frame(&spin, along))
        .tag(WHEELS_TAG, id);
}

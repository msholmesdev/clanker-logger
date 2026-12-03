//! The tractor's attachments (D56, D60): the grapple and the processor sold at
//! the garage once the tractor is owned and kept in the barn; `a` on the
//! barn's apron putting on the next one owned, refused while one holds logs;
//! the grapple taking any log in its jaws, whole trunks too, and letting it go
//! into stock, onto the truck's bed or down on the ground where its ghost
//! shows; the processor opening cut mode from the seat and cutting at the mark
//! in a quarter second; each drawn; a save keeping what is on and what the
//! grapple holds; and the plan's check.

mod common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, draw_list, held, index_of, press};
use engine::prelude::*;
use logger::grapple::{self, GHOST_TAG, HELD_TAG, Offer};
use logger::hud::{hints, line};
use logger::tractor::{self, TRACTOR_TAG};
use logger::{
    Attachment, Event, Facing, Item, Piece, Species, Store, Tuning, World, barn, bucking, processor, save, shop,
    warehouse,
};

/// The tuning at `start` with the prices these tests count in: the tractor's
/// as `tests/tractor.rs` has them, the trailer at $1,000, the grapple at
/// $1,500, the processor at $2,000 and its cut in 15 steps, and the barn's 8
/// pieces, so `barn_ready` fits the stock.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::priced(start);
    tuning.shop.tractor_price = 3000;
    tuning.shop.trailer_price = 1000;
    tuning.shop.grapple_price = 1500;
    tuning.shop.processor_price = 2000;
    tuning.tractor.speed = 60.0;
    tuning.tractor.grip_steps = 30;
    tuning.tractor.saw_steps = 15;
    tuning.truck.capacity = 6;
    tuning.truck.bed_half_meters = 12;
    tuning.trailer.gap = 20;
    tuning.trailer.span = 28;
    tuning.trailer.capacity = 3;
    tuning
}

/// The world at `start`, with no train for a long while.
fn world_at(start: &str) -> World {
    let mut world = World::new(1, tuning(start));
    world.rail.until = 1_000_000;
    world.check_invariants().unwrap();
    world
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn the_tractor(world: &World) -> &logger::Tractor {
    world.tractor.as_ref().expect("a tractor")
}

/// A piece of pine `half_meters` long with a fresh id, a whole trunk with its
/// crown when `crown`.
fn log(world: &mut World, half_meters: u32, crown: bool) -> Piece {
    Piece {
        id: world.ids.next_id(),
        species: Species::Pine,
        tree: 0,
        half_meters,
        crown,
    }
}

/// The tractor, driven, standing at `at` facing `facing`.
fn stand(world: &mut World, at: (i32, i32), facing: Facing) {
    let tractor = world.tractor.as_mut().expect("a tractor");
    (tractor.at, tractor.facing) = (at, facing);
    logger::truck::seat_at(&mut world.player, at, facing);
    world.check_invariants().unwrap();
}

/// The grapple holding `piece`, as if it had just taken it.
fn hold_in_jaws(world: &mut World, piece: Piece) {
    world.tractor.as_mut().unwrap().jaws = Some(piece);
    world.check_invariants().unwrap();
}

#[test]
fn the_garage_sells_the_grapple_and_the_processor_once_the_tractor_is_owned() {
    let mut world = common::at_door(tuning("town"), Store::Garage);
    world.bought.push(Item::Barn);
    barn::raise(&mut world);
    world.barn = Some(logger::Barn { built: true });
    assert_eq!(shop::for_sale(&world, Store::Garage), [Item::Truck, Item::Tractor]);
    world.bought.push(Item::Tractor);
    assert_eq!(
        shop::for_sale(&world, Store::Garage),
        [Item::Truck, Item::Tractor, Item::Trailer, Item::Grapple, Item::Processor]
    );
    world.money = 3500;
    press(&mut world, A);
    for _ in 0..3 {
        press(&mut world, DOWN);
    }
    assert_eq!(logger::menu::about(&world).join(" "), "Carries any log in its jaws, to stock, the truck or the ground.");
    assert_eq!(press(&mut world, A), [Event::Bought { item: Item::Grapple, price: 1500, money: 2000 }]);
    press(&mut world, DOWN);
    assert_eq!(logger::menu::about(&world).join(" "), "Cuts a log at the mark you slide, in a moment.");
    assert_eq!(press(&mut world, A), [Event::Bought { item: Item::Processor, price: 2000, money: 0 }]);
    // Kept in the barn: nothing waits at the road's end.
    assert!(world.tractor.is_none() || the_tractor(&world).attachment == Attachment::Head);
}

#[test]
fn on_the_apron_a_puts_on_the_next_attachment_owned_in_turn() {
    let mut world = world_at("barn");
    tractor::board(&mut world, &mut Vec::new());
    // With only the head, there is nothing to swap.
    assert!(!tractor::at_barn(&world));
    assert_eq!(bar(&world), "X get out");

    // The trailer is not owned: the head goes to the grapple, then the
    // processor, then back.
    world.bought.extend([Item::Grapple, Item::Processor]);
    assert!(tractor::at_barn(&world));
    assert_eq!(bar(&world), "Z grapple on  X get out");
    let order = [Attachment::Grapple, Attachment::Processor, Attachment::Head];
    for attachment in order {
        assert_eq!(common::no_calls(press(&mut world, A)), [Event::Attached { attachment }]);
        assert_eq!(the_tractor(&world).attachment, attachment);
        assert!(world.trailer.is_none());
    }

    // Owned, the trailer comes between the head and the grapple, hitched as
    // it goes on and left in the barn as it comes off.
    world.bought.insert(world.bought.len() - 2, Item::Trailer);
    assert_eq!(bar(&world), "Z trailer on  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Attached { attachment: Attachment::Trailer }]);
    assert!(world.trailer.is_some());
    assert_eq!(bar(&world), "Z grapple on  X get out");
    press(&mut world, A);
    assert!(world.trailer.is_none());

    // A log in the grapple's jaws keeps it on.
    let piece = log(&mut world, 6, false);
    hold_in_jaws(&mut world, piece);
    assert!(bar(&world).starts_with("let go to swap"), "{}", bar(&world));
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::SwapRefused { logs: 1 }]);
    assert_eq!(the_tractor(&world).attachment, Attachment::Grapple);

    // Each is drawn on the tractor.
    for (attachment, side) in [
        (Attachment::Head, "tractor_side"),
        (Attachment::Trailer, "tractor_side_bare"),
        (Attachment::Grapple, "tractor_side_grapple"),
        (Attachment::Processor, "tractor_side_processor"),
    ] {
        assert_eq!(tractor::sprite(Facing::Left, attachment), side);
    }
    assert_eq!(tractor::sprite(Facing::Down, Attachment::Processor), "tractor_front_processor");
    assert_eq!(tractor::sprite(Facing::Up, Attachment::Grapple), "tractor_back_grapple");
}

#[test]
fn the_grapple_takes_a_whole_trunk_and_sets_it_down_where_its_ghost_shows() {
    let mut world = world_at("grapple");
    let index = grapple::target(&world).expect("the trunk in the grapple's reach");
    let whole = world.trunks[index].clone();
    assert!(whole.crown && whole.offset == 0, "a whole trunk, too heavy to lift by hand");
    assert_eq!(grapple::offer(&world), Some(Offer::Grip(index)));
    assert_eq!(bar(&world), "Z grip  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Grappled { piece: whole.id }]);
    assert!(!world.trunks.iter().any(|trunk| trunk.id == whole.id));
    assert_eq!(grapple::held(&world), Some(&Piece::of(&whole)));

    // Driven with it held out front, it collides with nothing: back up the
    // yard, then a turn and the ghost in front.
    held(&mut world, UP, 20);
    held(&mut world, RIGHT, 30);
    let spot = grapple::drop_spot(&world).expect("a spot to set it down");
    let tractor = the_tractor(&world);
    assert_eq!(spot.toward, Facing::Right);
    assert_eq!(Some(spot.base), world.map.cell_at(tractor::nose(tractor)));
    assert!(!spot.rect(&world.map).overlaps(tractor.rect()), "it lies ahead of the tractor");
    assert_eq!(bar(&world), "Z set down  X get out");
    let list = draw_list(&world);
    assert!(index_of(&list, TRACTOR_TAG, 0) < index_of(&list, HELD_TAG, whole.id), "the log over the tractor");
    assert!(index_of(&list, GHOST_TAG, whole.id) < index_of(&list, TRACTOR_TAG, 0), "the ghost on the ground");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::PutDown { trunk: whole.id }]);
    assert_eq!(world.trunks.last(), Some(&Piece::of(&whole).lying(spot.base, Facing::Right)));
    assert!(grapple::held(&world).is_none());

    // Taken again, it cannot go down where a log lies.
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Grappled { piece: whole.id }]);
    let other = log(&mut world, 6, false);
    let base = grapple::drop_spot(&world).unwrap().base;
    world.trunks.push(other.lying(base, Facing::Right));
    assert_eq!(bar(&world), "no room to set down  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::PutDownRefused { trunk: whole.id }]);
    assert!(grapple::held(&world).is_some());
}

#[test]
fn the_grapple_puts_a_log_into_stock_in_the_drop_zone() {
    let mut world = world_at("grapple");
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    stand(&mut world, (zone.x as i32, zone.y as i32), Facing::Down);
    let whole = log(&mut world, 22, true);
    hold_in_jaws(&mut world, whole.clone());
    world.stock.clear();
    assert_eq!(grapple::offer(&world), Some(Offer::Stock));
    assert_eq!(bar(&world), "Z deliver 0/12  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Delivered { piece: whole.id, stock: 1 }]);
    assert_eq!(world.stock, [whole]);
    // A full stock refuses.
    let piece = log(&mut world, 6, false);
    hold_in_jaws(&mut world, piece.clone());
    while world.stock.len() < 12 {
        let filler = log(&mut world, 2, false);
        world.stock.push(filler);
    }
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::StockFull { piece: piece.id }]);
    assert_eq!(grapple::held(&world), Some(&piece));
}

#[test]
fn the_grapple_loads_the_truck_with_pieces_no_longer_than_its_bed() {
    let mut world = world_at("grapple");
    world.bought.push(Item::Truck);
    // The truck parked just in front of the tractor.
    let tractor = the_tractor(&world).clone();
    let reach = grapple::reach(&tractor);
    let mut truck = logger::Truck::standing_at((reach.center().x as i32, reach.bottom() as i32 + 2));
    truck.facing = Facing::Right;
    world.truck = Some(truck);
    world.trunks.clear();
    world.check_invariants().unwrap();
    assert!(grapple::truck_at(&world));
    // A whole trunk is too long for the bed.
    let whole = log(&mut world, 22, true);
    hold_in_jaws(&mut world, whole.clone());
    assert_eq!(bar(&world), "too long for truck  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::BedTooShort { piece: whole.id, half_meters: 22 }]);
    // A 6 m piece, too heavy to lift by hand, goes on.
    let piece = log(&mut world, 12, false);
    hold_in_jaws(&mut world, piece.clone());
    assert_eq!(bar(&world), "Z load truck 0/6  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::TruckLoaded { piece: piece.id, load: 1 }]);
    assert_eq!(world.truck.as_ref().unwrap().load, [piece]);
    // A full bed refuses.
    for _ in 0..5 {
        let filler = log(&mut world, 4, false);
        world.truck.as_mut().unwrap().load.push(filler);
    }
    let last = log(&mut world, 4, false);
    hold_in_jaws(&mut world, last.clone());
    assert_eq!(bar(&world), "truck full 6/6  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::TruckFull { piece: last.id }]);
}

#[test]
fn the_processor_cuts_at_the_mark_in_a_quarter_second_from_the_seat() {
    let mut world = world_at("processor");
    let (index, mark) = processor::at_hand(&world).expect("the trunk in the processor's reach");
    let trunk = world.trunks[index].clone();
    assert_eq!(bar(&world), "Z process  X get out");
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    let cut = world.cut.expect("cut mode open from the seat");
    assert_eq!((cut.line, cut.mark), (trunk.line(), mark));
    assert!(tractor::driving(&world));
    assert_eq!(bar(&world), "hold Z cut  <> move mark  X done");
    let at = the_tractor(&world).at;

    // Two places east, the tractor still: the mark moves and it does not.
    held(&mut world, RIGHT, 1);
    held(&mut world, Input::NONE, 1);
    held(&mut world, RIGHT, 1);
    held(&mut world, Input::NONE, 1);
    assert_eq!(world.cut.unwrap().mark, mark + 2);
    assert_eq!(the_tractor(&world).at, at);

    // Let go short of the quarter second, nothing is cut, and it starts again.
    let events = common::no_calls(held(&mut world, A, 10));
    assert_eq!(events, [Event::Sawing { trunk: trunk.id }]);
    held(&mut world, Input::NONE, 1);
    assert_eq!(the_tractor(&world).saw, 0);
    let events = common::no_calls(held(&mut world, A, 14));
    assert_eq!(events, [Event::Sawing { trunk: trunk.id }]);
    let events = common::no_calls(held(&mut world, A, 1));
    let tip = world.trunks.iter().find(|piece| piece.line() == trunk.line() && piece.offset == mark + 2).unwrap().id;
    let (near, far) = ((mark + 2) as f32 / 2.0, (trunk.half_meters - mark - 2) as f32 / 2.0);
    assert_eq!(events, [Event::Bucked { trunk: trunk.id, into: [trunk.id, tip], meters: [near, far] }]);
    // On the cut, held on, it cuts nothing more.
    assert!(common::no_calls(held(&mut world, A, 30)).is_empty());
    assert!(bucking::piece_at(&world.trunks, trunk.line(), mark + 2).is_none());

    // `b` closes it, the logger still in the seat, and `b` again gets out.
    held(&mut world, Input::NONE, 1);
    press(&mut world, B);
    assert!(world.cut.is_none() && tractor::driving(&world));
    assert_eq!(common::no_calls(press(&mut world, B)), [Event::GotOut]);

    // The lengths are drawn on the side away from the tractor.
    let mut world = world_at("processor");
    press(&mut world, A);
    assert_eq!(the_tractor(&world).facing, Facing::Down);
    let list = draw_list(&world);
    let label = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == bucking::CUT_TAG))
        .find_map(|command| match &command.op {
            Op::Text { pos, .. } => Some(*pos),
            _ => None,
        })
        .expect("the lengths");
    let log = world.trunks.last().unwrap().rect(&world.map);
    assert!(label.y > log.bottom(), "the lengths at {label:?}, below the log {log:?}, the tractor above it");
}

#[test]
fn the_processor_does_not_fell_and_the_grapple_lifts_nothing_standing() {
    let mut world = world_at("tractor");
    // Facing a tree with the head, it fells; with the others, nothing.
    world.bought.extend([Item::Grapple, Item::Processor]);
    for attachment in [Attachment::Grapple, Attachment::Processor] {
        tractor::put_on(&mut world, attachment);
        assert!(tractor::target(&world).is_none());
        assert!(logger::felling::ghost(&world).is_none());
        let trees = world.trees.len();
        held(&mut world, A, 60);
        assert_eq!(world.trees.len(), trees, "the {attachment:?} fells nothing");
    }
}

#[test]
fn a_save_keeps_the_attachment_on_and_the_grapples_log() {
    let mut world = world_at("grapple");
    press(&mut world, A);
    let piece = grapple::held(&world).cloned().expect("the trunk in the jaws");
    let kept = save::kept(&world);
    assert_eq!((kept.attachment, kept.jaws.clone(), kept.trailer.clone()), (Attachment::Grapple, Some(piece.clone()), None));
    let loaded = World::load(7, tuning("clearing"), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().unwrap();
    let tractor = loaded.tractor.as_ref().unwrap();
    assert_eq!((tractor.at, tractor.attachment), (barn::apron(&loaded), Attachment::Grapple));
    assert_eq!(tractor.jaws, Some(piece));

    let world = world_at("processor");
    let loaded = World::load(7, tuning("clearing"), &Save::of(&save::kept(&world))).unwrap();
    assert_eq!(loaded.tractor.as_ref().unwrap().attachment, Attachment::Processor);
    // An older save, with no attachment kept, has the head on.
    let mut kept = save::kept(&world);
    kept.attachment = Attachment::default();
    let loaded = World::load(7, tuning("clearing"), &Save::of(&kept)).unwrap();
    assert_eq!(loaded.tractor.as_ref().unwrap().attachment, Attachment::Head);
}

/// Drives the tractor toward `to`, the arrows on one axis at a time and the
/// other when it is held up, until its middle is within `near` of it.
fn drive_to(world: &mut World, to: (i32, i32), near: i32) {
    let mut across = true;
    let (mut still, mut boxed) = (0, 0);
    for _ in 0..3000 {
        let at = the_tractor(world).at;
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        if dx.abs() <= near && dy.abs() <= near {
            return;
        }
        if (across && dx.abs() <= near) || (!across && dy.abs() <= near) {
            across = !across;
        }
        let input = match (across, dx > 0, dy > 0) {
            (true, true, _) => RIGHT,
            (true, false, _) => LEFT,
            (false, _, true) => DOWN,
            (false, _, false) => UP,
        };
        held(world, input, 1);
        if the_tractor(world).at == at {
            still += 1;
            if still > 4 {
                across = !across;
                still = 0;
                boxed += 1;
            }
        } else {
            boxed = 0;
        }
        // Held up both ways, it steps aside and tries again.
        if boxed >= 2 {
            held(world, if across { DOWN } else { LEFT }, 16);
            boxed = 0;
        }
    }
    panic!("never got near {to:?}: at {:?}", the_tractor(world).at);
}

/// Drives to the barn's apron and presses `a` until `attachment` is on.
fn swap_to(world: &mut World, attachment: Attachment) {
    drive_to(world, barn::apron(world), 0);
    for _ in 0..4 {
        if the_tractor(world).attachment == attachment {
            return;
        }
        let events = common::no_calls(press(world, A));
        assert!(matches!(events.as_slice(), [Event::Attached { .. }]), "{events:?}");
    }
    assert_eq!(the_tractor(world).attachment, attachment);
}

#[test]
fn the_plans_check_grapple_and_processor_bought_a_trunk_carried_cut_and_its_pieces_delivered() {
    // The grapple and the processor bought, kept in the barn.
    let mut world = world_at("grapple");
    let index = world.trunks.len() - 1;
    let whole = world.trunks[index].clone();
    let beside = the_tractor(&world).at;
    tractor::put_on(&mut world, Attachment::Head);
    world.bought.retain(|&item| item != Item::Grapple);
    world.money = 3500;
    assert!(shop::buy(&mut world, Item::Grapple, &mut Vec::new()));
    assert!(shop::buy(&mut world, Item::Processor, &mut Vec::new()));

    // The grapple on at the barn, the whole trunk taken in its jaws and set
    // down in the yard.
    swap_to(&mut world, Attachment::Grapple);
    drive_to(&mut world, beside, 0);
    held(&mut world, DOWN, 1);
    assert_eq!(grapple::offer(&world).map(|offer| matches!(offer, Offer::Grip(_))), Some(true));
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Grappled { piece: whole.id }]);
    let open = [(beside.0, beside.1 - 24), (beside.0 + 30, beside.1 - 24), (beside.0 - 30, beside.1 - 24)]
        .into_iter()
        .find(|&at| {
            drive_to(&mut world, at, 2);
            held(&mut world, RIGHT, 1);
            grapple::drop_spot(&world).is_some_and(|spot| logger::haul::put_blocker(&world, &spot).is_none())
        });
    assert!(open.is_some(), "somewhere in the yard to set it down");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::PutDown { trunk: whole.id }], "{}", bar(&world));
    let laid = world.trunks.last().unwrap().clone();

    // Back with the processor, it is cut at 3 m and again at 6 m from its
    // butt, the lengths an order asks for.
    let near = the_tractor(&world).at;
    swap_to(&mut world, Attachment::Processor);
    drive_to(&mut world, (near.0 - 20, near.1), 0);
    held(&mut world, RIGHT, 20);
    assert!(processor::at_hand(&world).is_some(), "the trunk in front: {}", bar(&world));
    press(&mut world, A);
    let mut cuts = 0;
    for target in [6, 12] {
        let mark = world.cut.unwrap().mark;
        let way = if target > mark { RIGHT } else { LEFT };
        for _ in 0..mark.abs_diff(target) {
            held(&mut world, way, 1);
            held(&mut world, Input::NONE, 1);
        }
        assert_eq!(world.cut.unwrap().mark, target);
        let events = common::no_calls(held(&mut world, A, 15));
        cuts += events.iter().filter(|event| matches!(event, Event::Bucked { .. })).count();
        held(&mut world, Input::NONE, 1);
    }
    assert_eq!(cuts, 2);
    let pieces: Vec<u32> = bucking::line(&world.trunks, laid.line()).iter().map(|&i| world.trunks[i].half_meters).collect();
    assert_eq!(pieces, [6, 6, laid.half_meters - 12]);
    press(&mut world, B);

    // The grapple again: the 3 m butt piece into stock at the door.
    swap_to(&mut world, Attachment::Grapple);
    drive_to(&mut world, (near.0 - 20, near.1), 0);
    held(&mut world, RIGHT, 20);
    assert_eq!(grapple::offer(&world).map(|offer| matches!(offer, Offer::Grip(_))), Some(true));
    press(&mut world, A);
    let piece = grapple::held(&world).cloned().unwrap();
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    drive_to(&mut world, (zone.x as i32, zone.y as i32), 4);
    let before = world.stock.len() as u32;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Delivered { piece: piece.id, stock: before + 1 }]);

    // A load finds the grapple on at the barn.
    let loaded = World::load(1, tuning("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert_eq!(loaded.tractor.as_ref().unwrap().attachment, Attachment::Grapple);
}

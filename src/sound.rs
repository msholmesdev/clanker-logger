//! The sound each event plays (D30), by its name in `assets/sounds.toml`. The
//! game holds no samples: `play` plays the sound the moment the step runs, and
//! `sim` writes its name beside the event.

use crate::{Clock, Event, Tool, trees};

/// The cow's moos (D35), three recordings of one cow: `LeadTaken`'s `moo` names
/// one, from 1.
pub const MOOS: [&str; 3] = ["moo_1", "moo_2", "moo_3"];

/// The moo the cow gives at this step of the day, from 1: one of `MOOS` by a
/// hash of the day and its step, so it changes from one taking of the lead to
/// the next as if at random, the same every run, and drawn from no `Rng`, so
/// the orders' draws are left alone. Each play of it differs a little more by
/// its `vary`. The same moo twice running is one time in three.
pub fn moo(clock: &Clock) -> u32 {
    1 + trees::hash(clock.day, clock.tick) % MOOS.len() as u32
}

/// The sound `event` plays, or None for an event that is heard as another's:
/// the train leaving, and the order rotated off the board and a sapling grown
/// into a pine in the night, under the morning's chime; and an animal startled,
/// which is silent for now (D36).
pub fn of(event: &Event) -> Option<&'static str> {
    Some(match event {
        Event::Chopped { tool: Tool::Chainsaw, .. } => "chainsaw",
        Event::Chopped { .. } => "chop",
        Event::CutStruck { tool: Tool::Axe, .. } => "bite",
        Event::CutStruck { tool: Tool::BowSaw, .. } => "saw",
        Event::CutStruck { tool: Tool::Chainsaw, .. } => "chainsaw",
        Event::TreeFelled { .. } => "fell",
        Event::Bucked { .. } => "split",
        Event::Lifted { .. } => "lift",
        Event::PutDown { .. } | Event::Loaded { .. } => "thud",
        Event::Delivered { .. } => "stack",
        Event::FellRefused { .. }
        | Event::LiftRefused { .. }
        | Event::PutDownRefused { .. }
        | Event::StockFull { .. }
        | Event::OrderRefused { .. }
        | Event::PurchaseRefused { .. } => "refused",
        Event::OrderFilled { .. } => "coin",
        Event::ScrapSold { .. } => "scrap",
        Event::Bought { .. } => "bought",
        Event::LeadTaken { moo } => MOOS[(*moo as usize).clamp(1, MOOS.len()) - 1],
        Event::LeadDropped => "let_go",
        Event::TrainDue { .. } | Event::Bell => "bell",
        Event::TrainHeld => "whistle",
        Event::Slept { .. } => "sleep",
        Event::Morning { .. } => "morning",
        Event::Planted { .. } => "plant",
        Event::PlantRefused { .. } => "refused",
        Event::TrainPassed { .. }
        | Event::OrderRotated { .. }
        | Event::TreeGrown { .. }
        | Event::Startled { .. } => return None,
    })
}

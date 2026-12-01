//! The sound each event plays (D30), by its name in `assets/sounds.toml`. The
//! game holds no samples: `play` plays the sound the moment the step runs, and
//! `sim` writes its name beside the event.

use crate::{Event, Tool};

/// The sound `event` plays, or None for an event that is heard as another's:
/// the train leaving, and the order rotated off the board and a sapling grown
/// into a pine in the night, under the morning's chime.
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
        Event::LeadTaken => "moo",
        Event::LeadDropped => "let_go",
        Event::TrainDue { .. } | Event::Bell => "bell",
        Event::TrainHeld => "whistle",
        Event::Slept { .. } => "sleep",
        Event::Morning { .. } => "morning",
        Event::Planted { .. } => "plant",
        Event::PlantRefused { .. } => "refused",
        Event::TrainPassed { .. } | Event::OrderRotated { .. } | Event::TreeGrown { .. } => return None,
    })
}

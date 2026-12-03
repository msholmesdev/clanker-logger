//! Quests (D55, D57): the townsfolk's asks, posted on the notice board on the
//! square. Reading the board (`a` facing it) opens its menu, a row an ask: who
//! asks, what and how many, and the pay; `a` takes one, up to `MAX_TAKEN` at
//! once. Talking to the one who asked, wherever their day has them, with what
//! they want hands it over: they pay, more than the general store or an order
//! would, thank the logger, and from then on remember it in a line of their
//! own talk, where it takes the place of the line that hinted at it. Short of
//! it, they say what they are still hoping for.
//!
//! Each person has a short chain of asks (D57), from `docs/townsfolk.md`: each
//! is posted once the one before it is done (`after`), and one for maple once
//! maple has reached stock (D47). Most ask for the workshop's goods (D53),
//! made at home and carried to town in the pack; some ask for logs of a
//! species and length, which can't be carried to town (D46): they are taken
//! from the warehouse's stock, as an order is, and the town fetches them.
//! Otto's clock asks for money too, toward its face (`fee`).
//!
//! Every ask done leaves its mark on the town (`town::changes`): a stool by the
//! roses, a fence, a bench, a clock, birdhouses, a jetty and a boat, stalls,
//! and last of all, Rosa's, a market on the square every seventh day
//! (`market_day`), when the townsfolk spend the day there and the general
//! store pays half again for goods.
//!
//! The asks are content, here in code, as the townsfolk's lines are. What is
//! taken and done is kept in a save.

use serde::{Deserialize, Serialize};

use crate::folk::Who;
use crate::{Event, Good, Species, World};

/// The most asks taken at once.
pub const MAX_TAKEN: usize = 3;

/// Days from one market day to the next.
pub const MARKET_EVERY: u32 = 7;

/// An ask of one of the townsfolk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quest {
    /// Mabel's stool, to kneel on in her rose beds.
    Kneeler,
    /// Mabel's fence posts, for a fence round her roses.
    Fence,
    /// Otto's bench by the roses, on the quiet, for Mabel.
    Garden,
    /// Otto's clock for the square: a post and money toward its face.
    Clock,
    /// Otto's maple chairs for the porch, for forty years wed.
    Porch,
    /// June's birdhouse, for her window.
    Window,
    /// June's birdhouses, one by every door.
    Doors,
    /// June's stools, for a schoolroom under the old tree.
    School,
    /// Hank's stool, somewhere dry to sit by the pond.
    PondStool,
    /// Hank's logs for a jetty.
    Jetty,
    /// Hank's maple logs for a boat.
    Boat,
    /// Rosa's fourth bench for the square.
    Bench,
    /// Rosa's logs for the frames of two market stalls.
    Stalls,
    /// Rosa's maple tables, and the market back on the square.
    Market,
}

/// What an ask wants, of which it asks a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    /// Goods of the workshop, from the pack.
    Goods(Good),
    /// Logs of a species, a length in half meters, from the warehouse's stock.
    Logs(Species, u32),
}

impl Want {
    /// The species it is of, which must be known for it to be posted.
    pub fn species(self) -> Species {
        match self {
            Want::Goods(good) => good.species(),
            Want::Logs(species, _) => species,
        }
    }
}

impl Quest {
    /// Every ask, in the order the board lists them: the first of each chain,
    /// then the rest roughly as a game reaches them.
    pub const ALL: [Quest; 14] = [
        Quest::Kneeler,
        Quest::Window,
        Quest::PondStool,
        Quest::Bench,
        Quest::Garden,
        Quest::Fence,
        Quest::Doors,
        Quest::Jetty,
        Quest::Clock,
        Quest::School,
        Quest::Stalls,
        Quest::Porch,
        Quest::Boat,
        Quest::Market,
    ];

    /// Who asks.
    pub fn giver(self) -> Who {
        match self {
            Quest::Kneeler | Quest::Fence => Who::Mabel,
            Quest::Garden | Quest::Clock | Quest::Porch => Who::Otto,
            Quest::Window | Quest::Doors | Quest::School => Who::June,
            Quest::PondStool | Quest::Jetty | Quest::Boat => Who::Hank,
            Quest::Bench | Quest::Stalls | Quest::Market => Who::Rosa,
        }
    }

    /// What is asked for, and how many.
    pub fn wants(self) -> (Want, u32) {
        match self {
            Quest::Kneeler => (Want::Goods(Good::Stool), 1),
            Quest::Fence => (Want::Goods(Good::Posts), 3),
            Quest::Garden => (Want::Goods(Good::Bench), 1),
            Quest::Clock => (Want::Logs(Species::Pine, 10), 1),
            Quest::Porch => (Want::Goods(Good::Chair), 2),
            Quest::Window => (Want::Goods(Good::Birdhouse), 1),
            Quest::Doors => (Want::Goods(Good::Birdhouse), 4),
            Quest::School => (Want::Goods(Good::Stool), 6),
            Quest::PondStool => (Want::Goods(Good::Stool), 1),
            Quest::Jetty => (Want::Logs(Species::Pine, 6), 4),
            Quest::Boat => (Want::Logs(Species::Maple, 8), 2),
            Quest::Bench => (Want::Goods(Good::Bench), 1),
            Quest::Stalls => (Want::Logs(Species::Pine, 4), 6),
            Quest::Market => (Want::Goods(Good::Table), 2),
        }
    }

    /// What it pays: half again what the general store pays for the goods (D53)
    /// or an order for the logs (D16), rounded. *Chosen to be judged.*
    pub fn pay(self) -> u32 {
        match self {
            Quest::Kneeler => 45,
            Quest::Fence => 180,
            Quest::Garden => 90,
            Quest::Clock => 75,
            Quest::Porch => 210,
            Quest::Window => 25,
            Quest::Doors => 90,
            Quest::School => 270,
            Quest::PondStool => 45,
            Quest::Jetty => 180,
            Quest::Boat => 240,
            Quest::Bench => 90,
            Quest::Stalls => 180,
            Quest::Market => 450,
        }
    }

    /// The money handed over with it, toward what the town buys: Otto's $200
    /// for the clock's face.
    pub fn fee(self) -> u32 {
        match self {
            Quest::Clock => 200,
            _ => 0,
        }
    }

    /// The ask that must be done before this one is posted, if any: the one
    /// before it in its giver's chain.
    pub fn after(self) -> Option<Quest> {
        match self {
            Quest::Fence => Some(Quest::Kneeler),
            Quest::Clock => Some(Quest::Garden),
            Quest::Porch => Some(Quest::Clock),
            Quest::Doors => Some(Quest::Window),
            Quest::School => Some(Quest::Doors),
            Quest::Jetty => Some(Quest::PondStool),
            Quest::Boat => Some(Quest::Jetty),
            Quest::Stalls => Some(Quest::Bench),
            Quest::Market => Some(Quest::Stalls),
            _ => None,
        }
    }

    /// The note pinned on the board, at the foot of its menu.
    pub fn note(self) -> &'static str {
        match self {
            Quest::Kneeler => "A little stool to kneel on in my rose beds. - Mabel",
            Quest::Fence => "Three fence posts, for a fence round my roses. - Mabel",
            Quest::Garden => "A bench by the roses. On the quiet. Not a word to Mabel. - Otto",
            Quest::Clock => "A 5 m pine post for a clock, and $200 for its face. - Otto",
            Quest::Porch => "Two maple chairs for the porch. Forty years wed. - Otto",
            Quest::Window => "A birdhouse for my window, for the children! - June",
            Quest::Doors => "Four birdhouses, one by every door on the square! - June",
            Quest::School => "Six stools, for lessons under the old tree! - June",
            Quest::PondStool => "Stool. For the pond. Bank's wet. - Hank",
            Quest::Jetty => "Four 3 m pine logs for a jetty. I'll fetch them. - Hank",
            Quest::Boat => "Two 4 m maple logs, for a boat. Had one once. - Hank",
            Quest::Bench => "A fourth bench for the square. Three is too few. - Rosa",
            Quest::Stalls => "Six 2 m pine logs, for the frames of two stalls. - Rosa",
            Quest::Market => "Two maple tables for the stalls. Bring the market back. - Rosa",
        }
    }

    /// What they say while it is taken and the logger is short of it.
    pub fn waiting(self) -> &'static str {
        match self {
            Quest::Kneeler => "A little stool, dear, when you can. My knees will thank you.",
            Quest::Fence => "Three fence posts, dear, when you have them. The roses can wait.",
            Quest::Garden => "The bench. One. By the roses. Not a word to Mabel, mind.",
            Quest::Clock => "A post of five meters, pine. And two hundred for the face.",
            Quest::Porch => "Two chairs, maple. Spring's coming. So is forty years.",
            Quest::Window => "One birdhouse! The children check my window every morning.",
            Quest::Doors => "Four birdhouses, one for every door! Are they coming along?",
            Quest::School => "Six stools for my pupils! They're so tired of the floor.",
            Quest::PondStool => "That stool. Bank's no drier, mind. Just saying.",
            Quest::Jetty => "Four logs, pine, three meters. Leave them in stock. I'll fetch.",
            Quest::Boat => "Two maple logs, four meters. No hurry. Some hurry.",
            Quest::Bench => "A bench, child, when you can. The square's waited this long.",
            Quest::Stalls => "Six logs of pine, child, two meters each. For the frames.",
            Quest::Market => "Two maple tables, child, and the stalls are ready.",
        }
    }

    /// What they say as they take it.
    pub fn thanks(self) -> &'static str {
        match self {
            Quest::Kneeler => "Oh, it's just right! I'll be in those beds all day now, dear.",
            Quest::Fence => "Oh, they're perfect! Otto, come and see! Here, for your trouble.",
            Quest::Garden => "Good weight to it. She'll sit there forty years more, I'd say.",
            Quest::Clock => "Five meters exactly. The face goes up today. Here, for the post.",
            Quest::Porch => "Maple. They'll last. Like us. Don't tell Mabel I said that.",
            Quest::Window => "It's lovely! We'll count who moves in. Here, with our thanks!",
            Quest::Doors => "Four! A bird by every door, at last. My dream, come true!",
            Quest::School => "Six! A schoolroom under the old tree! Wait till they see!",
            Quest::PondStool => "Dry seat. Fish still won't bite. Not the stool's fault.",
            Quest::Jetty => "Good logs. I'll have that jetty up by morning. Here.",
            Quest::Boat => "Maple. She'll row like a dream. Don't tell Otto I said that.",
            Quest::Bench => "There. Four benches. A start, child. Sit with me a while.",
            Quest::Stalls => "Frames for two stalls. My mother would know them. Thank you.",
            Quest::Market => "Maple tables, like my mother's. Market day, every week.",
        }
    }

    /// A line of their talk from then on, remembering it.
    pub fn remembered(self) -> &'static str {
        match self {
            Quest::Kneeler => "My knees are much happier with that stool, dear. So am I.",
            Quest::Fence => "Have you seen my roses behind their fence? Not one trampled since.",
            Quest::Garden => "Mabel sits on that bench every evening. Thinks it was her idea.",
            Quest::Clock => "Clock's two minutes behind the train. Train's right, of course.",
            Quest::Porch => "We sit out at dusk now, Mabel and I. Count the trains home.",
            Quest::Window => "A wren lives in my birdhouse now! The children named her Pip.",
            Quest::Doors => "Birds by every door! The children count them every morning.",
            Quest::School => "Lessons under the old tree every morning now. Come and listen!",
            Quest::PondStool => "Good stool, that. Dry as a bone. Fish still won't bite.",
            Quest::Jetty => "Fish from the end of my jetty now. Still nothing. Deeper, mind.",
            Quest::Boat => "Rowed out at dawn. Caught nothing. Best morning in years.",
            Quest::Bench => "Four benches now. Somebody sits on every one, most days.",
            Quest::Stalls => "Those stall frames stand there waiting. Like I used to.",
            Quest::Market => "Market day each week, child. The square's alive again.",
        }
    }
}

/// What `quest` asks for in words: "3 Fence posts", "2 Birdhouses", "4 Pine
/// 3m", and Otto's post with its fee, "Pine 5m +$200".
pub fn wanted(quest: Quest) -> String {
    let (want, count) = quest.wants();
    let what = match want {
        Want::Goods(good) => {
            let name = good.name();
            let plural = match () {
                _ if count == 1 || name.ends_with('s') => "",
                _ if name.ends_with("ch") => "es",
                _ => "s",
            };
            format!("{name}{plural}")
        }
        Want::Logs(species, half_meters) => format!("{} {}m", species.name(), meters(half_meters)),
    };
    match quest.fee() {
        0 => format!("{count} {what}"),
        fee => format!("{what} +${fee}"),
    }
}

/// Half meters as meters, "3" or "3.5".
fn meters(half_meters: u32) -> String {
    match half_meters % 2 {
        0 => format!("{}", half_meters / 2),
        _ => format!("{}.5", half_meters / 2),
    }
}

/// The asks taken and done, in the order they were, and the first market day
/// once Rosa's tables are in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quests {
    pub taken: Vec<Quest>,
    pub done: Vec<Quest>,
    /// The day of the first market, the morning after the tables are handed
    /// over; 0 before.
    pub market_from: u32,
}

/// Whether `quest` is done.
pub fn done(world: &World, quest: Quest) -> bool {
    world.quests.done.contains(&quest)
}

/// Whether `quest` is taken and not yet done.
pub fn taken(world: &World, quest: Quest) -> bool {
    world.quests.taken.contains(&quest)
}

/// Whether `quest` is on the board for the taking: not taken or done, the ask
/// before it done, and what it wants of a species the logger knows.
pub fn posted(world: &World, quest: Quest) -> bool {
    let species = quest.wants().0.species();
    !taken(world, quest)
        && !done(world, quest)
        && quest.after().is_none_or(|before| done(world, before))
        && (species == Species::Pine || world.known.contains(&species))
}

/// The board's rows: every ask posted or taken, in the board's order.
pub fn board(world: &World) -> Vec<Quest> {
    (Quest::ALL.into_iter()).filter(|&quest| posted(world, quest) || taken(world, quest)).collect()
}

/// How many of what `quest` asks for the logger has, at most the count: goods
/// in the pack, or logs in stock.
pub fn have(world: &World, quest: Quest) -> u32 {
    let (want, count) = quest.wants();
    let had = match want {
        Want::Goods(good) => world.goods.iter().filter(|&&held| held == good).count(),
        Want::Logs(species, half_meters) => (world.stock.iter())
            .filter(|piece| piece.species == species && piece.half_meters == half_meters)
            .count(),
    };
    (had as u32).min(count)
}

/// Whether the logger has all `quest` asks for, its fee among it.
pub fn ready(world: &World, quest: Quest) -> bool {
    have(world, quest) == quest.wants().1 && world.money >= quest.fee()
}

/// The first ask of `who` taken and not done, if any.
pub fn due(world: &World, who: Who) -> Option<Quest> {
    (world.quests.taken.iter().copied()).find(|quest| quest.giver() == who)
}

/// The lines of `who`'s talk that remember asks of theirs done, in the order
/// they were done.
pub fn remembered(world: &World, who: Who) -> Vec<&'static str> {
    (world.quests.done.iter()).filter(|quest| quest.giver() == who).map(|quest| quest.remembered()).collect()
}

/// Whether today is a market day: every `MARKET_EVERY` days from the morning
/// after Rosa's tables were handed over.
pub fn market_day(world: &World) -> bool {
    let from = world.quests.market_from;
    done(world, Quest::Market) && from > 0 && world.clock.day >= from && (world.clock.day - from).is_multiple_of(MARKET_EVERY)
}

/// Takes `quest` from the board, unless `MAX_TAKEN` are taken already, which is
/// refused. Returns whether it was taken.
pub fn take(world: &mut World, quest: Quest, events: &mut Vec<Event>) -> bool {
    if !posted(world, quest) {
        return false;
    }
    if world.quests.taken.len() >= MAX_TAKEN {
        events.push(Event::QuestRefused { quest });
        return false;
    }
    world.quests.taken.push(quest);
    events.push(Event::QuestTaken { quest });
    true
}

/// Hands over what `quest` asks for, which the logger must have: the goods
/// leave the pack or the logs the stock, the fee leaves the money and the pay
/// is added to it, and the ask is done, its mark made on the town.
pub fn deliver(world: &mut World, quest: Quest, events: &mut Vec<Event>) {
    let (want, count) = quest.wants();
    for _ in 0..count {
        match want {
            Want::Goods(good) => {
                if let Some(index) = world.goods.iter().position(|&held| held == good) {
                    world.goods.remove(index);
                }
            }
            Want::Logs(species, half_meters) => {
                if let Some(index) = (world.stock.iter())
                    .position(|piece| piece.species == species && piece.half_meters == half_meters)
                {
                    world.stock.remove(index);
                }
            }
        }
    }
    world.money = world.money.saturating_sub(quest.fee()).saturating_add(quest.pay());
    world.quests.taken.retain(|&held| held != quest);
    world.quests.done.push(quest);
    if quest == Quest::Market {
        world.quests.market_from = world.clock.day + 1;
    }
    events.push(Event::QuestDone {
        quest,
        pay: quest.pay(),
        money: world.money,
    });
    crate::town::reshape(world);
}

/// No ask both taken and done, nor twice in either; no more than `MAX_TAKEN`
/// taken; every ask taken or done had the one before it done; and a first
/// market day once the market is back, and only then.
pub fn check(world: &World) -> Result<(), String> {
    let quests = &world.quests;
    if quests.taken.len() > MAX_TAKEN {
        return Err(format!("{} asks taken, more than {MAX_TAKEN}", quests.taken.len()));
    }
    for (index, quest) in quests.taken.iter().enumerate() {
        if quests.taken[index + 1..].contains(quest) || quests.done.contains(quest) {
            return Err(format!("{quest:?} is taken twice, or taken and done"));
        }
    }
    for (index, quest) in quests.done.iter().enumerate() {
        if quests.done[index + 1..].contains(quest) {
            return Err(format!("{quest:?} is done twice"));
        }
    }
    for quest in quests.taken.iter().chain(&quests.done) {
        if let Some(before) = quest.after()
            && !quests.done.contains(&before)
        {
            return Err(format!("{quest:?} is under way before {before:?} is done"));
        }
    }
    if quests.done.contains(&Quest::Market) != (quests.market_from > 0) {
        return Err(format!("the market's first day is {} with its tables {:?}", quests.market_from, quests.done));
    }
    Ok(())
}

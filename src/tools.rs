//! The cutting tools (D34): the axe the logger starts with, and the bow saw and
//! the chainsaw the shop sells. No button picks one: each job takes the best
//! tool owned for it. Felling is the axe's until the chainsaw; cutting at the
//! mark is the axe's, then the bow saw's, then the chainsaw's.
//!
//! A tool sets how fast a job goes, not how much of it there is: a pine still
//! takes `felling.chops` and a cut `bucking.bites`, each one stroke of the tool,
//! and a stroke of a better tool is shorter. With the tuning's numbers the axe
//! fells in 6 strokes of 0.4 s and cuts in 3; the bow saw cuts in 3 of 0.2 s,
//! half the axe's time; the chainsaw fells in 6 of a sixth of a second, about
//! 1 s, and cuts in 3 of 0.1 s, half the saw's.
//!
//! The stump grinder (D49) is a tool too, for one job of its own: grinding a
//! stump away, `felling.stump_bites` bites of its stroke. No other tool grinds,
//! and it does nothing else.

use serde::{Deserialize, Serialize};

use crate::shop::{self, Item};
use crate::World;

/// A cutting tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Axe,
    BowSaw,
    Chainsaw,
    /// The stump grinder (D49), which only grinds stumps.
    Grinder,
}

impl Tool {
    /// Its sprite, drawn with the logger while a stroke is under way, and the
    /// kind of the tag on it.
    pub fn sprite(self) -> &'static str {
        match self {
            Tool::Axe => "axe",
            Tool::BowSaw => "bow_saw",
            Tool::Chainsaw => "chainsaw",
            Tool::Grinder => "grinder",
        }
    }
}

/// A job a tool does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Chopping a standing tree.
    Fell,
    /// Cutting a trunk lying down at the mark.
    Cut,
    /// Grinding a stump away (D49).
    Grind,
}

/// One stroke of a tool: its steps from start to the start of the next, and the
/// step on which it bites.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    pub steps: u32,
    pub strike: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolsTuning {
    /// A swing of the axe, at a tree or the mark.
    pub axe: Stroke,
    /// A stroke of the bow saw at the mark.
    pub saw: Stroke,
    /// A cut of the chainsaw into a standing tree.
    pub chainsaw_fell: Stroke,
    /// A cut of the chainsaw at the mark.
    pub chainsaw_cut: Stroke,
    /// A bite of the stump grinder (D49).
    pub grinder: Stroke,
}

impl ToolsTuning {
    /// The stroke of `tool` at `job`. The bow saw never fells; asked, it is the
    /// axe's. Grinding is the grinder's stroke, whatever the tool, and the
    /// grinder's stroke is its own at any job.
    pub fn stroke(&self, tool: Tool, job: Job) -> Stroke {
        match (tool, job) {
            (Tool::Grinder, _) | (_, Job::Grind) => self.grinder,
            (Tool::Axe, _) | (Tool::BowSaw, Job::Fell) => self.axe,
            (Tool::BowSaw, Job::Cut) => self.saw,
            (Tool::Chainsaw, Job::Fell) => self.chainsaw_fell,
            (Tool::Chainsaw, Job::Cut) => self.chainsaw_cut,
        }
    }
}

/// The best tool owned for `job`: the grinder for grinding, which is only
/// asked once it is owned.
pub fn best(world: &World, job: Job) -> Tool {
    if job == Job::Grind {
        Tool::Grinder
    } else if shop::owned(world, Item::Chainsaw) {
        Tool::Chainsaw
    } else if job == Job::Cut && shop::owned(world, Item::BowSaw) {
        Tool::BowSaw
    } else {
        Tool::Axe
    }
}

/// Whether `tool` is the logger's: the axe always, the others once bought.
pub fn owned(world: &World, tool: Tool) -> bool {
    match tool {
        Tool::Axe => true,
        Tool::BowSaw => shop::owned(world, Item::BowSaw),
        Tool::Chainsaw => shop::owned(world, Item::Chainsaw),
        Tool::Grinder => shop::owned(world, Item::Grinder),
    }
}

/// Each stroke bites within it, at least a step in.
pub fn check(tuning: &ToolsTuning) -> Result<(), String> {
    let strokes = [
        ("axe", tuning.axe),
        ("saw", tuning.saw),
        ("chainsaw_fell", tuning.chainsaw_fell),
        ("chainsaw_cut", tuning.chainsaw_cut),
        ("grinder", tuning.grinder),
    ];
    for (name, stroke) in strokes {
        if stroke.strike == 0 || stroke.strike > stroke.steps {
            return Err(format!(
                "the {name} stroke bites on step {} of {}",
                stroke.strike, stroke.steps
            ));
        }
    }
    Ok(())
}

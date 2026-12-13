//! The colony's goal weighed by its net (`net`), when it has one: each goal
//! it may pick now gets a hand-written score keeping `pick_goal`'s order
//! (defend, then the alarm, then the expansion its weights rolled, then the
//! other two), its net's score added (at most ± `NUDGE`), and a little for
//! keeping the goal it had, so it doesn't dither. What it may pick is never
//! the net's: only someone within its breed's defence is turned on.

use super::super::brain::Net;
use super::Goal;
use super::inputs::{Count, colony_inputs};
use super::net::run;
use super::pick::{Colony, expansions, pick_goal};

/// The most the net moves a goal's score, either way.
pub(crate) const NUDGE: i32 = 150;
/// Keeping the goal it had is worth this much more.
const KEEP: i32 = 25;
/// The hand-written scores: defend, alarm, the rolled expansion, the others.
const DEFEND: i32 = 410;
const ALARM: i32 = 300;
const ROLLED: i32 = 200;
const OTHER: i32 = 100;

/// Its goal at `tick`: `pick_goal`'s with no net, else weighed by `net`;
/// `last` is the goal it had.
pub(crate) fn choose_goal(
    colony: &Colony,
    count: &Count,
    (net, last): (Option<&Net>, Option<Goal>),
    tick: u64,
) -> Goal {
    let (Some(net), Some(queen)) = (net, colony.queen_at) else {
        return pick_goal(colony, tick);
    };
    let (goals, rolled) = expansions(colony, queen, tick);
    let scores = run(net, &colony_inputs(colony, count, rolled), NUDGE);
    // In `net`'s output order: guard, forage, expand, defend, alarm.
    let mut options: Vec<(i32, Goal)> = (goals.into_iter().enumerate())
        .map(|(n, goal)| (if n == rolled { ROLLED } else { OTHER } + scores[n], goal))
        .collect();
    if let Some((against, at)) = colony.intruder {
        options.push((DEFEND + scores[3], Goal::Defend { against, at }));
    }
    if let Some(at) = colony.alarm {
        options.push((ALARM + scores[4], Goal::Alarm { at }));
    }
    let same = |goal: &Goal| last.is_some_and(|last| last.name() == goal.name());
    (options.into_iter().enumerate())
        .map(|(n, (score, goal))| (score + if same(&goal) { KEEP } else { 0 }, n, goal))
        // The highest score; among equals the first offered.
        .max_by_key(|&(score, n, _)| (score, std::cmp::Reverse(n)))
        .map_or(Goal::Guard, |(.., goal)| goal)
}

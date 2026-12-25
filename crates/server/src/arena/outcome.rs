//! How a bout ended: who won, or that the mobs got away or it ran out of
//! time, and when.

use shared::energy::ACTION_TICKS_PER_SECOND;

use super::bot::apart;
use super::frame::Frame;
use super::scenario::Scenario;
use shared::id::Id;

/// A tested mob this far from every bot (or the field) has got away.
const AWAY: i64 = 24;

/// How a bout ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ended {
    /// Every tested mob was killed (or got away) with a bot still standing.
    BotsWon,
    /// Every fighting bot was killed.
    MobsWon,
    /// The tested mobs all got away alive.
    Fled,
    /// Neither, in the time the scene allows.
    Timeout,
}

impl Ended {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::BotsWon => "bots won",
            Self::MobsWon => "mobs won",
            Self::Fled => "mobs got away",
            Self::Timeout => "out of time",
        }
    }
}

/// Whether the bout is over at `frame`, and how. A scene with no fighting
/// bot (only a watcher) ends early only when every tested mob is dead, as a
/// hunt may well move away from the watcher; a hive's when its queen is killed.
pub(super) fn ended(
    scenario: &Scenario,
    tested: &[Id],
    frame: &Frame,
    ticks: u64,
) -> Option<Ended> {
    let fighters = scenario
        .bots
        .iter()
        .any(|&style| style != super::bot::Style::Watcher);
    let cells = frame.bot_cells();
    let alive: Vec<_> = tested.iter().filter_map(|&id| frame.mob(id)).collect();
    let away = |at: (i64, i64)| cells.iter().all(|&bot| apart(bot, at) > AWAY);
    let all_away = alive.iter().all(|mob| away(mob.position));
    if fighters && cells.is_empty() {
        return Some(Ended::MobsWon);
    }
    // A hive whose queen is dead is beaten: its members are told so.
    let broken = alive
        .iter()
        .any(|mob| mob.hive.is_some_and(|(_, goal)| goal == Some("broken")));
    if fighters && broken {
        return Some(Ended::BotsWon);
    }
    if alive.is_empty() {
        return Some(match fighters {
            true => Ended::BotsWon,
            false => Ended::Fled,
        });
    }
    if fighters && all_away {
        return Some(Ended::Fled);
    }
    let most = scenario.seconds * ACTION_TICKS_PER_SECOND as u64;
    (ticks >= most).then_some(Ended::Timeout)
}

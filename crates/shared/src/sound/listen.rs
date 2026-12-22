//! Who hears a noise for a player (sound effects plan PR 2, shared in PR 3):
//! the player, and their own companions and group members within
//! `LISTEN_CELLS`, each with their own kind's hearing. The sound is heard as
//! loud as the one who heard it loudest, from where it was made (owner,
//! 2026-12-21). The client plays sounds in sight by it, the server sends
//! those out of sight by it.

use crate::creature::Acuity;
use crate::dungeon::Level;
use crate::noise::{Hearer, Noise, Source, heard_share};
use crate::rng::Seed;
use crate::spot::{CELL_SPAN, Spot};

/// How near the player, in cells, their companions and group members must be
/// to listen for them.
pub const LISTEN_CELLS: i64 = 20;

/// Someone listening for the player: where, and how well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Listener {
    pub at: Spot,
    pub hearing: Acuity,
}

/// The loudest any of `listeners` hears a noise carrying `loudness` units
/// made at `at`, per mille: 0 when none does.
pub fn best_share(level: &Level, at: Spot, loudness: u32, listeners: &[Listener]) -> u32 {
    // Which source makes no difference to the share, only the loudness.
    let noise = Noise {
        source: Source::Footsteps,
        at,
        loudness,
    };
    (listeners.iter())
        .map(|listener| {
            let hearer = Hearer {
                at: listener.at,
                hearing: listener.hearing,
                // The share needs no roll.
                seed: Seed::new(0),
            };
            heard_share(level, &noise, &hearer)
        })
        .max()
        .unwrap_or(0)
}

/// The player (`me`), and those of `others` within `LISTEN_CELLS` of them;
/// nobody without the player.
pub fn gather(me: Option<Listener>, others: impl IntoIterator<Item = Listener>) -> Vec<Listener> {
    let mut all: Vec<Listener> = me.into_iter().collect();
    if let Some(me) = me {
        let near = LISTEN_CELLS * CELL_SPAN;
        all.extend(
            others
                .into_iter()
                .filter(|one| one.at.distance(me.at) <= near as u64),
        );
    }
    all
}

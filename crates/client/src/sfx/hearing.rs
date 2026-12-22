//! Who hears a noise made on the level (sound effects plan PR 2): the player,
//! and their own companions and group members seen within `LISTEN_CELLS`,
//! each with their own kind's hearing. The sound plays as loud as the one who
//! heard it loudest, from where it was made (owner, 2026-12-21).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::creature::Acuity;
use shared::dungeon::Level;
use shared::noise::{Hearer, Noise, Source, heard_share};
use shared::rng::Seed;
use shared::spot::{CELL_SPAN, Spot};

use crate::common::companions::OwnCompanions;
use crate::common::{CurrentDungeon, Other, OwnGroup, SpotPosition};
use crate::inventory::Carried;
use crate::player::Player;

/// How near the player, in cells, their companions and group members must be
/// to listen for them.
pub(super) const LISTEN_CELLS: i64 = 20;

/// Someone listening for the player: where, and how well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Listener {
    pub at: Spot,
    pub hearing: Acuity,
}

/// The loudest any of `listeners` hears a noise carrying `loudness` units
/// made at `at`, per mille: 0 when none does.
pub(super) fn best_share(level: &Level, at: Spot, loudness: u32, listeners: &[Listener]) -> u32 {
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

/// A place on the level in cells (a cue's `at`) as a `Spot`.
pub(super) fn spot_of(at: Vec3) -> Spot {
    let span = CELL_SPAN as f32;
    Spot::new((at.x * span).round() as i64, (at.y * span).round() as i64)
}

/// The player's companions and group members seen near them, and the player.
pub(super) fn gather(
    me: Option<Listener>,
    others: impl IntoIterator<Item = Listener>,
) -> Vec<Listener> {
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

/// What the hearing rule reads from the game.
#[derive(SystemParam)]
pub(super) struct Ears<'w, 's> {
    dungeon: Res<'w, CurrentDungeon>,
    carried: Res<'w, Carried>,
    companions: Res<'w, OwnCompanions>,
    group: Res<'w, OwnGroup>,
    player: Query<'w, 's, &'static SpotPosition, With<Player>>,
    others: Query<'w, 's, (&'static Other, &'static SpotPosition), Without<Player>>,
}

impl Ears<'_, '_> {
    /// Everyone listening for the player now.
    pub fn listeners(&self) -> Vec<Listener> {
        let me = self.player.single().ok().map(|at| Listener {
            at: at.0,
            hearing: self.carried.0.creature.senses().hearing,
        });
        let theirs = (self.others.iter())
            .filter(|(other, _)| {
                self.companions.get(other.id).is_some()
                    || (self.group.me != Some(other.id)
                        && self.group.members.iter().any(|one| one.id == other.id))
            })
            .map(|(other, at)| Listener {
                at: at.0,
                hearing: other.kind.senses().hearing,
            });
        gather(me, theirs)
    }

    /// The level sounds cross.
    pub fn level(&self) -> &Level {
        &self.dungeon.level
    }
}

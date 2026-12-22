//! Who hears a noise made on the level for the player (sound effects plan PR
//! 2): the player, and their own companions and group members seen within
//! `shared::sound::LISTEN_CELLS`, each with their own kind's hearing; the rule
//! itself is `shared::sound`'s, which the server sends what is out of sight by.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::dungeon::Level;
use shared::sound::{Listener, gather};
use shared::spot::{CELL_SPAN, Spot};

use crate::common::companions::OwnCompanions;
use crate::common::{CurrentDungeon, Other, OwnGroup, SpotPosition};
use crate::inventory::Carried;
use crate::player::Player;

/// A place on the level in cells (a cue's `at`) as a `Spot`.
pub(super) fn spot_of(at: Vec3) -> Spot {
    let span = CELL_SPAN as f32;
    Spot::new((at.x * span).round() as i64, (at.y * span).round() as i64)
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

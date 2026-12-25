//! Shots and throws flying on the player's level (ranged weapons plan PR 6),
//! as the server tells of them (`ShotNews`): each one's flight, what flies
//! and when it left, so the views can follow it (`at`). Kept and drawn by
//! `dungeon_map`. Also the player choosing where to shoot with no target
//! (`ShotAim`, `AimedAt`), between `abilities` and the map's clicks. PR 7:
//! a net or lasso holding someone (`Held`), drawn on them until it is
//! pulled back (flying again, the same id) or left lying.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::id::Id;
use shared::item::Item;
use shared::protocol::ShotId;
use shared::ranged::Flight;
use shared::spot::Spot;

/// How long a shot is kept past the end of its flight with no word that it
/// landed (its news lost, or its shooter gone), in seconds.
const KEPT_PAST_END: f64 = 1.0;

/// One shot flying: its way, what flies, and when it left (`Time`'s elapsed
/// seconds).
#[derive(Clone, Debug)]
pub struct InFlight {
    pub flight: Flight,
    pub item: Item,
    pub left: f64,
}

impl InFlight {
    /// How far along its way it is `now`, from 0 to 1.
    pub fn share(&self, now: f64) -> f32 {
        let millis = ((now - self.left).max(0.0) * 1000.0) as u64;
        let along = self.flight.along_after(millis);
        along as f32 / self.flight.length.max(1) as f32
    }

    /// Where it is `now`.
    pub fn at(&self, now: f64) -> Spot {
        let millis = ((now - self.left).max(0.0) * 1000.0) as u64;
        self.flight.at(self.flight.along_after(millis))
    }
}

/// A net or lasso holding someone: what it is, and who.
#[derive(Clone, Debug)]
pub struct Held {
    pub item: Item,
    pub on: Id,
}

/// The shots flying now, and nets and lassos holding someone, by id.
#[derive(Resource, Default, Debug)]
pub struct Shots {
    flying: HashMap<ShotId, InFlight>,
    held: HashMap<ShotId, Held>,
    /// The player's own id as a shooter, once a shot of theirs has been seen.
    own: Option<Id>,
}

impl Shots {
    /// One loosed `now`.
    pub fn launch(&mut self, id: ShotId, flight: Flight, item: Item, now: f64) {
        let left = now;
        self.held.remove(&id);
        self.flying.insert(id, InFlight { flight, item, left });
    }

    /// One caught `on`: it holds them, no longer flying.
    pub fn hold(&mut self, id: ShotId, on: Id) {
        if let Some(shot) = self.flying.remove(&id) {
            self.held.insert(
                id,
                Held {
                    item: shot.item,
                    on,
                },
            );
        }
    }

    /// One landed: it is gone.
    pub fn land(&mut self, id: ShotId) {
        self.flying.remove(&id);
        self.held.remove(&id);
    }

    /// Every one, as on another level they mean nothing.
    pub fn clear(&mut self) {
        self.flying.clear();
        self.held.clear();
    }

    /// Forgets those long past the end of their flight.
    pub fn forget_old(&mut self, now: f64) {
        self.flying.retain(|_, shot| {
            now - shot.left < shot.flight.millis() as f64 / 1000.0 + KEPT_PAST_END
        });
    }

    /// `id` is the player themself: no id is told a client as its own, so it
    /// is learnt from a shot leaving where they stand.
    pub fn learn_own(&mut self, id: Id) {
        self.own = Some(id);
    }

    /// The player's own id as a shooter, if known yet.
    pub fn own(&self) -> Option<Id> {
        self.own
    }

    /// Every one flying, by id.
    pub fn iter(&self) -> impl Iterator<Item = (&ShotId, &InFlight)> {
        self.flying.iter()
    }

    /// Every net and lasso holding someone, by id.
    pub fn held(&self) -> impl Iterator<Item = (&ShotId, &Held)> {
        self.held.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.flying.is_empty() && self.held.is_empty()
    }
}

/// Whether the player is choosing where to shoot (Ranged Attack used with no
/// target): the next left click or tap on the map is the spot
/// (`AimedAt`) rather than travel. Esc, moving or using it again stops it.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShotAim(pub bool);

/// The spot on the player's level chosen to shoot at while `ShotAim` is on,
/// in units (from `dungeon_map`'s clicks, for `abilities`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct AimedAt(pub Spot);

/// Registers shots' resources and message.
pub(super) fn register(app: &mut App) {
    app.init_resource::<Shots>()
        .init_resource::<ShotAim>()
        .add_message::<AimedAt>();
}

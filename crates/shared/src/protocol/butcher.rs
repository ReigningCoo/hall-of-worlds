//! Corpses and butchering them (`shared::butchery`): what the client asks
//! (`ButcherAsk`, in turn with its steps) and what the server tells
//! (`ButcherNews`).

use serde::{Deserialize, Serialize};

use crate::butchery::PartOffer;
use crate::creature::CreatureKind;
use crate::facing::Heading;
use crate::gender::Gender;
use crate::id::Id;
use crate::livestock::Stage;
use crate::sheet::Appearance;
use crate::spot::Spot;

/// A body as the player sees it: the creature lying on its side where it
/// fell, never a target. An animal's may be butchered (`parts`), and any
/// may hold what the dead had (`loot`), taken as from a bag.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CorpseLook {
    /// The dead animal's id, which the corpse keeps.
    pub id: Id,
    pub kind: CreatureKind,
    pub gender: Gender,
    pub appearance: Appearance,
    pub stage: Stage,
    pub heading: Heading,
    pub at: Spot,
    /// A void creature's (`mob::Spawn::void`), drawn as it was alive.
    #[serde(default)]
    pub void: bool,
    /// It holds things, lying in reach as a bag's (combat feedback plan PR 6).
    #[serde(default)]
    pub loot: bool,
    /// It has parts left to butcher.
    #[serde(default)]
    pub parts: bool,
    /// Caught in a snare and not dead yet: taking a part kills it.
    #[serde(default)]
    pub alive: bool,
}

/// About corpses (`ClientMessage::Butcher`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ButcherAsk {
    /// What is left in this corpse, for this player: `ButcherNews::Parts`,
    /// or `Refused` if it is gone or out of reach.
    Look { corpse: Id },
    /// Take one part: `Started`, then `Taken` (with `Inventory`, `Sheet` and
    /// `Parts` again) once its time has passed, or `Refused` at once.
    Take { corpse: Id, slot: u8 },
}

/// About corpses on the player's level (`ServerMessage::Butcher`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ButcherNews {
    /// Every corpse on the player's level, whenever any comes, goes or the
    /// player arrives: those not listed are gone.
    Corpses(Vec<CorpseLook>),
    /// What is left in a corpse, each part as this player would take it.
    Parts { corpse: Id, parts: Vec<PartOffer> },
    /// Taking a part has begun: it is done in `takes` action ticks.
    Started { corpse: Id, slot: u8, takes: u32 },
    /// A part was taken: now carried, or on the ground under the player if
    /// it didn't fit.
    Taken { corpse: Id, slot: u8, name: String },
    /// Nothing taken or shown: the corpse or part is gone, out of reach, or
    /// beyond the player's skill.
    Refused { corpse: Id, slot: Option<u8> },
}

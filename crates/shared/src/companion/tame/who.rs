//! Who may be tamed: animals on four legs, birds and snakes, never a hostile
//! one, nor peoples, monsters (giant insects, oozes, the floating eye) or
//! fish; and which of them hunt other animals.

use serde::{Deserialize, Serialize};

use crate::behaviour::{Behaviours, Temper};
use crate::body::{Beast, Plan};
use crate::creature::CreatureKind;

/// Why a creature can't be tamed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Untameable {
    /// One of the peoples, a monster or a fish.
    NotAnAnimal,
    /// A hostile animal: it will never be tamed.
    TooWild,
    /// Someone's companion already.
    Owned,
}

impl Untameable {
    /// Its message in `companion.ftl`.
    pub fn key(self) -> &'static str {
        match self {
            Self::NotAnAnimal => "companion-tame-not-animal",
            Self::TooWild => "companion-tame-too-wild",
            Self::Owned => "companion-tame-owned",
        }
    }
}

/// Whether a creature of `kind` can ever be tamed: an animal on four legs, a
/// bird or a snake, not hostile to strangers. Its temper is the game's own
/// (`CreatureKind::temper`), so client and server agree.
pub fn tameable(kind: CreatureKind) -> Result<(), Untameable> {
    let animal = Beast::of(kind).is_some_and(|beast| {
        matches!(
            beast.plan,
            Plan::Fourfoot(_) | Plan::Bird(_) | Plan::Serpent(_)
        )
    });
    if !animal {
        return Err(Untameable::NotAnAnimal);
    }
    match kind.temper() {
        Temper::Hostile => Err(Untameable::TooWild),
        _ => Ok(()),
    }
}

/// Whether it hunts other animals or scavenges their bodies, by the game's
/// own behaviour data: harder to tame, and eating meat.
pub fn is_predator(kind: CreatureKind) -> bool {
    let def = Behaviours::built_in_ref().of(kind);
    !def.hunts.is_empty() || def.scavenges
}

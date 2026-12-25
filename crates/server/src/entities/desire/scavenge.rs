//! Scavenging (Bestiary plan PR 8): a race that `scavenges` (jackals, hyenas,
//! wild dogs) takes an animal's body with meat still on it for food lying
//! about, by desire's Food rule. Each such body is one more `Lying` for it
//! (`bodies`), scored and walked to as a bag is; once there, with nothing it
//! wants in any bag at the place, it eats a cut of meat off the body (gone
//! for everyone, as a butcher's would be) and stays eating a while
//! (`eat`). Other races pass bodies by.

use shared::behaviour::Desire;
use shared::protocol::Busy;
use shared::spot::Spot;

use super::super::hunt::EATING_FOR;
use super::super::{Doing, Mob};
use super::{Lying, bits};
use crate::corpses::Corpses;
use crate::storage::LevelSave;

/// The dead on a level with meat left on them, as food lying about.
pub(super) fn bodies(corpses: &Corpses, near: impl Fn(Spot) -> bool) -> Vec<Lying> {
    let now = crate::quests::unix_now().max(0) as u64;
    (corpses.values())
        .filter(|body| !body.is_alive(now))
        .filter(|body| body.corpse.parts.iter().any(|part| part.piece.is_meat()))
        .filter(|body| near(body.look.at))
        .map(|body| Lying {
            at: body.look.at,
            holds: bits(&[Desire::Food]),
            items: Vec::new(),
            body: true,
        })
        .collect()
}

/// Whether this mob may go for this place: a body only if its race
/// scavenges.
pub(super) fn may_go_for(lying: &Lying, scavenges: bool) -> bool {
    !lying.body || scavenges
}

/// A cut of meat taken off the body lying at `at` on `level`, if there is
/// one with meat left: whether one was.
pub(super) fn take_cut(level: &mut LevelSave, at: Spot) -> bool {
    let Some(body) = (level.corpses.values_mut()).find(|body| body.look.at == at) else {
        return false;
    };
    let Some(slot) = (body.corpse.parts.iter())
        .find(|part| part.piece.is_meat())
        .map(|part| part.slot)
    else {
        return false;
    };
    body.corpse.take(slot).is_some()
}

/// It eats there a while, as hunters eat a kill.
pub(super) fn eat(mob: &mut Mob, tick: u64) {
    mob.doing = Doing::Eating {
        until: tick + EATING_FOR,
    };
}

/// What everyone sees it do while it eats.
pub(super) const EATING: (Busy, u32) = (Busy::Eat, EATING_FOR as u32);

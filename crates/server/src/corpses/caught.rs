//! An animal a snare or jaw trap caught in the wilderness (traps plan PR
//! 10): its body lies in the trap's cell with its parts to butcher, as one
//! killed there would.

use shared::butchery::{Condition, Corpse};
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::id::Id;
use shared::livestock::{Carcass, stage_of};
use shared::mob::wild_body;
use shared::spot::Spot;

use super::{Shown, lie};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Leaves the body of a `kind` caught (`id`, new) in cell `cell` of level
/// `index` of `site`, facing `heading`.
pub(crate) fn leave_caught(
    world: &mut ServerWorld,
    (site, index): (SiteId, u32),
    (id, kind): (Id, CreatureKind),
    (cell, heading): ((i64, i64), Heading),
) {
    let minutes = world.minutes().max(0.0) as u64;
    let (gender, appearance) = wild_body(id.seed(), kind);
    let corpse = Carcass::of_kind(kind).map(|animal| {
        let condition = Condition::of(&animal, id, gender, minutes);
        let coat = appearance.coat(kind).or_else(|| appearance.skin(kind));
        Corpse::new(&animal, id, kind.def().weight, condition).with_coat(coat)
    });
    let shown = Shown {
        kind,
        gender,
        appearance,
        stage: stage_of(kind, id, minutes),
        heading,
        void: false,
    };
    let at = Spot::middle_of(cell);
    lie((world, site, index), (id, at), shown, corpse, Vec::new());
}

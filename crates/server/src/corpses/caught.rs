//! An animal a snare or jaw trap caught in the wilderness (traps plan PR
//! 10): held there alive for `CATCH_LIVES_SECONDS`, then dead and spoiling,
//! for as long as the trap stays (owner, 2026-12-24). It has its parts to
//! butcher as one killed there would; taking the first kills it.

use shared::butchery::{Condition, Corpse};
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::id::Id;
use shared::livestock::{Carcass, stage_of};
use shared::mob::wild_body;
use shared::spot::Spot;
use shared::trap::CATCH_LIVES_SECONDS;

use super::{Shown, lie};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Leaves a `kind` caught (`id`, new) in cell `cell` of level `index` of
/// `site`, facing `heading`, in a trap that goes at `until` (seconds since
/// 1970).
pub(crate) fn leave_caught(
    world: &mut ServerWorld,
    (site, index): (SiteId, u32),
    (id, kind): (Id, CreatureKind),
    (cell, heading): ((i64, i64), Heading),
    until: u64,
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
    let level = world.site_mut(site).levels.get_mut(&index);
    if let Some(body) = level.and_then(|level| level.corpses.get_mut(&id)) {
        body.died += CATCH_LIVES_SECONDS;
        body.snared_until = Some(until);
    }
}

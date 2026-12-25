//! A player's blow with a coated weapon (ranged weapons plan PR 8): the hand
//! that struck (`Wielded::item_of`) wipes off one of its coating's hits, and
//! a cut or stab that harmed lets the poison into the mob (`wound_mob`).

use shared::coating::enters;
use shared::combat::{Swing, Wielded};
use shared::id::Id;

use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::{Harmer, MobHit, wound_mob};
use crate::storage::SiteId;

/// After `client`'s `swing` landed `hit` on mob `target` on `place`: whether
/// a coating was used (their inventory changed).
pub(super) fn after_blow(
    client: &mut Client,
    world: &mut ServerWorld,
    (place, position): (((SiteId, u32), u32), (i64, i64)),
    (target, swing, hit): (Id, &Swing, &MobHit),
    tick: u64,
) -> bool {
    let Some(weapon) = Wielded::item_of(&client.inventory, swing.off_hand) else {
        return false;
    };
    let Some(coating) = client.inventory.spend_coating(weapon) else {
        return false;
    };
    let damage = hit.struck.map(|struck| struck.damage);
    if hit.left > 0 && enters(damage, hit.harm) {
        let by = Harmer {
            id: client.entity_id(),
            position,
            kind: client.inventory.creature,
            member: None,
            struck: hit.struck,
            critical: false,
            how: shared::combat::HarmKind::Poison,
        };
        wound_mob(world, place.0, target, &coating, by, tick);
    }
    true
}

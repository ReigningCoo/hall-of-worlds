//! A player's blow ensnaring (blunt weapons plan PR 8): a chain or cord
//! weapon, a chain whip or a three-section staff winds round the mob it
//! struck, and a whip's lash wraps round it by a chance growing with the
//! weapon's skill (`BluntForm::snare`); either trips it round the legs or
//! slows it elsewhere, as bolas do (`ranged::bolas`). Not again while it is
//! still entangled, so blows don't keep it down.

use shared::combat::{Swing, Wielded};
use shared::id::Id;
use shared::item_form::ItemForm;
use shared::ranged::bolas;
use shared::rng::Seed;

use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::{MobHit, entangle_mob, entangled_mob, held_mob};
use crate::storage::SiteId;

/// After `client`'s `swing` landed `hit` on mob `target` on `place` at
/// `tick`: whether it ensnared it.
pub(super) fn after_blow(
    client: &Client,
    world: &mut ServerWorld,
    place: (SiteId, u32),
    (target, swing, hit): (Id, &Swing, &MobHit),
    tick: u64,
) -> bool {
    let weapon = Wielded::item_of(&client.inventory, swing.off_hand);
    let item = weapon.and_then(|id| client.inventory.find(id));
    let Some(Some(ItemForm::Blunt(form))) = item.map(|item| &item.form) else {
        return false;
    };
    let Some(snare) = form.snare() else {
        return false;
    };
    if hit.left == 0 || entangled_mob(world, place, target) {
        return false;
    }
    let skill = swing.weapon.attack_skill(client.inventory.creature);
    let chance = snare.per_mille(client.skill_now(skill));
    let (a, b) = target.0.as_u64_pair();
    let seed = Seed::new(tick).derive("ensnare");
    let roll = Seed::new(seed.at(&[a as i64, b as i64]))
        .rng()
        .range_u64(0, 1000);
    if roll >= chance {
        return false;
    }
    let Some((_, _, size)) = held_mob(world, place, target) else {
        return false;
    };
    let location = hit.struck.map(|struck| struck.part.location());
    entangle_mob(world, place, target, bolas(location, size, tick), tick)
}

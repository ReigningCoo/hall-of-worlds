//! Heal landing on its targets: Health restored by the caster's Healing
//! (`spell::heal_restores`). Whoever is healed is told, and the caster hears
//! of each.

use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::spell::heal_restores;
use shared::vitals::{Points, Vital};

use super::super::Client;
use super::caster::Caster;
use super::creatures::Present;
use crate::ServerWorld;
use crate::combat::health_left;
use crate::entities::heal_mob;
use crate::storage::SiteId;

/// Heals each target by `amount`, telling them and a player caster.
/// Whether anyone gained Health.
pub(super) fn heal_targets(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    (present, place): (&Present, Option<(SiteId, u32)>),
    targets: &[usize],
    amount: Points,
) -> bool {
    let tick = world.action_clock.ticks();
    let mut changed = false;
    for &index in targets {
        let id = present.ids[index];
        let healed = match present.players[index] {
            Some(player) => Some(heal_player(&mut clients[player], amount, tick)),
            None => place.and_then(|place| heal_mob(world, place, id, amount, tick)),
        };
        let Some((left, gained)) = healed else {
            continue;
        };
        changed |= gained;
        let target = (index != 0).then_some(id);
        tell_healed(clients, caster, target, amount, left);
    }
    changed
}

/// A player gains this much Health, and is told of it: how much they have
/// now, per mille, and whether they gained any.
fn heal_player(client: &mut Client, amount: Points, tick: u64) -> (u16, bool) {
    let limits = client.limits(tick);
    let before = client.sheet.vitals.at(Vital::Health, limits, tick);
    client
        .sheet
        .vitals
        .restore(Vital::Health, amount, limits, tick);
    client.unsaved = true;
    let gained = client.sheet.vitals.at(Vital::Health, limits, tick) > before;
    // Healing stanches a bleeding wound (combat feedback plan PR 5).
    if super::super::combat::stanch(client) {
        client.send_sheet(tick);
    }
    client.send_vitals(tick);
    (health_left(&client.sheet.vitals, limits, tick), gained)
}

/// Tells a player caster their spell healed `target` (`None`: themselves).
fn tell_healed(
    clients: &mut [Client],
    caster: &Caster,
    target: Option<Id>,
    amount: Points,
    left: u16,
) {
    let message = ServerMessage::AbilityLanded {
        who: None,
        target,
        landed: Landed::Healed { amount, left },
    };
    caster.tell(clients, &message);
}

/// How much `count` Heals from this caster restore.
pub(super) fn heal_amount(caster: &Caster, count: u32) -> Points {
    heal_restores(count, caster.skills())
}

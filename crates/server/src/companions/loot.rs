//! Taking gear back from one's own hireling (companions plan PR 13): only
//! while it lies knocked out, within reach, its gear shown to its owner
//! alone as if in a bag where it lies (`ground`'s `loot`), strangers seeing
//! nothing. What is taken costs morale by its worth against the wage, the
//! gift turned round with no cap, though never to 0 by this.

use shared::ability::Ability;
use shared::companion::morale_rules::gear_taken_fall;
use shared::ground::in_reach;
use shared::id::Id;
use shared::item::Item;
use shared::spot::Spot;

use super::leave::settle_changes;
use super::morale::own_hireling;
use crate::ServerWorld;
use crate::connections::Client;

/// One of the client's hirelings lying knocked out in their reach: who, where
/// it lies, and its gear, each with all in it.
pub(crate) struct Loot {
    pub(crate) who: Id,
    pub(crate) at: Spot,
    pub(crate) items: Vec<Item>,
}

/// The client's hirelings lying knocked out within their reach on their
/// level, holding something.
pub(crate) fn loot_here(client: &Client, world: &ServerWorld) -> Vec<Loot> {
    let Some(visit) = client.visit.as_ref() else {
        return Vec::new();
    };
    let (place, size, standing) = (visit.population(), client.size(), visit.spot());
    (client.companions.kept.iter())
        .map(|kept| kept.save.companion.id)
        .filter(|&who| own_hireling(client, who))
        .filter_map(|who| {
            let (items, at) = world.knocked_out_gear(place, who)?;
            let shown = in_reach(size, standing, at) && !items.is_empty();
            shown.then_some(Loot { who, at, items })
        })
        .collect()
}

/// Gear worth `copper` taken back from the client's hireling `who`: its
/// morale falls, never below 1 by this. `false` if the client has gone.
pub(crate) fn gear_taken(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
    copper: u64,
) -> bool {
    let place = client.visit.as_ref().map(|visit| visit.population());
    let found = (client.companions.kept.iter_mut().enumerate())
        .find(|(_, kept)| kept.save.companion.id == who);
    let Some((i, kept)) = found else {
        return true;
    };
    if let Some(gear) = place.and_then(|place| world.take_gear_change(place, who)) {
        kept.save.gear = Some(gear);
    }
    let companion = &mut kept.save.companion;
    let fall = gear_taken_fall(copper, companion.pay.wage);
    companion.morale.fall_keeping_one(fall);
    bevy::log::info!(
        "{} took gear worth {copper} copper back from companion {who:?}",
        client.in_log()
    );
    settle_changes(client, world, &[i])
}

/// Whether `ability` would be a blow at one of the client's own companions:
/// never allowed, its gear coming back only by looting it once knocked out.
pub(crate) fn at_own(client: &Client, ability: Ability, target: Option<Id>) -> bool {
    let hostile = matches!(
        ability,
        Ability::Attack | Ability::Kick | Ability::Bash | Ability::RangedAttack
    );
    hostile && target.is_some_and(|target| client.companions.ids().any(|id| id == target))
}

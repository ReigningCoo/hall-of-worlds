//! Harmful outcomes landing as Health lost (magic plan PR 11): fire, cold,
//! steam and harm (Heal reversed), by the caster's skill against each
//! target's Aura and Warding (`spell::resisted`). Fire does half to the wet
//! and dries them. A player's spells never take a player below 1 Health,
//! whether the caster, a group mate or not (`spell::spared_harm` as a
//! friend: there is no PvP); a mob's (mob combat abilities plan PR 4) harm
//! them as its blows do, by their difficulty, sparing only its friends, and
//! may kill them, at `MOB_HARM_PERCENT` of the harm (mob combat abilities
//! plan PR 5). Mobs die as by a blow. A player caster hears of each, and
//! a player harmed by someone else's spell hears of it too. Harming anyone
//! but themselves counts as fighting for a player caster (owner).

use shared::bonus::Cancel;
use shared::breath::sheltered;
use shared::combat::HarmKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::spell::{
    Effect, Outcome, Part, Side, WET, WET_FIRE, harm_before_resisting, resisted, spared_harm,
    spell_power,
};
use shared::vitals::{Points, Vital};

use super::super::Client;
use super::caster::Caster;
use super::effects::Landing;
use crate::ServerWorld;
use crate::combat::{Harm, health_left};
use crate::entities::harm_mob;

/// The share of its spells' harm a mob caster does, as a percentage: mobs
/// cast often, and at full harm one could kill a new character in a cast or
/// two (first guess, for the owner to try in play).
pub(crate) const MOB_HARM_PERCENT: u32 = 25;

/// `percent` of `points`.
pub(super) fn share(points: Points, percent: u32) -> Points {
    let share = u64::from(points.milli()) * u64::from(percent) / 100;
    Points(share.min(u64::from(u32::MAX)) as u32)
}

/// `count` of `outcome` harm each target. Whether any lost Health or was
/// dried.
pub(super) fn harm_targets(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    at: &Landing,
    targets: &[usize],
    (outcome, count): (Outcome, u32),
) -> bool {
    let skills = caster.skills();
    let before = harm_before_resisting(outcome, count, skills);
    let percent = match (&at.breath, caster.player()) {
        (Some(breath), _) => breath.percent,
        (None, Some(_)) => 100,
        (None, None) => MOB_HARM_PERCENT,
    };
    let before = share(before, percent);
    let power = spell_power(outcome, &caster.attributes, skills);
    let fire = outcome == Outcome::Part(Part::plain(Effect::Fire));
    let caster_id = caster.id;
    let (mut changed, mut fought) = (false, false);
    for &index in targets {
        let id = at.present.ids[index];
        let harm = resisted(before, power, at.present.resistances[index]);
        // Behind a shield, less of a breath.
        let harm = sheltered(before, harm, at.past_shield(index));
        let victim = at.present.players[index];
        let done = match victim {
            Some(player) => {
                // There is no PvP: a player's spell spares every player.
                let side = match caster.player() {
                    Some(_) => Side::Friend,
                    None => at.present.creatures[index].side,
                };
                let by = (harm, fire, caster_id, side);
                harm_player(&mut clients[player], world, by, at.tick)
            }
            None => {
                let by = caster.harmer();
                let place = at.place.map(|place| (place, at.index));
                place
                    .and_then(|place| harm_mob(world, place, id, harm, by, at.tick))
                    .map(|hit| (hit.harm, hit.left, false))
            }
        };
        let Some((harm, left, dried)) = done else {
            continue;
        };
        changed |= harm != Points::ZERO || dried;
        let target = (index != 0).then_some(id);
        fought |= target.is_some();
        if let Some(me) = caster.player() {
            tell_harmed(&mut clients[me], (None, target), harm, left);
        }
        // Another player harmed hears it as a blow on them.
        if let Some(player) = victim.filter(|&player| caster.player() != Some(player)) {
            tell_harmed(&mut clients[player], (Some(caster_id), None), harm, left);
        }
    }
    if fought {
        caster.in_combat(clients, at.tick);
    }
    changed
}

/// A player takes `harm` from a spell, half from fire while wet, which dries
/// them: never below 1 Health on `side` Caster or Friend (every player, for
/// a player's spell); otherwise (a mob's spell on its enemy, or one caught
/// in it) as much as their difficulty takes, and killed by the last of it.
/// The harm done, Health left per mille, and whether they were dried.
fn harm_player(
    client: &mut Client,
    world: &mut ServerWorld,
    (harm, fire, caster, side): (Points, bool, Id, Side),
    tick: u64,
) -> Option<(Points, u16, bool)> {
    let wet = fire && client.sheet.under_spell(WET, tick);
    let harm = if wet {
        Points((u64::from(harm.milli()) * WET_FIRE / 1000) as u32)
    } else {
        harm
    };
    let dried = wet && client.sheet.end_spell(WET);
    let limits = client.limits(tick);
    let health = client.sheet.vitals.at(Vital::Health, limits, tick);
    let harm = match side {
        Side::Caster | Side::Friend => harm,
        // Less on Easy, more on Hard and Ironman, as a blow.
        Side::Enemy | Side::Neutral => client.playing_on().harm_taken(harm),
    };
    let harm = spared_harm(harm, health, side);
    if harm != Points::ZERO {
        // Being hurt ends what it ends, as a blow does.
        client.cancel_effects(Cancel::Hurt, tick);
        let played = client.activity.played;
        client.sheet.vitals.hurt(harm, limits, tick, played);
    }
    let left = health_left(&client.sheet.vitals, limits, tick);
    if harm != Points::ZERO {
        let me = client.entity_id();
        world.harmed.push(Harm {
            id: me,
            harm,
            left,
            told: [Some(me), Some(caster)],
            struck: None,
            critical: false,
            how: HarmKind::Magic,
        });
    }
    client.unsaved = true;
    if harm != Points::ZERO && client.sheet.vitals.at(Vital::Health, limits, tick) == Points::ZERO {
        super::super::combat::killed(client, world, tick);
        return Some((harm, 0, dried));
    }
    client.send_sheet(tick);
    client.send_vitals(tick);
    Some((harm, left, dried))
}

/// Tells a player of a spell's harm: the caster that it harmed `target`
/// (`None`: themselves), or one harmed that `who` harmed them.
fn tell_harmed(
    client: &mut Client,
    (who, target): (Option<Id>, Option<Id>),
    harm: Points,
    left: u16,
) {
    client.link.send(&ServerMessage::AbilityLanded {
        who,
        target,
        landed: Landed::Hit {
            harm,
            left,
            struck: None,
            critical: false,
            kind: HarmKind::Magic,
        },
    });
}

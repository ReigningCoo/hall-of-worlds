//! A spell's first step landing: its Mana paid all at once, from a player's
//! sheet (told, and the tutorial's deed) or a mob's own Mana; or a fizzle,
//! costing nothing. And the skills a player's spell practised.

use bevy::prelude::*;
use shared::magic::PRACTICE_PER_CAST;
use shared::protocol::{Landed, ServerMessage};
use shared::skill::SkillId;
use shared::spell::spell_cost;
use shared::vitals::{Points, Vital};

use super::super::Client;
use super::Cast;
use super::caster::{Caster, Who};
use crate::ServerWorld;
use crate::entities::spend_mob_mana;

/// Pays the spell's Mana as its first step lands, telling a player caster.
/// Whether there was enough.
pub(super) fn pay(
    clients: &mut [Client],
    world: &mut ServerWorld,
    caster: &Caster,
    cast: &Cast,
    tick: u64,
) -> bool {
    let cost = spell_cost(&cast.spell, caster.skills());
    match caster.who {
        Who::Player(i) => pay_player(&mut clients[i], cast, cost, tick),
        Who::Mob(place) => {
            let paid = spend_mob_mana(world, place, caster.id, cost);
            debug!("{:?}'s spell landed for {cost:?} Mana: {paid}", caster.id);
            paid
        }
    }
}

/// A player pays `cost` Mana for `cast`, and is told.
fn pay_player(client: &mut Client, cast: &Cast, cost: Points, tick: u64) -> bool {
    let limits = client.limits(tick);
    let played = client.activity.played;
    if !client.sheet.vitals.spend_mana(cost, limits, tick, played) {
        return false;
    }
    client.unsaved = true;
    let whose = match cast.spell == shared::tutorial::given_spell() {
        true => shared::tutorial::Whose::Given,
        false => shared::tutorial::Whose::Own,
    };
    crate::quests::tutorial::deed(client, shared::tutorial::Deed::Cast(whose));
    let mana = client.sheet.vitals.at(Vital::Mana, limits, tick);
    debug!("A spell landed for {cost:?} Mana, {mana:?} left");
    client.send_vitals(tick);
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: cast.toward,
        landed: Landed::Cast,
    });
    true
}

/// Tells a player caster their spell fizzled: nothing paid.
pub(super) fn fizzle(clients: &mut [Client], caster: &Caster, target: Option<shared::id::Id>) {
    let message = ServerMessage::AbilityLanded {
        who: None,
        target,
        landed: Landed::Fizzled,
    };
    caster.tell(clients, &message);
}

/// Practises the skills an effect that did something leant on: its own and
/// the Form skills of the wheres that carried it, each at most once in 5
/// seconds (`Windows`), as Heal was. A player's, or a hireling's sheet
/// (companions' home plan PR 4); other mobs' skills come from their id
/// (`shared::grimoire`).
pub(super) fn practise(
    (clients, world): (&mut [Client], &mut crate::ServerWorld),
    caster: &Caster,
    skills: impl Iterator<Item = SkillId>,
    tick: u64,
) {
    let Some(i) = caster.player() else {
        if let super::caster::Who::Mob(place) = caster.who {
            world.practise_mob((place, caster.id), skills, (PRACTICE_PER_CAST, tick));
        }
        return;
    };
    let client = &mut clients[i];
    let played = client.activity.played;
    for skill in skills {
        let practice = client.learning.skills.take(skill, PRACTICE_PER_CAST, tick);
        client.sheet.skills.practise(skill, practice);
        client.sheet.skills.used(skill, played);
    }
    client.unsaved = true;
    client.send_sheet(tick);
}

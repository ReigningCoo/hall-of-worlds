//! A mob's breath coming out (dragons plan PR 2, `shared::breath`): everyone
//! in its cone but its friends takes what the spells' own effects do (`land`),
//! by its body rather than its magic, resisted as a spell's and less behind a
//! held shield; and the cells it reaches are lit, frozen or clouded as by a
//! spell. Everyone who sees some of it is told, to draw it.

use shared::breath::{Cone, breath_attributes, breather};
use shared::hit_location::Sector;
use shared::protocol::{BreathNews, ServerMessage};
use shared::spell::Side;
use shared::spot::Spot;
use shared::vitals::Points;

use super::super::Client;
use super::caster::Caster;
use super::creatures::{Present, present};
use super::effects::{BreathOn, Landing, land};
use super::seen::{along, sees};
use crate::ServerWorld;
use crate::entities::{Breathing, breath_past_mob};
use crate::storage::SiteId;

/// `breath` comes out on `place`: whether whoever drew it was still there.
pub(crate) fn breathe_out(
    clients: &mut [Client],
    world: &mut ServerWorld,
    place: (SiteId, u32),
    breath: Breathing,
) -> bool {
    let tick = world.action_clock.ticks();
    let home = (clients.iter())
        .find(|client| {
            let visit = client.visit.as_ref();
            visit.map(|visit| visit.population()) == Some(place)
        })
        .and_then(|client| client.world);
    let found = Caster::of_mob((world, home), place, breath.mob, &Default::default());
    let Some((mut caster, how)) =
        found.and_then(|caster| breather(caster.kind).map(|how| (caster, how)))
    else {
        return false;
    };
    caster.skills = breath.kind.skills(how.skill);
    caster.attributes = breath_attributes(&caster.attributes);
    caster.heading = breath.aim.heading;
    let Some(present) = present(clients, &caster, world, Some(place)) else {
        return false;
    };
    let Some(population) = world.populations.0.get(&place) else {
        return false;
    };
    let cone = Cone::of(&present.creatures[0].body, &breath.aim, &how);
    let level = population.level();
    let targets: Vec<usize> = (1..present.creatures.len())
        .filter(|&index| {
            let one = &present.creatures[index];
            one.side != Side::Friend && cone.catches(level, &one.body)
        })
        .collect();
    let cells = cone.cells(level, population.relief());
    let ends = cone.ends(level);
    let from = cone.mouth.at;
    tell_out(clients, &present, breath, (from, &ends));
    let mut past = vec![1000; present.creatures.len()];
    for &index in &targets {
        past[index] = match present.players[index] {
            Some(player) => {
                let client = &clients[player];
                let at = present.creatures[index].body.at;
                let sector = Sector::of(client.heading, at, from);
                client.defender(tick).breath_past_shield(sector)
            }
            None => breath_past_mob(world, place, present.ids[index], from),
        };
    }
    let mut at = Landing {
        present: &present,
        place: Some(place),
        index: caster.index,
        tick,
        cost: Points::ZERO,
        mana_left: 0,
        away: vec![breath.aim.heading; targets.len()],
        pull: vec![None; targets.len()],
        item: None,
        breath: Some(BreathOn {
            percent: breath.kind.harm_percent(),
            past,
        }),
    };
    let effects = breath.kind.effects();
    land(
        clients,
        &caster,
        world,
        &mut at,
        &effects,
        (&targets, &cells),
    );
    true
}

/// Tells each player who sees some of it: only the lines of it they see.
fn tell_out(
    clients: &mut [Client],
    present: &Present,
    breath: Breathing,
    (from, ends): (Spot, &[Spot]),
) {
    for player in present.players.iter().flatten().copied() {
        let client = &mut clients[player];
        let mut seen = ends.to_vec();
        seen.retain(|&end| along(from, end).any(|spot| sees(client, spot)));
        if seen.is_empty() {
            continue;
        }
        let news = BreathNews::Out {
            who: breath.mob,
            mouth: breath.mouth,
            kind: breath.kind,
            from,
            ends: seen,
        };
        client.link.send(&ServerMessage::Breath(news));
    }
}

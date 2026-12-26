//! Air knocking creatures away from where its where came from, and a vacuum
//! pulling them towards it, never further than beside whoever stands there
//! (owner) (magic plan PR 12): as far as the caster's Air
//! skill and the count say, shared out by each target's resistance as harm
//! is (`spell::resisted`), and as far as walls let (`spell::knocked_to`). A
//! player knocked is told where the server now has them, as after a refused
//! move. A trap where they end up may go off, as for a mob (owner).

use shared::facing::Heading;
use shared::spell::{Knock, effect_power, knock_units, knocked_to, pulled_units};
use shared::vitals::Points;

use super::super::Client;
use super::caster::Caster;
use super::effects::Landing;
use crate::ServerWorld;
use crate::entities::knock_mob;
use crate::sites::{moved, traps};

/// `count` Airs move each target, the way `knock` says. Whether any moved.
pub(super) fn knock_targets(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    at: &Landing,
    targets: &[usize],
    (knock, count): (Knock, u32),
) -> bool {
    let skills = caster.skills();
    let units = knock_units(count, skills);
    let power = effect_power(shared::spell::Effect::Air, &caster.attributes, skills);
    let mut changed = false;
    let mut landed = Vec::new();
    for (n, &index) in targets.iter().enumerate() {
        let resistance = at.present.resistances[index];
        let units = shared::spell::resisted(Points(units as u32), power, resistance).0;
        let away = at.away.get(n).copied().unwrap_or_default();
        let units = u64::from(units);
        let (heading, units) = match (knock, at.pull.get(n).copied().flatten()) {
            (Knock::Away, _) => (away, units),
            (Knock::In, Some(end)) => {
                let body = at.present.creatures[index].body;
                let heading = Heading::towards(body.at, end.0).unwrap_or(away);
                (heading, pulled_units(body.at, body.size, end, units))
            }
            // On the caster alone: a hop back.
            (Knock::In, None) => (Heading(away.0.wrapping_add(Heading::WEST.0)), units),
        };
        changed |= match at.present.players[index] {
            Some(player) => {
                let cell = |client: &Client| client.visit.as_ref().map(|visit| visit.position());
                let was = cell(&clients[player]);
                let knocked = knock_player(&mut clients[player], heading, units);
                if cell(&clients[player]) != was {
                    landed.push(player);
                }
                knocked
            }
            None => (at.place).is_some_and(|place| {
                knock_mob(world, place, at.present.ids[index], heading, units)
            }),
        };
    }
    // Once everyone is where they end up.
    for player in landed {
        traps::came_into(clients, player, world);
    }
    changed
}

/// Knocks a player `units` going `heading`, as far as walls let them go.
fn knock_player(client: &mut Client, heading: Heading, units: u64) -> bool {
    let size = client.inventory.creature.def().size;
    let Some(visit) = client.visit.as_ref() else {
        return false;
    };
    let from = visit.spot();
    let to = knocked_to(visit.cells(), size, from, heading, units);
    if to == from {
        return false;
    }
    moved(client, to);
    // `Position` puts the client right, after every move it has made.
    client.steps.last = Some(client.steps.done);
    true
}

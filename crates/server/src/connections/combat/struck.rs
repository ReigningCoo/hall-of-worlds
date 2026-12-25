//! A player struck by a mob: harmed, practising Defence, and perhaps killed.

use bevy::prelude::*;
use shared::bonus::{Cancel, Effect};
use shared::combat::{HarmKind, Struck};
use shared::creature::CreatureKind;
use shared::protocol::ServerMessage;
use shared::shield::Family;
use shared::vitals::{Points, Vital};

use super::super::{Action, Client};
use crate::ServerWorld;
use crate::combat::{Harm, health_left};

pub(crate) mod trapped;

/// The player takes this much harm from a creature of this kind (a critical
/// or not), practising
/// Defence (its shield's leaf when the shield blocked it), and is killed if it was the last of their Health. How much is left,
/// per mille.
pub(super) fn struck(
    client: &mut Client,
    world: &mut ServerWorld,
    (harm, at, shield): (Points, Option<Struck>, Option<Family>),
    (foe, critical): (CreatureKind, bool),
    tick: u64,
) -> u16 {
    if harm != Points::ZERO {
        // Being hurt ends what it ends, restoring counted up to the harm.
        client.cancel_effects(Cancel::Hurt, tick);
    }
    let limits = client.limits(tick);
    let played = client.activity.played;
    client.sheet.vitals.hurt(harm, limits, tick, played);
    client.practise(client.fighter().practised_defending(shield), foe, tick);
    let left = health_left(&client.sheet.vitals, limits, tick);
    if harm != Points::ZERO {
        let me = client.entity_id();
        world.harmed.push(Harm {
            id: me,
            harm,
            left,
            told: [Some(me), None],
            struck: at,
            critical,
            how: HarmKind::Blow,
        });
        // A cut or stab leaves blood under them (combat feedback plan PR 4).
        if let Some(visit) = &client.visit {
            let level = (visit.id(), visit.index());
            (world.blood).spill_struck(level, visit.spot(), (harm, at), tick);
        }
    }
    if client.sheet.vitals.at(Vital::Health, limits, tick) == Points::ZERO {
        killed(client, world, tick);
        return left;
    }
    client.send_sheet(tick);
    client.send_vitals(tick);
    left
}

/// Every tick: a deadly poison (fungi plan PR 6) has drained the last of
/// their Health, so they are killed as by a blow. Whether they were.
pub(crate) fn die_of_poison(client: &mut Client, world: &mut ServerWorld, tick: u64) -> bool {
    let limits = client.limits(tick);
    if !limits.restore.deadly || client.sheet.vitals.at(Vital::Health, limits, tick) != Points::ZERO
    {
        return false;
    }
    info!("{} died of poison", client.in_log());
    killed(client, world, tick);
    true
}

impl Client {
    /// Whether they were killed this tick: whatever else would have harmed
    /// them in it comes too late, as they are whole again and elsewhere.
    pub(in crate::connections) fn died_on(&self, tick: u64) -> bool {
        self.fight.died == Some(tick)
    }
}

#[cfg(test)]
impl Client {
    /// `killed`, for tests elsewhere.
    pub(crate) fn kill_for_test(&mut self, world: &mut ServerWorld, tick: u64) {
        killed(self, world, tick);
    }
}

/// Killed: their skills take their difficulty's rust, what it drops lies
/// under their body where they died (Hard and Ironman; `corpses::leave_player`
/// for where that can't be), then they are whole
/// again, told, and wake in their own bed at The Way Inn before the tick is
/// out (`sites::killed`). On Ironman they are deleted after this tick's blows
/// instead (`died_for_good`).
pub(in crate::connections) fn killed(client: &mut Client, world: &mut ServerWorld, tick: u64) {
    // Work under way is called off, and the client told, as when hurt; the
    // time owed for anything is forgotten with it.
    client.stop_collecting(tick);
    client.fight.pending = None;
    client.energy.forgive(tick, client.speed);
    client.fight.died = Some(tick);
    // A spell begun ends with them, so they can cast again.
    crate::connections::cast::stop(client);
    // Dying stanches a bleeding wound.
    super::bleed::stanch(client);
    // Steps not walked are answered with where they died, if no other map
    // follows.
    let unwalked = client.waiting.iter().filter_map(Action::number).next_back();
    let map = client.map;
    client.waiting.clear();
    client.served_at = None;
    // Dying ends everything bad on them (`bonus::Effect::ends_at_death`), what
    // is still to start too, so no poison can kill again.
    (client.sheet.effects.0).retain(|effect| !effect.ends_at_death());
    client.sheet.later.forget(Effect::ends_at_death);
    client.sheet.alcohol.revived();
    client.sheet.vitals.fill();
    client.unsaved = true;
    let difficulty = client.playing_on();
    client
        .sheet
        .skills
        .rust_for_hours(difficulty.rust_on_death());
    let permanent = difficulty.permanent_death();
    let dropped = client.inventory.drop_on_death(difficulty);
    if !dropped.is_empty() {
        info!(
            "{} dropped {} things on dying",
            client.in_log(),
            dropped.len()
        );
        // Under their body where they fell (combat feedback plan PR 6), or in
        // their own room if nothing would last there.
        crate::corpses::leave_player(client, world, dropped, permanent);
    }
    // Without what slowed them, and what they dropped.
    client.update_speed(tick);
    // Always: what they asked for and never had their turn at is still there.
    client.send_inventory();
    client.died_for_good = permanent;
    if !permanent {
        client.endgame.saved.deaths.died();
    }
    crate::sites::killed(client, world, permanent);
    if let Some(number) = unwalked.filter(|_| client.map == map) {
        client.steps.dealt_with(number);
    }
    client.send_sheet(tick);
    client.send_vitals(tick);
    client.link.send(&ServerMessage::Killed { permanent });
}

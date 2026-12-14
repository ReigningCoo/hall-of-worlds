//! A player caught by a trap (traps plan PR 4): what they bring against it
//! (`sites::TrapBody`), and its hit laid on them: harm as a blow's (less on
//! Easy, more on Hard and Ironman), bleeding, slowing and a coating's poison
//! as lasting effects, and a hold spending the energy it lasts, as a
//! paralysis does, so they can't move until it is over. A gas trap's spores
//! are laid on as a fungus handled is (`fungus_harm`, traps plan PR 8).

use shared::bonus::{Cancel, Effect, Source};
use shared::combat::HarmKind;
use shared::fungus::Guarded;
use shared::id::Id;
use shared::skill::SkillId;
use shared::trap::{DODGING, OBSERVATION};

use super::super::super::fungus_harm::{eater, recognises};
use shared::vitals::{Points, Vital};

use super::super::super::Client;
/// Traps' arrows fly as mobs' shots (traps plan PR 8).
pub(crate) use super::super::shoot::{TrapShot, loose_trap_shot};
use crate::ServerWorld;
use crate::combat::{Harm, health_left};
use crate::sites::traps::{TrapBody, TrapHit};

/// What `client` brings against a trap.
pub(crate) fn trap_body(client: &Client, tick: u64) -> TrapBody {
    let percent = |path| u32::try_from(client.skill_now(SkillId::find(path))).unwrap_or(100);
    TrapBody {
        id: client.entity_id(),
        attributes: client.sheet.attributes_with(&client.inventory.worn, tick),
        dodging: percent(DODGING),
        observation: percent(OBSERVATION),
        worn: client.inventory.worn.clone(),
        climbing: percent(CLIMBING),
        guarded: Guarded::of(&client.inventory),
        eater: eater(client, tick),
    }
}

/// Athletics › Climbing, for getting out of a pit.
const CLIMBING: &str = "athletics/climbing";

/// `hit` from trap `by` lies on `client` at `tick`: whether they live.
pub(crate) fn trap_player(
    client: &mut Client,
    world: &mut ServerWorld,
    (hit, by): (&TrapHit, Id),
    tick: u64,
) -> bool {
    for effect in hit.effects.iter().chain(&hit.hold) {
        lay_trap_effect(client, effect.clone(), tick);
    }
    if let Some((def, effects)) = &hit.spores {
        let known = recognises(client, def);
        let (sheet, situation) = client.sheet_and_situation();
        sheet.lay_on(effects.clone(), known, situation, tick);
        client.unsaved = true;
        client.refresh_attributes(tick);
    }
    let harm = client.playing_on().harm_taken(hit.harm);
    if harm == Points::ZERO {
        if !hit.is_nothing() {
            client.send_sheet(tick);
            client.send_vitals(tick);
        }
        return true;
    }
    client.cancel_effects(Cancel::Hurt, tick);
    let limits = client.limits(tick);
    let played = client.activity.played;
    client.sheet.vitals.hurt(harm, limits, tick, played);
    let left = health_left(&client.sheet.vitals, limits, tick);
    let me = client.entity_id();
    world.harmed.push(Harm {
        id: me,
        harm,
        left,
        told: [Some(me), None],
        struck: hit.struck,
        critical: false,
        how: HarmKind::Blow,
    });
    if let Some(visit) = &client.visit {
        let level = (visit.id(), visit.index());
        (world.blood).spill_struck(level, visit.spot(), (harm, hit.struck), tick);
    }
    if client.sheet.vitals.at(Vital::Health, limits, tick) == Points::ZERO {
        super::killed(client, world, tick);
        return false;
    }
    super::super::bleed::lay_bleeding(client, hit.bleed, by, tick);
    client.send_sheet(tick);
    client.send_vitals(tick);
    true
}

/// One lasting effect of a trap on `client`: a hold spends its energy.
pub(crate) fn lay_trap_effect(client: &mut Client, effect: Effect, tick: u64) {
    let holds = matches!(effect.source, Source::Entangled(tangle) if tangle.holds());
    let ticks = effect.end.unwrap_or(tick).saturating_sub(tick);
    let (sheet, situation) = client.sheet_and_situation();
    sheet.add_effect(effect, situation, tick);
    client.refresh_attributes(tick);
    client.update_speed(tick);
    if holds {
        let cost = u32::try_from(u64::from(client.speed) * ticks).unwrap_or(u32::MAX);
        client.energy.spend(tick, client.speed, cost);
    }
    client.unsaved = true;
}

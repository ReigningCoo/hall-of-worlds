//! Telling each player of the companions down the left of their screen
//! (`CompanionNews::Shown`): their own and their group mates', each with its
//! look, effects and whether it is knocked out, and their Health and Mana as
//! `ServerMessage::Vitals` with `who` (companions plan PR 3). Each companion's
//! state is noted by its owner's world (`note`); everyone is told once all
//! worlds have been kept (`tell_shown`), as mates may be on other worlds.

use shared::companion::{CompanionLook, CompanionNews, ShownCompanion};
use shared::protocol::ServerMessage;
use shared::vitals::VitalNow;

use super::Kept;
use super::look::look_of;
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::entities::companion::CompanionState;

/// How far, in thousandths of a point, Health or Mana may drift from what a
/// client works out from the last it was told before it is told again.
const DRIFT: i64 = 500;

/// Notes companion `kept`'s look (made once), state and whether its Health
/// and Mana must be told again, at `tick` in `world` (its owner's).
pub(super) fn note(kept: &mut Kept, world: &ServerWorld, tick: u64) {
    if kept.look.is_none() {
        kept.look = Some(look_of(world, &kept.save));
    }
    let id = kept.save.companion.id;
    let state = (world.companion_state(id, tick))
        .or_else(|| kept.held.as_ref().map(|mob| mob.companion_state(tick)));
    if let Some(state) = &state
        && kept.told.is_none_or(|told| drifted(told, state, tick))
    {
        kept.told = Some((state.health, state.mana, tick));
        kept.fresh = true;
    }
    kept.state = state;
}

/// Whether Health or Mana have changed from what was told at `told.2`,
/// beyond refilling as the client does by itself.
fn drifted(told: (VitalNow, VitalNow, u64), now: &CompanionState, tick: u64) -> bool {
    let ticks = tick.saturating_sub(told.2);
    let off = |was: VitalNow, is: VitalNow| {
        let guessed = i64::from(was.after(ticks).milli());
        (was.most, was.drain, was.restore, was.deadly) != (is.most, is.drain, is.restore, is.deadly)
            || (guessed - i64::from(is.value.milli())).abs() > DRIFT
    };
    off(told.0, now.health) || off(told.1, now.mana)
}

/// Tells every player playing of the companions down the left as they are
/// now, if that changed, and their Health and Mana when new to them or
/// changed.
pub(crate) fn tell_shown(clients: &mut [Client]) {
    for i in 0..clients.len() {
        if clients[i].phase != Phase::Playing {
            continue;
        }
        let shown = shown_to(clients, i);
        let fresh = shown.iter().map(|(_, fresh, _)| *fresh);
        let new = shown
            .iter()
            .map(|(shown, ..)| shown.clone())
            .collect::<Vec<_>>();
        let changed = new != clients[i].companions.shown;
        let due: Vec<ServerMessage> = (shown.iter().zip(fresh))
            .filter(|(_, fresh)| changed || *fresh)
            .filter_map(|((shown, _, vitals), _)| {
                let (health, mana) = (*vitals)?;
                let who = Some(shown.look.id);
                Some(ServerMessage::Vitals { who, health, mana })
            })
            .collect();
        let client = &mut clients[i];
        if changed {
            let news = CompanionNews::Shown(new.clone());
            client.link.send(&ServerMessage::Companion(news));
            client.companions.shown = new;
        }
        for message in due {
            client.link.send(&message);
        }
    }
    for client in clients.iter_mut() {
        client
            .companions
            .kept
            .iter_mut()
            .for_each(|kept| kept.fresh = false);
    }
}

/// One companion down the left, whether its Health and Mana are to be told
/// again, and them.
type Row = (ShownCompanion, bool, Option<(VitalNow, VitalNow)>);

/// What client `i` is shown: its own companions, then each mate's playing.
fn shown_to(clients: &[Client], i: usize) -> Vec<Row> {
    let owners = std::iter::once(i).chain(clients[i].mates().iter().filter_map(|&mate| {
        let playing = |c: &Client| c.phase == Phase::Playing && c.entity_id() == mate;
        clients.iter().position(playing)
    }));
    let mut rows = Vec::new();
    for owner in owners {
        let client = &clients[owner];
        rows.extend(
            client
                .companions
                .kept
                .iter()
                .filter_map(|kept| row(client, kept)),
        );
    }
    rows
}

/// A companion's row, once its look is known; none for one kept or waiting
/// at The Way Inn.
fn row(owner: &Client, kept: &Kept) -> Option<Row> {
    if kept.save.at_inn || kept.save.waiting {
        return None;
    }
    let mut look = kept.look.clone()?;
    look.companion = Some(CompanionLook {
        owner: owner.entity_id(),
        owner_name: owner.name.clone(),
        kind: kept.save.companion.kind,
        out: kept.save.out,
    });
    look.name = Some(kept.save.companion.name.clone());
    let state = kept.state.as_ref();
    let effects = state.map(|state| state.effects.clone()).unwrap_or_default();
    let vitals = state.map(|state| (state.health, state.mana));
    Some((ShownCompanion { look, effects }, kept.fresh, vitals))
}

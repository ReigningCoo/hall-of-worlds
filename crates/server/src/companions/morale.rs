//! Hirelings' and escortees' morale on the server (companions plan PR 11,
//! PR 14): what their
//! fights did (`entities::companion::MoraleEvent`: knocked out, a battle
//! won), being left at low Health, deeds done with them (a quest handed in, a
//! quest boss killed, a puzzle safety solved: `deed`), coins given as a gift
//! (`gift`) and their share of coins picked up (`picked_up`). Each changed is
//! told, and one whose morale has run out leaves (`leave.rs`).

use shared::companion::morale_rules::{
    LOW_HEALTH_FALL, LOW_HEALTH_PER_MILLE, LOW_HEALTH_SECONDS, gift_raise, knocked_out_fall,
};
use shared::companion::{CompanionKind, shares_of};
use shared::id::Id;

use super::Kept;
use super::leave::settle_changes;
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::companion::MoraleEvent;
use crate::storage::SiteId;

/// Action ticks a second.
const TICKS_A_SECOND: u64 = 20;

/// Whether this companion's morale moves: hirelings and those escorted
/// (pets keep theirs at the top).
fn moves(kept: &Kept) -> bool {
    kept.save.companion.kind.is_hireling()
}

/// Whether it is with its owner, up and neither kept nor waiting at The Way
/// Inn.
fn with_owner(kept: &Kept) -> bool {
    !kept.save.at_inn && !kept.save.waiting && !kept.save.out
}

/// Takes what the fights of the client's companions on their levels
/// (`placed`) did, and notes those left at low Health: the indices whose
/// morale changed.
pub(super) fn feel(
    client: &mut Client,
    world: &mut ServerWorld,
    placed: &[(Id, (SiteId, u32))],
    tick: u64,
) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, kept) in client.companions.kept.iter_mut().enumerate() {
        let id = kept.save.companion.id;
        let events = match placed.iter().find(|(one, _)| *one == id) {
            Some((_, place)) => world.take_morale_events(*place, id),
            None => Vec::new(),
        };
        if !moves(kept) {
            continue;
        }
        let before = kept.save.companion.morale;
        for event in events {
            let morale = &mut kept.save.companion.morale;
            match event {
                MoraleEvent::KnockedOut {
                    harm_per_mille,
                    owner_fighting,
                } => morale.fall(knocked_out_fall(harm_per_mille, owner_fighting)),
                MoraleEvent::BattleWon => morale.deed(),
            }
        }
        left_hurt(kept, tick);
        if kept.save.companion.morale != before {
            changed.push(i);
        }
    }
    changed
}

/// A hireling with its owner, up, with little Health left loses a little
/// morale every `LOW_HEALTH_SECONDS` it is left so.
fn left_hurt(kept: &mut Kept, tick: u64) {
    let low = with_owner(kept)
        && kept.state.as_ref().is_some_and(|state| {
            let most = u64::from(state.health.most.max(1));
            u64::from(state.health.value.milli()) / most < u64::from(LOW_HEALTH_PER_MILLE)
        });
    kept.low_since = match (low, kept.low_since) {
        (false, _) => None,
        (true, None) => Some(tick),
        (true, Some(since))
            if tick.saturating_sub(since) >= LOW_HEALTH_SECONDS * TICKS_A_SECOND =>
        {
            kept.save.companion.morale.fall(LOW_HEALTH_FALL);
            Some(tick)
        }
        (true, since) => since,
    };
}

/// A deed done together (a quest handed in, a quest boss killed, a puzzle
/// safety solved): every hireling with them, up, has its morale raised to the
/// top. `false` if the client has gone.
pub(crate) fn deed(client: &mut Client, world: &mut ServerWorld) -> bool {
    let mut changed = Vec::new();
    for (i, kept) in client.companions.kept.iter_mut().enumerate() {
        if moves(kept) && with_owner(kept) {
            let before = kept.save.companion.morale;
            kept.save.companion.morale.deed();
            if kept.save.companion.morale != before {
                changed.push(i);
            }
        }
    }
    settle_changes(client, world, &changed)
}

/// `copper` in coins was picked up: every hireling with them, up, is owed
/// its share (several never more than was picked up). `false` if the
/// client has gone.
pub(crate) fn picked_up(client: &mut Client, world: &mut ServerWorld, copper: u64) -> bool {
    let sharing: Vec<usize> = (client.companions.kept.iter().enumerate())
        .filter(|(_, kept)| kept.save.companion.is_paid() && with_owner(kept))
        .map(|(i, _)| i)
        .collect();
    let shares: Vec<u8> = (sharing.iter())
        .map(|&i| client.companions.kept[i].save.companion.pay.share)
        .collect();
    let mut changed = Vec::new();
    for (&i, part) in sharing.iter().zip(shares_of(copper, &shares)) {
        if part > 0 {
            client.companions.kept[i].save.companion.owe_share(part);
            changed.push(i);
        }
    }
    settle_changes(client, world, &changed)
}

/// Whether `who` is one of the client's own hirelings (not an escortee).
pub(crate) fn own_hireling(client: &Client, who: Id) -> bool {
    (client.companions.kept.iter()).any(|kept| {
        kept.save.companion.id == who && kept.save.companion.kind == CompanionKind::Hireling
    })
}

/// Whether `who` is one of the client's own hirelings or someone they
/// escort: those coins are given to as a gift.
pub(crate) fn own_follower(client: &Client, who: Id) -> bool {
    (client.companions.kept.iter()).any(|kept| kept.save.companion.id == who && moves(kept))
}

/// `copper` given to their own hireling `who` as a gift: its morale raised by
/// it against its wage, up to the gift cap. `false` if the client has gone.
pub(crate) fn gift(client: &mut Client, world: &mut ServerWorld, who: Id, copper: u64) -> bool {
    let found = (client.companions.kept.iter_mut().enumerate())
        .find(|(_, kept)| kept.save.companion.id == who && moves(kept));
    let Some((i, kept)) = found else {
        return true;
    };
    let companion = &mut kept.save.companion;
    let before = companion.morale;
    companion
        .morale
        .gift(gift_raise(copper, companion.gift_wage()));
    let changed = match companion.morale != before {
        true => vec![i],
        false => Vec::new(),
    };
    bevy::log::info!("{} gave companion {who:?} {copper} copper", client.in_log());
    client.unsaved = true;
    settle_changes(client, world, &changed)
}

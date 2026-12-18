//! Leading practised while a hireling is with its owner (companions plan
//! PR 12): once every `LEAD_TICKS` they have one along (kept at The Way Inn
//! doesn't count; knocked out does), the clock starting again whenever they
//! have none.

use shared::companion::CompanionKind;

use crate::connections::Client;

/// How long a hireling must be along for Leading to be practised once, in
/// action ticks: 2 minutes (owner, 2026-12-16).
pub(super) const LEAD_TICKS: u64 = 2 * 60 * 20;
/// How much practice it gives (Claude's first guess, as a training session's).
pub(super) const LEAD_PRACTICE: u32 = 20;

/// Counts the client's time with a hireling along, practising Leading each
/// `LEAD_TICKS`.
pub(super) fn practise_leading(client: &mut Client, tick: u64) {
    let along = (client.companions.kept.iter()).any(|kept| {
        kept.save.companion.kind.is_hireling() && !kept.save.at_inn && !kept.save.waiting
    });
    let since = &mut client.companions.led_since;
    if !along {
        *since = None;
        return;
    }
    let started = *since.get_or_insert(tick);
    if tick.saturating_sub(started) < LEAD_TICKS {
        return;
    }
    *since = Some(tick);
    let path = CompanionKind::Hireling.skill_path();
    crate::connections::tame::practise_animals(client, path, LEAD_PRACTICE, tick);
}

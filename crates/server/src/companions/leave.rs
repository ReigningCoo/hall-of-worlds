//! Telling a client of hirelings whose morale or pay changed (companions plan
//! PR 11), and letting go those whose morale has run out: they leave their
//! owner's service, as if dismissed, keeping whatever they were given.

use shared::companion::CompanionNews;
use shared::protocol::ServerMessage;

use super::tell::{tell_all, tell_changed};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::Mob;

/// Companions `changed` (indices into the client's) are saved and told, and
/// any whose morale is gone leave. `false` if the client has gone.
pub(super) fn settle_changes(
    client: &mut Client,
    world: &mut ServerWorld,
    changed: &[usize],
) -> bool {
    if changed.is_empty() {
        return true;
    }
    client.unsaved = true;
    let mut gone = Vec::new();
    for &i in changed {
        let Some(kept) = client.companions.kept.get(i) else {
            continue;
        };
        let save = kept.save.clone();
        // Someone escorted at 0 sets off home, its quest failing: that is
        // `quests::escort`'s to see to (PR 14).
        let escorted = save.companion.kind == shared::companion::CompanionKind::Escort;
        if save.companion.morale.is_gone() && !escorted {
            gone.push(i);
        } else if !tell_changed(client, world, &save) {
            return false;
        }
    }
    gone.sort_unstable();
    for &i in gone.iter().rev() {
        let mut kept = client.companions.kept.remove(i);
        let save = kept.save;
        let who = save.companion.id;
        // Coins it had fetched are its owner's.
        let mut coins = (kept.held.as_mut()).map_or_else(Vec::new, Mob::take_fetched);
        coins.extend(world.take_fetched(who));
        let _ = crate::connections::hand_to_receive_box(client, coins);
        world.take_escortee(who);
        bevy::log::info!(
            "{}'s companion {who:?} left, its morale gone",
            client.in_log()
        );
        let name = save.companion.name;
        if !client
            .link
            .send(&ServerMessage::Companion(CompanionNews::Left { who, name }))
        {
            return false;
        }
    }
    gone.is_empty() || tell_all(client, world)
}

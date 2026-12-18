//! Waiting at The Way Inn (companions' home plan PR 1): stepping into the
//! Hall or the inn sends everyone with a character to their own rooms
//! there (`CompanionSave::waiting`), needing no bed and not kept (no
//! retainer); stepping out onto a planet brings them back beside them.
//! Escortees never wait: they stay behind at the World Gate (`escort`).

use shared::companion::CompanionKind;

use crate::connections::Client;

/// Whether the client is in the Hall of Worlds or The Way Inn, where their
/// companions wait for them.
pub(super) fn at_home(client: &Client) -> bool {
    match &client.visit {
        Some(visit) => visit.id().is_inn(),
        None => client.character.hall.is_some(),
    }
}

/// Sets every companion with the client waiting while they are in the Hall
/// or the inn, and back with them anywhere else. Whether any changed.
pub(super) fn wait_or_rejoin(client: &mut Client) -> bool {
    let home = at_home(client);
    let mut changed = false;
    for kept in &mut client.companions.kept {
        let save = &mut kept.save;
        let waits = home && !save.at_inn && save.companion.kind != CompanionKind::Escort;
        if save.waiting != waits {
            save.waiting = waits;
            changed = true;
        }
    }
    if changed {
        let doing = if home {
            "wait at the inn"
        } else {
            "rejoin them"
        };
        bevy::log::info!("{}'s companions {doing}", client.in_log());
        client.unsaved = true;
    }
    changed
}

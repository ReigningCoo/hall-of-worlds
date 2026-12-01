//! The cleaners' side in the world (inn folk plan PR 3): where things lie on
//! an instance's ground floor for them to clear, taking away what they
//! cleared (destroyed, as `litter.rs` does after its two minutes, which
//! stays as a fallback), and telling everyone on the floor its mess marks
//! whenever they change (`ServerMessage::InnMess`).

use shared::inn::GROUND;
use shared::protocol::ServerMessage;

use super::Folk;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

impl Folk {
    /// Notes the cells with things lying on them on `place` now (the ground
    /// floor's rooms are all public), for the cleaners.
    pub(super) fn find_bags(&mut self, world: &mut ServerWorld, place: (SiteId, u32)) {
        self.tidy.bags.clear();
        if let Some(level) = world.site(place.0).levels.get(&place.1) {
            for spot in level.ground.0.keys() {
                let cell = spot.cell();
                if !self.tidy.bags.contains(&cell) {
                    self.tidy.bags.push(cell);
                }
            }
        }
    }

    /// Takes away everything lying on the cells the cleaners cleared since.
    pub(super) fn take_cleared(&mut self, world: &mut ServerWorld, place: (SiteId, u32)) {
        if self.tidy.cleared.is_empty() {
            return;
        }
        let cleared = std::mem::take(&mut self.tidy.cleared);
        if let Some(level) = world.site(place.0).levels.get_mut(&place.1) {
            level
                .ground
                .0
                .retain(|spot, _| !cleared.contains(&spot.cell()));
        }
    }
}

/// Tells everyone on an inn instance's ground floor its mess marks when they
/// have changed since, or they have just come onto it (the client forgets
/// them on changing level).
pub(crate) fn share_inn_mess(clients: &mut [Client], world: &ServerWorld) {
    for client in clients.iter_mut() {
        let Some(visit) = &client.visit else {
            continue;
        };
        let place = (visit.id(), visit.index());
        let folk = match place {
            (SiteId::InnInstance(_), GROUND) => world.populations.3.0.get(&place),
            _ => None,
        };
        let Some(folk) = folk else {
            client.inn.mess_told = None;
            continue;
        };
        let told = Some((place, folk.tidy.version));
        if client.inn.mess_told != told {
            client.inn.mess_told = told;
            let _ = (client.link).send(&ServerMessage::InnMess(folk.tidy.mess.clone()));
        }
    }
}

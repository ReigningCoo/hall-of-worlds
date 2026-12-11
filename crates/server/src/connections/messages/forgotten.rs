//! Putting players out of sites their world has just forgotten.

use crate::ServerWorld;
use crate::connections::Client;
use crate::sites;

/// Puts anyone but client `i` (who did the forgetting, and has been dealt with) out of any
/// site of its world just forgotten: what they are on is no longer that site.
pub(super) fn put_out_of_forgotten_sites(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
) {
    let forgotten = world.take_forgotten();
    if forgotten.is_empty() {
        return;
    }
    let clients_world = clients[i].world;
    for (j, other) in clients.iter_mut().enumerate() {
        let inside = other.world == clients_world
            && other
                .visit
                .as_ref()
                .is_some_and(|visit| forgotten.includes(visit.id()));
        if j != i && !other.gone && inside && !sites::put_out(other, world) {
            other.disconnect(world);
        }
    }
}

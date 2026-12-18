//! Where hireling `i` works from (`connections::stand::Stand`): beside
//! what it was sent to on its owner's level, facing it; kept or waiting at
//! The Way Inn, nowhere on a level (cold, no bench, nothing in reach).

use shared::creature::Size;
use shared::facing::Heading;
use shared::spot::Spot;

use super::run::Place;
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::stand::Stand;

/// Hireling `i`'s stand at `place`, as big as `size`; `None` if it isn't
/// at work on its owner's level.
pub(super) fn stand_of<'a>(
    client: &'a Client,
    world: &ServerWorld,
    (i, place): (usize, Place),
    size: Size,
) -> Option<Stand<'a>> {
    let who = client.companions.kept[i].save.companion.id;
    let (visit, spot, heading) = match place {
        Place::Here(level) => {
            let (spot, heading, _) = world.at_work(level, who)?;
            (client.visit.as_ref(), spot, heading)
        }
        Place::Away => (None, Spot::default(), Heading::default()),
    };
    Some(Stand {
        visit,
        spot,
        heading,
        size,
        world_position: client.world_position(),
    })
}

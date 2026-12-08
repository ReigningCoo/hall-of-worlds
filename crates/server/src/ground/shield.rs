//! Shields set on the ground and taken up again (shields plan PR 8, owner
//! 2026-12-01). Dropping a held shield sets it standing just in front of the
//! player, facing their way, a pile of its own (`ground::Load::Shield`); taking
//! one up, anyone may. Each takes `PLACING_TICKS` as a wind-up
//! (`combat::Act::Shield`): meanwhile no shield guards them (`Client::fighter`)
//! and they can't act, and moving calls it off (`ClientMessage::CancelAbility`).
//! Nothing moves until it lands.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Holder, ItemKind, Rotation};
use shared::protocol::{Busy, ServerMessage, ShieldNews};
use shared::shield::{PLACING_TICKS, PlacedShield};
use shared::spot::Spot;
use shared::wear::WearAt;

use super::GroundAction;
use super::bags::{level_mut, standing_at};
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::connections::Client;
use crate::storage::SiteId;

/// A shield set down or taken up, waiting for its wind-up to land.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ShieldMove {
    /// The held shield set on the ground.
    Place(Id),
    /// A shield standing on the ground taken into a grid.
    Take {
        item: Id,
        to: Holder,
        x: u8,
        y: u8,
        rotation: Rotation,
    },
    /// A shield standing on the ground taken straight into the hand (or worn).
    Wear { item: Id, at: WearAt },
}

impl ShieldMove {
    fn item(self) -> Id {
        match self {
            Self::Place(item) | Self::Take { item, .. } | Self::Wear { item, .. } => item,
        }
    }

    /// The ground action it lands as.
    fn action(self) -> GroundAction {
        match self {
            Self::Place(item) => GroundAction::Drop { item, part: None },
            Self::Take {
                item,
                to,
                x,
                y,
                rotation,
            } => GroundAction::Take {
                item,
                to,
                x,
                y,
                rotation,
            },
            Self::Wear { item, at } => GroundAction::Wear { item, at },
        }
    }
}

/// What a ground action asks of a shield that takes time: dropping one held
/// in a hand, or taking up one standing on the ground. `None` for the rest.
fn shield_move(
    client: &Client,
    world: &mut ServerWorld,
    action: &GroundAction,
) -> Option<ShieldMove> {
    match *action {
        GroundAction::Drop { item, part: None } => {
            let held = (client.inventory.worn.iter()).find(|one| one.id == item)?;
            (held.kind == ItemKind::Shield && held.is_held()).then_some(ShieldMove::Place(item))
        }
        GroundAction::Take {
            item,
            to,
            x,
            y,
            rotation,
        } => standing(client, world, item).then_some(ShieldMove::Take {
            item,
            to,
            x,
            y,
            rotation,
        }),
        GroundAction::Wear { item, at } => {
            standing(client, world, item).then_some(ShieldMove::Wear { item, at })
        }
        _ => None,
    }
}

/// Whether `item` is a shield standing on the ground of the player's level.
fn standing(client: &Client, world: &mut ServerWorld, item: Id) -> bool {
    let Some((site, index, _)) = standing_at(client) else {
        return false;
    };
    let level = world.site(site).levels.get(&index);
    let mut lying = level
        .into_iter()
        .flat_map(|level| level.ground.values().flatten());
    lying.any(|one| one.id == item && one.placed_heading().is_some())
}

/// Begins setting down or taking up a shield, if that is what `action` is:
/// whether the client is still there and what it cost, or `None` to do the
/// action as usual. Refused while something else winds up.
pub(super) fn begin(
    client: &mut Client,
    world: &mut ServerWorld,
    action: &GroundAction,
) -> Option<(bool, u32)> {
    let shield = shield_move(client, world, action)?;
    if client.winding_up().is_some() {
        warn!("Refused {action:?}: already winding up");
        return Some((true, 0));
    }
    let tick = world.action_clock.ticks();
    client.wind_up(Pending {
        target: client.entity_id(),
        act: Act::Shield(shield),
        lands_at: tick + PLACING_TICKS,
    });
    let news = ShieldNews::Started {
        item: shield.item(),
        placing: matches!(shield, ShieldMove::Place(_)),
        takes: PLACING_TICKS as u32,
    };
    // As long as it takes, so the player acts again once it lands.
    let cost = (PLACING_TICKS * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    // Their inventory as it still is: the client guessed it gone.
    client.ground_told.again = true;
    let sent = client.send_inventory()
        && client.link.send(&ServerMessage::Shield(news))
        && client.tell_busy(Busy::SetDown, PLACING_TICKS as u32);
    Some((sent, cost))
}

/// Its wind-up over: the shield set down or taken up, if it still can be.
/// `false` if the client has gone.
pub(crate) fn land(client: &mut Client, world: &mut ServerWorld, shield: ShieldMove) -> bool {
    let done = match shield {
        ShieldMove::Place(item) => place(client, world, item),
        _ => {
            let (stayed, done) = super::act_now(client, world, shield.action());
            if !stayed {
                return false;
            }
            done.is_some()
        }
    };
    let news = if done {
        ShieldNews::Done
    } else {
        ShieldNews::CalledOff
    };
    client.link.send(&ServerMessage::Shield(news))
}

/// Sets the held shield `item` standing in front of the player, facing their
/// way. Whether it was.
fn place(client: &mut Client, world: &mut ServerWorld, item: Id) -> bool {
    let Some((.., at)) = standing_at(client) else {
        return false;
    };
    let held = (client.inventory.worn.iter()).any(|one| one.id == item && one.is_held());
    if !held || !client.may_take_off(item) {
        return false;
    }
    let tick = world.action_clock.ticks();
    let dropping = |after: &mut shared::item::Inventory| drop(after.hand_over(item));
    if !client.change_allowed(dropping, tick) {
        return false;
    }
    let Some(shield) = client.inventory.hand_over(item) else {
        return false;
    };
    let heading = client.heading;
    let ahead = PlacedShield::set_at(at, client.size(), heading);
    // In front of them, unless that is in a wall: then at their feet.
    let open = (client.visit.as_ref()).is_some_and(|visit| {
        let (x, y) = ahead.cell();
        ahead.cell() == at.cell() || visit.cells().is_walkable(x, y)
    });
    let spot = if open { ahead } else { at };
    let Some(level) = level_mut(world, client) else {
        return false;
    };
    // A pile of its own: never joined, nor joining another at that very spot.
    let mut spot = spot;
    while level.ground.contains_key(&spot) {
        spot = Spot::new(spot.x + 1, spot.y);
    }
    level
        .ground
        .insert(spot, vec![shield.placed(Some(heading))]);
    client.unsaved = true;
    client.update_speed(tick);
    client.ground_told.again = true;
    client.send_inventory();
    true
}

/// Every shield standing on the ground of a site's level, where it stands,
/// for shots to meet (`combat::placed_block`).
pub(crate) fn placed_on(
    world: &mut ServerWorld,
    (site, index): (SiteId, u32),
) -> Vec<(Spot, PlacedShield)> {
    let Some(level) = world.site(site).levels.get(&index) else {
        return Vec::new();
    };
    (level.ground.iter())
        .flat_map(|(&at, items)| items.iter().map(move |item| (at, item)))
        .filter_map(|(at, item)| Some((at, PlacedShield::of(item)?)))
        .collect()
}

//! Coming to one of the inn's folk: a click or tap on them talks to them at
//! once if they are within reach, or else walks up to them first
//! (`player::Approach`), asking once there. Garrick, the cook, the barkeep
//! and the rest are `common::Clickable` for this (`entities`). Accept and
//! Complete go the same way (`ask_folk`), as Garrick wanders off.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ClientMessage, InnAsk, QuestAsk};
use shared::spot::Spot;

use super::state::{APPROACH, Asking, InnTalks, Pending, near_folk};
use crate::common::{ClickMode, Occupied, Other, SpotPosition};
use crate::connection::ToServer;
use crate::player::{Approach, Approached, Player};
use crate::view3d::ClickedToken;

/// One of the folk clicked some other way than on their token (the debug
/// API).
#[derive(Message, Clone, Copy, Debug)]
pub(in crate::talk) struct FolkClicked(pub(in crate::talk) Id);

fn send(asks: Vec<InnAsk>, to_server: &mut MessageWriter<ToServer>) {
    for ask in asks {
        to_server.write(ToServer(ClientMessage::Quest(QuestAsk::Inn(ask))));
    }
}

/// Asks `mob` (standing at `at`) these things: at once within reach, else
/// once walked up to them.
pub(in crate::talk) fn ask_folk(
    (mob, at): (Id, Spot),
    from: Spot,
    asks: Vec<InnAsk>,
    (asking, approach, to_server): (
        &mut Asking,
        &mut MessageWriter<Approach>,
        &mut MessageWriter<ToServer>,
    ),
) {
    if near_folk(from, at) {
        asking.0 = None;
        send(asks, to_server);
    } else {
        let going = Approach::new(mob, APPROACH);
        asking.0 = Some(Pending {
            mob,
            walk: going.number,
            reached: false,
            asks,
        });
        approach.write(going);
    }
}

/// A click or tap on one of the folk: talking at once within reach, else
/// walking up to them.
#[allow(clippy::too_many_arguments)]
pub(in crate::talk) fn follow_click(
    (clicked, mode): (Res<ClickedToken>, Res<ClickMode>),
    mut asked: MessageReader<FolkClicked>,
    folk: Query<(Entity, &Other, &SpotPosition), With<Occupied>>,
    player: Single<&SpotPosition, With<Player>>,
    mut asking: ResMut<Asking>,
    mut approach: MessageWriter<Approach>,
    mut to_server: MessageWriter<ToServer>,
) {
    let asked = asked.read().last().map(|&FolkClicked(id)| id);
    let on_token = clicked.0.and_then(|entity| folk.get(entity).ok());
    let by_id = asked.and_then(|id| folk.iter().find(|(_, other, _)| other.id == id));
    let Some((_, other, at)) = on_token.or(by_id) else {
        return;
    };
    if *mode != ClickMode::Normal {
        return;
    }
    let asks = vec![InnAsk::Talk { mob: other.id }];
    let ways = (&mut *asking, &mut approach, &mut to_server);
    ask_folk((other.id, at.0), player.0, asks, ways);
}

/// The walk up to them ended: within reach, the asks go next frame; given
/// up or called off, they are forgotten. Either way their panel is as though
/// opened from where the player is now, so it stays until the answer comes,
/// or for asking again, however far they had wandered.
pub(in crate::talk) fn on_approached(
    mut approached: MessageReader<Approached>,
    mut asking: ResMut<Asking>,
    player: Single<&SpotPosition, With<Player>>,
    mut open: ResMut<InnTalks>,
) {
    for &Approached {
        target,
        number,
        reached,
    } in approached.read()
    {
        // (Not one that asking them again took the place of.)
        let Some(pending) = asking.0.as_mut().filter(|p| p.walk == number) else {
            continue;
        };
        if let Some(talk) = open.of(target) {
            talk.opened_at = player.0.cell();
        }
        if reached {
            pending.reached = true;
        } else {
            asking.0 = None;
        }
    }
}

/// Sends the asks a frame after coming within reach.
pub(in crate::talk) fn ask_when_near(
    mut asking: ResMut<Asking>,
    mut to_server: MessageWriter<ToServer>,
) {
    if asking.0.as_ref().is_some_and(|pending| pending.reached)
        && let Some(pending) = asking.0.take()
    {
        send(pending.asks, &mut to_server);
    }
}

#[cfg(test)]
mod tests;

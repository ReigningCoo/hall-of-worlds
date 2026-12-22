//! What the server's news about the world sounds like (sound effects plan PR
//! 4): a door that stays shut (a locked rattle), a tree chopped at or
//! falling, a plant picked, a part taken from a corpse, coins changing hands
//! in a trade. Each played where it happened, quietened by distance: these
//! are things the player sees or does.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ButcherNews, PickNews, ServerMessage, TradeEnd, TradeNews};

use crate::common::{Other, SoundCue, SpotPosition};
use crate::connection::FromServer;
use crate::player::Player;

use super::own_steps::cells_of;

/// `TreeChopped`'s `done` once a tree is down, per mille.
const FELLED: u16 = 1000;

/// Where a sound from the news was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Made {
    /// At this cell of the level.
    Cell(i64, i64),
    /// Where someone stands: the player (`None`) or another seen.
    By(Option<Id>),
    /// Nowhere in particular (coins counted out in a trade).
    Nowhere,
}

/// The sound a message from the server makes, if any: its key and where.
pub(super) fn news_sound(message: &ServerMessage) -> Option<(&'static str, Made)> {
    let sound = match message {
        &ServerMessage::DoorRefused { x, y, locked } => {
            let key = if locked { "door.locked" } else { "door.stuck" };
            (key, Made::Cell(x, y))
        }
        &ServerMessage::TreeChopped { x, y, done } => {
            let key = if done >= FELLED {
                "tree.fall"
            } else {
                "tree.chop"
            };
            (key, Made::Cell(x, y))
        }
        ServerMessage::Pick(news) => {
            let (key, x, y) = match *news {
                PickNews::Picked { x, y, .. } => ("pick.herb", x, y),
                PickNews::PickedFruit { x, y, .. } => ("pick.fruit", x, y),
                PickNews::PickedVegetable { x, y, .. } => ("pick.vegetable", x, y),
                PickNews::PickedFungus { x, y, .. } => ("pick.fungus", x, y),
                PickNews::Started { .. } | PickNews::Refused { .. } => return None,
            };
            (key, Made::Cell(x, y))
        }
        ServerMessage::Butcher(ButcherNews::Taken { .. }) => ("butcher.taken", Made::By(None)),
        ServerMessage::Trade(TradeNews::Ended { why, .. }) => match why {
            TradeEnd::Completed { paid, .. } if *paid != 0 => ("trade.coins", Made::Nowhere),
            TradeEnd::Exchanged => ("trade.exchange", Made::Nowhere),
            _ => return None,
        },
        _ => return None,
    };
    Some(sound)
}

/// Where the player and those seen stand.
pub(super) type Standing<'w, 's> =
    Query<'w, 's, (&'static SpotPosition, Option<&'static Other>, Has<Player>)>;

/// Where someone stands on the level, in cells: the player (`None`) or the
/// one seen with that id.
pub(super) fn place_of(who: Option<Id>, standing: &Standing) -> Option<Vec3> {
    (standing.iter())
        .find(|(_, other, player)| match who {
            None => *player,
            Some(id) => other.is_some_and(|other| other.id == id),
        })
        .map(|(at, ..)| cells_of(at.0))
}

/// Plays each sound the server's news makes.
pub(super) fn take_news(
    mut from_server: MessageReader<FromServer>,
    standing: Standing,
    mut cues: MessageWriter<SoundCue>,
) {
    for FromServer(message) in from_server.read() {
        let Some((key, made)) = news_sound(message) else {
            continue;
        };
        let cue = match made {
            Made::Cell(x, y) => SoundCue::at(key, Vec3::new(x as f32, y as f32, 0.0)),
            Made::By(who) => match place_of(who, &standing) {
                Some(at) => SoundCue::at(key, at),
                None => continue,
            },
            Made::Nowhere => SoundCue::plain(key),
        };
        cues.write(cue);
    }
}

//! Talking at town doors: clicking one opens a panel named for who is behind
//! it, with the quests they have (taking and handing them in), walking there
//! first if the player isn't beside it; a shop's panel always opens, with
//! a Trade button opening the trade window (`trade`) on it. A town Inn's or
//! Tavern's has a Hirelings tab: its board of hirelings, hired from there. The Way Inn's
//! folk are talked to the same way, clicking them (`inn`). What there is comes from the server, which only
//! tells someone in reach. See `docs/context/client/talk.md`.

use bevy::prelude::*;

use crate::common::{FabSystems, PointerSystems};
use crate::dom::DomInput;
use crate::player::PlayerSystems;

// Split into files (`cargo xtask lint` keeps files small).
mod close;
mod detail;
mod door_fab;
mod hirelings;
mod hirelings_page;
mod hiring;
mod inn;
mod input;
mod markup;
mod news;
mod open;
mod quests_page;
mod spawn;
mod state;
mod stock;
mod words;

use close::{close_on_escape, close_when_left};
use hiring::Hiring;
use open::{change_of_mind, follow_clicked_door, open_on_arrival};
use state::{Heading, Keepers, OpenTalk, OpenTalks, beside, front_of, key_of};
use stock::read_server;

/// To the left, leaving the player in view.
const AT: Vec2 = Vec2::new(40.0, 120.0);
/// How far along each panel open already puts the next.
const NEXT_AT: Vec2 = Vec2::new(36.0, 36.0);

pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OpenTalks>()
            .init_resource::<Heading>()
            .init_resource::<Keepers>()
            .init_resource::<door_fab::TradeHeading>()
            .add_systems(
                PreUpdate,
                close_on_escape
                    .after(PointerSystems)
                    .before(DomInput::Front),
            )
            // After the steps there have gone, so the server has the player at it.
            .add_systems(PostUpdate, (open_on_arrival, door_fab::trade_on_arrival))
            .add_plugins(inn::add)
            .add_systems(
                Update,
                (
                    (
                        door_fab::change_of_mind,
                        door_fab::take_chosen,
                        change_of_mind,
                        follow_clicked_door,
                    )
                        .chain()
                        .in_set(PlayerSystems::Input),
                    door_fab::find_shops.in_set(FabSystems::Find),
                    door_fab::offer_door.in_set(FabSystems::Answer),
                    (
                        read_server,
                        news::read_quest_news,
                        input::read_events,
                        quests_page::show_pages,
                    )
                        .chain()
                        // A panel opened this frame isn't spawned until its
                        // commands run, and `close_when_left` forgets a panel
                        // that doesn't exist.
                        .after(close_when_left),
                    close_when_left.after(PlayerSystems::Travel),
                ),
            );
    }
}

#[cfg(test)]
mod tests;

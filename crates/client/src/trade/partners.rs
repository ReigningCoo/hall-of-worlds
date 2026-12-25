//! Who can be traded with now (`common::TradePartners`), worked out every
//! frame whether the window is open or not, so chat's `/trade` finds the same
//! people the dropdown lists: players, shops, NPCs, each nearest first.

use bevy::prelude::*;

use super::people::{Seen, people_near};
use super::shops::shops_near;
use super::state::TradeWindow;
use crate::common::companions::OwnCompanions;
use crate::common::{
    Companioned, CurrentDungeon, HoverName, Other, SpotPosition, TradePartners, Trading, Wording,
};
use crate::player::Player;
use shared::companion::CompanionKind;

pub(super) fn list_partners(
    player: Query<&SpotPosition, With<Player>>,
    others: Query<(&Other, &SpotPosition, &HoverName, Has<Companioned>)>,
    (dungeon, wording): (Res<CurrentDungeon>, Res<Wording>),
    (window, trading): (Res<TradeWindow>, Res<Trading>),
    (mut partners, own): (ResMut<TradePartners>, Res<OwnCompanions>),
) {
    let Ok(player) = player.single() else {
        if !partners.list.is_empty() {
            partners.list.clear();
        }
        return;
    };
    let seen: Vec<Seen> = (others.iter())
        .map(|(other, at, name, companion)| Seen {
            id: other.id,
            kind: other.kind,
            feeling: other.feeling,
            player: other.player,
            never_trades: other.never_trades,
            own_pet: (own.get(other.id))
                .is_some_and(|one| one.companion.kind == CompanionKind::Pet),
            anothers: companion && own.get(other.id).is_none(),
            name: name.0.clone(),
            at: at.0,
        })
        .collect();
    let (players, npcs) = people_near(player.0, &seen);
    let shops = shops_near(player.0, &dungeon, &window.keepers, &wording.0);
    let listed = [players, shops, npcs].concat();
    let busy = trading.is_busy() || window.receiving();
    // Only changed when it changes, so readers can tell.
    if partners.list != listed || partners.busy != busy {
        (partners.list, partners.busy) = (listed, busy);
    }
}

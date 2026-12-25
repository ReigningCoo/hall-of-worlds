//! Trade in the menu of choices (`common::FabMenu`): on other players and the
//! NPCs the server would trade with (`Trades`, found here by the window's own
//! rule), as choosing them in its dropdown; greyed for one set never to
//! trade or while another trade is under way, and out of reach beyond a
//! trade's reach, which walks up to them first (`player::Approach`).

use bevy::prelude::*;
use shared::id::Id;
use shared::trade::REACH;

use super::people::npc_trades;
use crate::common::companions::OwnCompanions;
use crate::common::{
    Companioned, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing,
    OpenTradeWith, Other, TradePartners, Trading, fab_slot,
};
use crate::player::{Approach, Approached};

const TRADE: &str = "trade";

/// How much nearer than a trade's reach the player walks, in units.
const MARGIN: u64 = 60;

/// Someone walked up to for a trade.
#[derive(Resource, Default)]
pub(super) struct WalkingToTrade(Option<WalkTo>);

#[derive(Clone, Copy)]
struct WalkTo {
    id: Id,
    /// The `Approach` walking there.
    walk: u32,
    /// Whether they have been reached: the trade is asked for a frame later,
    /// once listed as near.
    reached: bool,
}

/// A menu just opened: the creatures at the point who trade.
pub(super) fn find_traders(
    mut menu: ResMut<FabMenu>,
    others: Query<(&Other, Has<Companioned>)>,
    own: Res<OwnCompanions>,
) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        let FabThing::Creature(id) = thing.thing else {
            continue;
        };
        // Someone else's companion takes things only from its owner.
        let trades = (others.iter()).any(|(other, companion)| {
            let anothers = companion && own.get(id).is_none();
            let npc = !anothers && npc_trades(other.kind, other.feeling);
            other.id == id && (other.player || npc)
        });
        if trades {
            thing.categories.add(FabCategory::Trades);
        }
    }
}

/// How Trade is with `id` now.
fn trade_state(id: Id, partners: &TradePartners, trading: &Trading, never: bool) -> FabState {
    let listed = partners.list.iter().find(|one| one.with == id);
    if never || listed.is_some_and(|one| one.never) {
        FabState::Unable("Won't trade".to_owned())
    } else if partners.busy && trading.with != Some(id) {
        FabState::Unable("Finish the trade under way first".to_owned())
    } else if listed.is_none() {
        FabState::OutOfReach("Too far".to_owned())
    } else {
        FabState::Ready
    }
}

/// Offers Trade on someone who trades.
pub(super) fn offer_trade(
    mut menu: ResMut<FabMenu>,
    (partners, trading): (Res<TradePartners>, Res<Trading>),
    others: Query<&Other>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Trades)) else {
        return;
    };
    let FabThing::Creature(id) = target.thing else {
        return;
    };
    let never = (others.iter()).any(|other| other.id == id && other.never_trades);
    let state = trade_state(id, &partners, &trading, never);
    let icon = FabIcon::Icon("lorc/trade");
    menu.offer(FabItem::new(TRADE, icon, "Trade", fab_slot::TRADE).with_state(state));
}

/// Trade picked: the window on them, at once when near, else once walked up.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut walking: ResMut<WalkingToTrade>,
    mut approach: MessageWriter<Approach>,
    mut open: MessageWriter<OpenTradeWith>,
) {
    for chosen in chosen.read().filter(|chosen| chosen.key == TRADE) {
        let FabThing::Creature(id) = chosen.target.thing else {
            continue;
        };
        if chosen.walk {
            let going = Approach::new(id, REACH.saturating_sub(MARGIN));
            walking.0 = Some(WalkTo {
                id,
                walk: going.number,
                reached: false,
            });
            approach.write(going);
        } else {
            walking.0 = None;
            open.write(OpenTradeWith(id));
        }
    }
}

/// The walk up to them ended: reached, the window opens on them next frame;
/// otherwise it is forgotten.
pub(super) fn trade_when_near(
    mut approached: MessageReader<Approached>,
    mut walking: ResMut<WalkingToTrade>,
    mut open: MessageWriter<OpenTradeWith>,
) {
    if let Some(going) = walking.0.filter(|going| going.reached) {
        walking.0 = None;
        open.write(OpenTradeWith(going.id));
    }
    for &Approached {
        number, reached, ..
    } in approached.read()
    {
        if let Some(going) = walking.0.filter(|going| going.walk == number) {
            walking.0 = reached.then_some(WalkTo { reached, ..going });
        }
    }
}

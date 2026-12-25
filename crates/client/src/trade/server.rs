//! What the server says of trades: who keeps each shop, a shop's stock (which
//! opens the window on it when it was asked for, as at its door), the trade
//! opened, as it stands after each change, refused, or ended; trades with
//! characters (whose opening opens the window too), the receive box and the
//! setting are `between`'s. The trade is kept in
//! `common::Trading`, its sums worked out as the server works them.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Item, Placed};
use shared::protocol::{ClientMessage, ServerMessage, TradeAsk, TradeEnd, TradeNews};
use shared::trade::ShopTrade;

use super::awaited::{Awaited, opened_with};
use super::between::{follow_between, follow_hireling, hear_between};
use super::open::open_window;
use super::state::TradeWindow;
use super::words::{ended_words, refusal_words, went_through};
use crate::common::{TradeSetting, Trading};
use crate::connection::{FromServer, ToServer};
use crate::inventory::{Carried, OpenCharacter};
use crate::notices::Notify;

/// What the notice says when something waits in the receive box.
const RECEIVED: &str = "Something waits for you in the trade window";

#[allow(clippy::too_many_arguments)]
pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut window: ResMut<TradeWindow>,
    mut trading: ResMut<Trading>,
    mut setting: ResMut<TradeSetting>,
    carried: Res<Carried>,
    mut inventory: MessageWriter<OpenCharacter>,
    mut to_server: MessageWriter<ToServer>,
    mut notify: MessageWriter<Notify>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        match message {
            // (A welcome may be from another server, after logging out, or for
            // another character: what was received and the setting are theirs.)
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel(_)
            | ServerMessage::EnterHall { .. } => {
                window.keepers.clear();
                window.forget_trade();
                window.asked = None;
                window.awaited = Awaited::default();
                *trading = Trading::default();
                if matches!(message, ServerMessage::Welcome { .. }) {
                    window.received.clear();
                    window.receive.heard(&[]);
                    *setting = TradeSetting::default();
                }
            }
            ServerMessage::Keepers(list) => {
                window.keepers = list.iter().map(|one| (one.building, one.clone())).collect();
            }
            // The window was closed before this came.
            ServerMessage::TradeStock { with, .. } if window.awaited.is_called_off(*with) => {}
            // Not asked for: the last word of a trade just completed, which
            // opens nothing, or the things of someone opening a trade with
            // the player, kept for the `Between` that follows and opens it.
            ServerMessage::TradeStock { with, items }
                if window.document.is_none() && !window.awaited.is_asked(*with) =>
            {
                window.stock.clone_from(items);
            }
            ServerMessage::TradeStock { with, items } => {
                heard_stock(&mut window, &trading, *with, items);
                if window.document.is_none() {
                    // A shop's door was clicked: the window opens on it, with
                    // the inventory to drag into.
                    open_on_trade(&mut window, &mut inventory, &mut commands);
                }
                follow(&mut window, &mut trading, &carried);
            }
            ServerMessage::Trade(news) => {
                if let Some(with) = opened_with(news)
                    && !window.awaited.opened(with)
                {
                    // Closed again, unless another asked for since, or
                    // opened, has closed it on the server.
                    if !window.awaited.is_asking() && trading.with.is_none() {
                        to_server.write(ToServer(ClientMessage::Trade(TradeAsk::Close)));
                    }
                    continue;
                }
                if matches!(news, TradeNews::Refused(_)) && !window.awaited.refused() {
                    continue;
                }
                // Something more in the receive box with the window closed,
                // such as what there was no ground to put on.
                if let TradeNews::Received(received) = news
                    && window.document.is_none()
                    && received.items.len() > window.received.len()
                {
                    notify.write(Notify(RECEIVED.to_owned()));
                }
                if hear_between(news, &mut window, &mut trading, &mut setting) {
                    if matches!(news, TradeNews::Between(_)) && window.document.is_none() {
                        // The other side opened it.
                        open_on_trade(&mut window, &mut inventory, &mut commands);
                    }
                    follow(&mut window, &mut trading, &carried);
                    continue;
                }
                hear(news, &mut window, &mut trading, &carried);
                // Completed, the window stays on the same shop for more.
                if let TradeNews::Ended {
                    with,
                    why: TradeEnd::Completed { .. },
                } = news
                    && window.document.is_some()
                {
                    let with = *with;
                    to_server.write(ToServer(ClientMessage::OpenTrade { with }));
                }
            }
            _ => {}
        }
    }
}

/// Opens the window on a trade already chosen, not the nearest shop, with the
/// inventory to drag into.
fn open_on_trade(
    window: &mut TradeWindow,
    inventory: &mut MessageWriter<OpenCharacter>,
    commands: &mut Commands,
) {
    open_window(window, commands);
    window.just_opened = false;
    inventory.write(OpenCharacter);
}

/// One piece of a trade's news.
pub(super) fn hear(
    news: &TradeNews,
    window: &mut TradeWindow,
    trading: &mut Trading,
    carried: &Carried,
) {
    match news {
        TradeNews::Opened { with, rates, shop } => {
            *trading = Trading {
                with: Some(*with),
                terms: Some((*rates, *shop)),
                ..Trading::default()
            };
        }
        TradeNews::State(trade) if Some(trade.with) == trading.with => {
            take_state(trade, window, trading);
            // A change under way: what was said before has gone, but not a
            // refusal, which comes just before the state as it was.
            let refused = std::mem::take(&mut window.just_refused);
            if !refused && trading.is_busy() {
                window.said = None;
            }
            follow(window, trading, carried);
        }
        TradeNews::State(_) => {}
        TradeNews::Refused(why) => {
            window.said = Some(refusal_words(*why).to_owned());
            window.said_well = false;
            window.just_refused = true;
            window.dirty = true;
        }
        TradeNews::Ended { with, why } => {
            // Whoever asked gave up, or went: the requester goes too.
            if window.asked.as_ref().is_some_and(|(by, _)| by == with) {
                window.asked = None;
            }
            if Some(*with) == trading.with {
                *trading = Trading::default();
                // Completed, the shop's stock keeps its places: what was sold
                // to it shows in a free one, nothing else moving (final
                // trade tweaks: laid out afresh, oldest first, the sold thing
                // jumped to the top and the rest moved, as if it had gone).
                let kept = match why {
                    TradeEnd::Completed { .. } => window.theirs.take(),
                    _ => None,
                };
                window.forget_trade();
                window.theirs = kept;
                window.said = ended_words(*why);
                window.said_well = went_through(*why);
            }
        }
        // Trades with characters: `between`'s.
        _ => {}
    }
}

/// What `with` has, as the server says: their grid keeps what is still
/// there where it was, and what is being bought stays marked.
pub(super) fn heard_stock(window: &mut TradeWindow, trading: &Trading, with: Id, items: &[Item]) {
    window.stock = items.to_vec();
    let grid = window.their_grid(with);
    grid.heard(items);
    grid.marked.retain(|&id| trading.bought(id).is_some());
}

/// The trade as the server holds it: what is bought, with the shop's items.
fn take_state(trade: &ShopTrade, window: &TradeWindow, trading: &mut Trading) {
    trading.bar = trade.bar;
    trading.selling.clone_from(&trade.selling);
    trading.buying = (trade.buying.iter())
        .filter_map(|buy| {
            let item = window.stock.iter().find(|item| item.id == buy.item)?;
            Some((*buy, item.clone()))
        })
        .collect();
}

/// Works out the trade's sums again, and what each side shows: the shop's
/// stock (what is being bought marked with the bag), the Buying box where the server says
/// things lie in it, and what is being sold as it is carried.
/// Also when what is carried changes.
pub(super) fn follow(window: &mut TradeWindow, trading: &mut Trading, carried: &Carried) {
    if let Some(between) = &trading.between {
        let with = between.with;
        follow_between(window, between, carried);
        follow_hireling(window, trading, with);
        window.dirty = true;
        return;
    }
    if let (Some(with), Some((rates, shop))) = (trading.with, trading.terms) {
        let trade = ShopTrade {
            with,
            buying: trading.buying.iter().map(|(buy, _)| *buy).collect(),
            selling: trading.selling.clone(),
            paying: None,
            bar: trading.bar,
        };
        // Refused only while something has gone: the server says so too.
        let totals = trade.totals(&window.stock, &carried.0, rates, shop);
        trading.totals = totals.unwrap_or_default();
        // The whole stock: what is being bought stays, marked, with a copy
        // in the Buying box (final trade tweaks).
        let stock = window.stock.clone();
        let grid = window.their_grid(with);
        grid.heard(&stock);
        grid.marked = trading.buying.iter().map(|(_, item)| item.id).collect();
        let bought = trading.buying.iter().map(|(offer, item)| Placed {
            item: item.clone(),
            x: offer.x,
            y: offer.y,
            rotation: offer.rotation,
        });
        window.buying.placed(bought.collect());
        window.buying.set_rows(trade.buying_rows(&window.stock));
    }
    let selling: Vec<_> = (trading.selling.iter())
        .filter_map(|&share| carried.0.share_of(share))
        .collect();
    window.own.heard(&selling);
    window.dirty = true;
}

/// What is carried changed: the own side and the sums follow it.
pub(super) fn follow_carried(
    carried: Res<Carried>,
    mut window: ResMut<TradeWindow>,
    mut trading: ResMut<Trading>,
) {
    if carried.is_changed() && trading.with.is_some() {
        follow(&mut window, &mut trading, &carried);
    }
}

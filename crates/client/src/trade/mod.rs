//! The trade window (T, or its button at the bottom left): one window for
//! trading with shops, players and NPCs near enough (trading plan PRs 4 and
//! 6, laid out again by trading tweaks PR 3): who to trade with, Selling and
//! Buying with their totals, the Trade button (or toggle) between them with
//! Cancel under it, and
//! a shop's stock under Buying (or a character's side as Buying); the receive
//! box; and the requester when another player asks to trade. See
//! `docs/context/client/trade.md`.

use bevy::prelude::*;

use crate::common::{FabSystems, OpenTradeWith, TradePartners, TradeSetting, Trading};
use crate::player::PlayerSystems;

// Split into files (`cargo xtask lint` keeps files small).
mod asked;
mod awaited;
mod between;
mod button;
mod cancel;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod fab;
mod grids;
mod icon;
mod markup;
mod open;
mod partners;
mod people;
mod server;
mod shops;
mod show;
mod sides;
mod state;
mod truesight;
mod with;
mod words;

pub struct TradePlugin;

impl Plugin for TradePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<state::TradeWindow>()
            .init_resource::<Trading>()
            .init_resource::<TradeSetting>()
            .init_resource::<TradePartners>()
            .add_observer(asked::nobody_asks)
            .add_message::<OpenTradeWith>()
            .add_systems(Startup, (button::spawn_button, asked::spawn_asked))
            .init_resource::<fab::WalkingToTrade>()
            .add_systems(Update, (button::bind_button, button::show_button))
            .add_systems(Update, open::come_in_front.after(open::toggle_trade))
            .add_systems(
                Update,
                (
                    fab::find_traders.in_set(FabSystems::Find),
                    fab::offer_trade.in_set(FabSystems::Answer),
                    (fab::take_chosen, fab::trade_when_near).after(PlayerSystems::Travel),
                ),
            )
            .add_systems(
                Update,
                (
                    awaited::note_asked,
                    open::notice_closed,
                    open::toggle_trade,
                    server::read_server,
                    server::follow_carried,
                    truesight::ask_again_with_truesight,
                    (
                        partners::list_partners,
                        with::open_with,
                        shops::show_shops,
                        shops::choose_shop,
                    )
                        .chain(),
                    grids::note_gifts,
                    grids::bind_grids,
                    grids::draw_grids,
                    grids::show_aim,
                    show::press_complete,
                    show::show_middle,
                    cancel::press_cancel,
                    cancel::show_cancel,
                    sides::press_lock,
                    sides::show_sides,
                    sides::draw_their_side,
                    asked::answer_asked,
                    asked::show_asked,
                )
                    .chain()
                    .after(PlayerSystems::Travel),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod between_tests;
#[cfg(test)]
mod server_tests;
#[cfg(test)]
mod stock_tests;
#[cfg(test)]
mod tests;

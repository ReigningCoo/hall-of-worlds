//! What is kept of trades when logging in, and when only changing place.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::protocol::{ClientMessage, ServerMessage, TradeAsk, TradeNews};
use shared::trade::{Received, TradingSetting};

use super::server::read_server;
use super::state::TradeWindow;
use crate::common::{TradeSetting, Trading};
use crate::connection::{FromServer, ToServer};
use crate::inventory::{Carried, OpenCharacter};
use crate::notices::Notify;

/// The window's systems with something in the receive box and trading off.
fn with_a_full_box() -> App {
    let mut app = App::new();
    app.init_resource::<TradeWindow>()
        .init_resource::<Trading>()
        .init_resource::<TradeSetting>()
        .insert_resource(Carried(Default::default()))
        .add_message::<FromServer>()
        .add_message::<ToServer>()
        .add_message::<OpenCharacter>()
        .add_message::<Notify>()
        .add_systems(Update, read_server);
    let sword = Item::new(Id::for_test(7), ItemKind::Sword);
    hear(
        &mut app,
        ServerMessage::Trade(TradeNews::Received(Received { items: vec![sword] })),
    );
    hear(
        &mut app,
        ServerMessage::Trade(TradeNews::Setting(TradingSetting::Never)),
    );
    assert!(app.world().resource::<TradeWindow>().receiving());
    let told = app.world().resource::<Messages<Notify>>();
    assert!(!told.is_empty(), "the window is closed: a notice says so");
    app
}

fn hear(app: &mut App, message: ServerMessage) {
    app.world_mut().write_message(FromServer(message));
    app.update();
}

#[test]
fn logging_in_forgets_the_last_characters_receive_box_and_setting() {
    let mut app = with_a_full_box();
    hear(&mut app, crate::connection::welcome_for_test());
    assert!(!app.world().resource::<TradeWindow>().receiving());
    let setting = app.world().resource::<TradeSetting>().0;
    assert_eq!(setting, TradingSetting::default());
}

/// Closing the window before the server has answered calls the trade off.
#[test]
fn a_trade_called_off_is_closed_and_opens_no_window() {
    let mut app = with_a_full_box();
    let with = Id::for_test(3);
    let mut window = app.world_mut().resource_mut::<TradeWindow>();
    window.awaited.ask(with);
    window.awaited.close();
    let items = Vec::new();
    hear(&mut app, ServerMessage::TradeStock { with, items });
    assert!(app.world().resource::<TradeWindow>().document.is_none());
    hear(&mut app, ServerMessage::Trade(TradeNews::Asking { with }));
    assert_eq!(app.world().resource::<Trading>().with, None);
    let sent = app.world().resource::<Messages<ToServer>>();
    let mut reader = sent.get_cursor();
    let sent: Vec<_> = reader.read(sent).map(|ToServer(m)| m.clone()).collect();
    assert!(
        matches!(sent[..], [ClientMessage::Trade(TradeAsk::Close)]),
        "{sent:?}"
    );
}

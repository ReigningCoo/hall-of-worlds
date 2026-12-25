//! What is kept of trades when logging in, and when only changing place.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Item, ItemKind, Rotation};
use shared::protocol::{ClientMessage, ServerMessage, TradeAsk, TradeEnd, TradeNews};
use shared::trade::{Between, Offer, Payment, Received, Side, TradingSetting};

use super::between::placed;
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

/// A completed trade's end is followed by the shop's stock as it now is: with
/// the window closed meanwhile, however long ago, that opens nothing.
#[test]
fn stock_after_a_completed_trade_opens_no_window_once_closed() {
    let mut app = with_a_full_box();
    let with = Id::for_test(3);
    // Asked for and opened, then completed and closed before the answer.
    let mut window = app.world_mut().resource_mut::<TradeWindow>();
    window.awaited.ask(with);
    assert!(window.awaited.opened(with));
    window.awaited.close();
    let why = TradeEnd::Completed {
        paid: 5,
        payment: Payment::Exact,
    };
    hear(
        &mut app,
        ServerMessage::Trade(TradeNews::Ended { with, why }),
    );
    let items = vec![Item::new(Id::for_test(8), ItemKind::Sword)];
    hear(&mut app, ServerMessage::TradeStock { with, items });
    assert!(app.world().resource::<TradeWindow>().document.is_none());
    let sent = app.world().resource::<Messages<ToServer>>();
    assert!(sent.is_empty(), "nor is the shop asked for again");
}

#[test]
fn stock_asked_for_opens_the_window() {
    let mut app = with_a_full_box();
    let with = Id::for_test(3);
    let mut window = app.world_mut().resource_mut::<TradeWindow>();
    window.awaited.ask(with);
    let items = vec![Item::new(Id::for_test(8), ItemKind::Sword)];
    hear(&mut app, ServerMessage::TradeStock { with, items });
    let window = app.world().resource::<TradeWindow>();
    assert!(window.document.is_some());
    assert!(!window.just_opened, "on this shop, not the nearest");
}

/// Someone else's trade with the player (set to Allow, or allowed) opens the
/// window by its `Between`, with the things told just before it.
#[test]
fn a_trade_the_other_side_opens_opens_the_window_with_their_things() {
    let mut app = with_a_full_box();
    let with = Id::for_test(3);
    let sword = Item::new(Id::for_test(8), ItemKind::Sword);
    let offer = Offer {
        item: sword.id,
        count: 1,
        x: 2,
        y: 0,
        rotation: Rotation::None,
    };
    let items = vec![sword];
    hear(&mut app, ServerMessage::TradeStock { with, items });
    assert!(app.world().resource::<TradeWindow>().document.is_none());
    let between = Between {
        with,
        mine: Side::default(),
        theirs: Side {
            offers: vec![offer],
            locked: false,
        },
        hireling: false,
        version: 0,
    };
    hear(&mut app, ServerMessage::Trade(TradeNews::Between(between)));
    let window = app.world().resource::<TradeWindow>();
    assert!(window.document.is_some() && !window.just_opened);
    let trading = app.world().resource::<Trading>();
    let theirs = &trading.between.as_ref().expect("a trade is open").theirs;
    assert_eq!(placed(theirs, &window.stock).len(), 1);
}

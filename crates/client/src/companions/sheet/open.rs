//! Opening and closing a companion's Character panel: `OpenCompanionSheet`
//! opens it on one (closing another's), asking the server to tell its sheet
//! while open (`CompanionAsk::Look`); its close button, leaving the game or
//! the companion leaving close it, telling the server (`Unlook`).

use bevy::prelude::*;
use shared::companion::CompanionAsk;
use shared::id::Id;
use shared::protocol::ClientMessage;

use super::markup::SHEET;
use super::state::{OpenSheet, SheetPanel};
use crate::common::companions::{OpenCompanionSheet, OwnCompanions, TheirGear};
use crate::common::{GameView, Session};
use crate::connection::ToServer;
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};
use crate::widgets::UiId;

pub(super) fn open_sheet(
    mut asked: MessageReader<OpenCompanionSheet>,
    view: Res<State<GameView>>,
    mut panel: ResMut<SheetPanel>,
    mut their: ResMut<TheirGear>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
    mut commands: Commands,
) {
    let Some(&OpenCompanionSheet(who)) = asked.read().last() else {
        return;
    };
    if *view.get() == GameView::Connecting {
        return;
    }
    if let Some(open) = &panel.0 {
        if open.who == who {
            dom.raise("companion_sheet/panel");
            return;
        }
        close(open.who, open.document, &mut to_server, &mut commands);
    }
    let document = commands.spawn(document(&SHEET)).insert(top_strip()).id();
    panel.0 = Some(OpenSheet::new(who, document));
    *their = TheirGear {
        who: Some(who),
        editable: false,
    };
    ask(&mut to_server, CompanionAsk::Look(who));
}

/// Closes the panel on its close button, on leaving the game, or once the
/// companion is no longer the player's.
pub(super) fn notice_closed(
    mut events: MessageReader<UiEvent>,
    session: Res<Session>,
    owned: Res<OwnCompanions>,
    mut panel: ResMut<SheetPanel>,
    mut their: ResMut<TheirGear>,
    mut to_server: MessageWriter<ToServer>,
    mut commands: Commands,
) {
    let id = UiId::new("companion_sheet", "panel");
    let closed = (events.read()).any(|e| e.id == id && e.value == UiValue::Closed);
    let Some(open) = &panel.0 else {
        return;
    };
    let gone = owned.get(open.who).is_none();
    if closed || gone || !session.is_playing() {
        close(open.who, open.document, &mut to_server, &mut commands);
        panel.0 = None;
        *their = TheirGear::default();
    }
}

fn close(
    who: Id,
    document: Entity,
    to_server: &mut MessageWriter<ToServer>,
    commands: &mut Commands,
) {
    commands.entity(document).try_despawn();
    ask(to_server, CompanionAsk::Unlook(who));
}

fn ask(to_server: &mut MessageWriter<ToServer>, ask: CompanionAsk) {
    to_server.write(ToServer(ClientMessage::Companion(ask)));
}

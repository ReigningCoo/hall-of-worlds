//! Opening and closing a companion's Character panel: `OpenCompanionSheet`
//! opens it on one (closing another's), wanting its sheet while open
//! (`CompanionSheets`); its close button, leaving the game or the companion
//! leaving close it.

use bevy::prelude::*;

use super::markup::SHEET;
use super::state::{OpenSheet, SheetPanel};
use crate::common::companions::{CompanionSheets, OpenCompanionSheet, OwnCompanions, TheirGear};
use crate::common::{GameView, Session};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};
use crate::widgets::UiId;

/// The form its sheet is wanted for.
const FORM: &str = "companion_sheet";

pub(super) fn open_sheet(
    mut asked: MessageReader<OpenCompanionSheet>,
    view: Res<State<GameView>>,
    mut panel: ResMut<SheetPanel>,
    mut their: ResMut<TheirGear>,
    mut sheets: ResMut<CompanionSheets>,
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
        commands.entity(open.document).try_despawn();
    }
    let document = commands.spawn(document(&SHEET)).insert(top_strip()).id();
    panel.0 = Some(OpenSheet::new(who, document));
    *their = TheirGear {
        who: Some(who),
        editable: false,
    };
    sheets.want(FORM, Some(who));
}

/// Closes the panel on its close button, on leaving the game, or once the
/// companion is no longer the player's.
pub(super) fn notice_closed(
    mut events: MessageReader<UiEvent>,
    session: Res<Session>,
    owned: Res<OwnCompanions>,
    mut panel: ResMut<SheetPanel>,
    mut their: ResMut<TheirGear>,
    mut sheets: ResMut<CompanionSheets>,
    mut commands: Commands,
) {
    let id = UiId::new("companion_sheet", "panel");
    let closed = (events.read()).any(|e| e.id == id && e.value == UiValue::Closed);
    let Some(open) = &panel.0 else {
        return;
    };
    let gone = owned.get(open.who).is_none();
    if closed || gone || !session.is_playing() {
        commands.entity(open.document).try_despawn();
        sheets.want(FORM, None);
        panel.0 = None;
        *their = TheirGear::default();
    }
}

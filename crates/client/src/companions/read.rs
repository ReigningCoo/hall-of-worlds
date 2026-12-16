//! The server's news of the player's own companions: every one owned
//! (`CompanionNews::All`), one changed (`Changed`), into `OwnCompanions`; an
//! ask refused (`Refused`) said as a notice in `companion.ftl`'s words; a
//! pet newly owned waits to be named (`naming.rs`).

use bevy::prelude::*;
use shared::companion::CompanionNews;
use shared::lang::{Args, Lang};
use shared::protocol::ServerMessage;

use super::naming::Naming;
use crate::common::companions::OwnCompanions;
use crate::common::{GameView, Session, Wording};
use crate::connection::FromServer;
use crate::notices::Notify;

/// What a refusal says.
pub(super) fn refused_words(why: &shared::companion::CompanionRefusal, lang: &Lang) -> String {
    let args = (why.args().iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
    lang.render(why.key(), &args)
        .unwrap_or_else(|_| why.key().to_owned())
}

/// Takes news into `owned`; what to say, if anything.
pub(super) fn take(owned: &mut OwnCompanions, news: &CompanionNews, lang: &Lang) -> Option<String> {
    match news {
        CompanionNews::All(all) => owned.owned = all.clone(),
        CompanionNews::Changed(one) => owned.change(one.as_ref().clone()),
        CompanionNews::Refused(why) => return Some(refused_words(why, lang)),
        CompanionNews::Shown(_) => {}
    }
    None
}

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut owned: ResMut<OwnCompanions>,
    mut naming: ResMut<Naming>,
    wording: Res<Wording>,
    mut notify: MessageWriter<Notify>,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::Companion(news) = message else {
            continue;
        };
        naming.hear(&owned, news);
        if let Some(words) = take(&mut owned, news, &wording.0) {
            notify.write(Notify(words));
        }
    }
}

/// Forgets them on logging out or losing the connection: the server tells
/// them again on logging in.
pub(super) fn forget_when_gone(
    session: Res<Session>,
    view: Res<State<GameView>>,
    mut owned: ResMut<OwnCompanions>,
    mut naming: ResMut<Naming>,
) {
    let gone = !session.is_playing() || *view.get() == GameView::Connecting;
    if gone && !owned.owned.is_empty() {
        owned.owned.clear();
    }
    if gone && naming.heard {
        naming.forget();
    }
}

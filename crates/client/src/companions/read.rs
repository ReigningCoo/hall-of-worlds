//! The server's news of the player's own companions: every one owned
//! (`CompanionNews::All`), one changed (`Changed`), into `OwnCompanions`; an
//! ask refused (`Refused`), a training session's end (`Trained`, ending the
//! bar), a pet's report (`Report`), a hireling's day's pay (`Wage`), its
//! leaving (`Left`) and an escortee staying behind or going home
//! (`StaysBehind`, `WentHome`) and a hireling's work (`Work`, `Worked`,
//! `work.rs`) said as notices in `companion.ftl`'s words; a pet newly owned waits to be named (`naming.rs`).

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
        // The open Character panel's (`sheet/read.rs`).
        CompanionNews::Shown(_) | CompanionNews::Sheet(_) => {}
        CompanionNews::Trained { .. } | CompanionNews::Report { .. } => {
            return super::tricks::trick_words(owned, news, lang);
        }
        CompanionNews::Wage { who, copper, paid } => {
            let name = (owned.owned.iter())
                .find(|one| one.companion.id == *who)
                .map_or("Your hireling", |one| one.companion.name.as_str());
            let key = match paid {
                true => "companion-wage-paid",
                false => "companion-wage-missed",
            };
            let args = Args::new()
                .text("name", name)
                .text("copper", copper.to_string());
            return lang.render(key, &args).ok();
        }
        CompanionNews::Left { name, .. } => {
            let args = Args::new().text("name", name);
            return lang.render("companion-left", &args).ok();
        }
        CompanionNews::StaysBehind { name, .. } => {
            let args = Args::new().text("name", name);
            return lang.render("companion-stays-behind", &args).ok();
        }
        CompanionNews::Work { .. } | CompanionNews::Worked { .. } => {
            return super::work::work_words(owned, news, lang);
        }
        CompanionNews::WentHome { name, .. } => {
            let args = Args::new().text("name", name);
            return lang.render("companion-went-home", &args).ok();
        }
    }
    None
}

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut owned: ResMut<OwnCompanions>,
    mut naming: ResMut<Naming>,
    wording: Res<Wording>,
    mut notify: MessageWriter<Notify>,
    mut bars: MessageWriter<crate::common::ProgressAsk>,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::Companion(news) = message else {
            continue;
        };
        naming.hear(&owned, news);
        if let Some(end) = super::tricks::bar_end(news) {
            bars.write(end);
        }
        // Only news of what is owned changes them: what reads them draws
        // itself again, and would close a list being chosen from.
        let words = take(owned.bypass_change_detection(), news, &wording.0);
        if matches!(news, CompanionNews::All(_) | CompanionNews::Changed(_)) {
            owned.set_changed();
        }
        if let Some(words) = words {
            notify.write(Notify(words));
        }
    }
}

/// Forgets them on logging out: the server tells them again on logging in.
pub(super) fn forget_when_gone(
    session: Res<Session>,
    view: Res<State<GameView>>,
    mut owned: ResMut<OwnCompanions>,
) {
    let gone = !session.is_playing() || *view.get() == GameView::Connecting;
    if gone && !owned.owned.is_empty() {
        owned.owned.clear();
    }
}

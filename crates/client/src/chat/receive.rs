//! Lines from the server into their tabs: tells to and from a player into
//! that player's tab (opened if need be), the server's own lines into the tab
//! chosen, group lines into the Group tab (opened if need be), everything
//! else into Global; the group's refusals and its ending as system lines.
//! The player's name comes with `Welcome`; another character's chat starts
//! afresh.

use bevy::prelude::*;
use shared::chat::{ChatKind, ChatLine};
use shared::group::GroupNews;
use shared::lang::{Args, Lang};
use shared::protocol::ServerMessage;

use super::send::worded;
use super::state::{Chat, Kind, Line};
use crate::common::{Wording, unix_now};
use crate::connection::FromServer;

/// A line from the server as kept, worded if it is a system line.
pub(super) fn kept(line: &ChatLine, own: Option<&str>, lang: &Lang, now: u64) -> Line {
    let kind = match line.kind {
        ChatKind::Say | ChatKind::TellFrom | ChatKind::TellTo => Kind::Said,
        ChatKind::Group => Kind::Group,
        ChatKind::Me => Kind::Me,
        ChatKind::System => Kind::System,
    };
    let text = match line.kind {
        ChatKind::System => {
            let args =
                (line.args.iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
            worded(lang, &line.text, &args)
        }
        _ => line.text.clone(),
    };
    // The player's own tell shows the player as its speaker.
    let name = match (line.kind, own) {
        (ChatKind::TellTo, Some(own)) => own.to_owned(),
        _ => line.name.clone(),
    };
    Line {
        kind,
        name,
        mark: line.mark.as_ref().map(|mark| mark.shown().to_owned()),
        place: line.place,
        text,
        at: now,
    }
}

/// Puts a line from the server in its tab.
pub(super) fn take(chat: &mut Chat, line: &ChatLine, lang: &Lang, now: u64) {
    let kept = kept(line, chat.own_name.as_deref(), lang, now);
    let tab = match line.kind {
        ChatKind::TellFrom => {
            chat.last_teller = Some(line.name.clone());
            chat.tell_tab(&line.name)
        }
        ChatKind::TellTo => chat.tell_tab(&line.name),
        ChatKind::System => chat.chosen,
        ChatKind::Group => chat.group_tab(),
        ChatKind::Say | ChatKind::Me => 0,
    };
    chat.add(tab, kept);
}

/// What the group's news says in chat: a refusal (or an invite answered
/// no, or lapsed) or the group ending, as a system line in the tab chosen.
pub(super) fn group_news(chat: &mut Chat, news: &GroupNews, lang: &Lang, now: u64) {
    let text = match news {
        GroupNews::Refused(why) => {
            let args =
                (why.args().iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
            worded(lang, why.key(), &args)
        }
        GroupNews::Ended => worded(lang, "group-ended", &Args::new()),
        _ => return,
    };
    let chosen = chat.chosen;
    chat.add(chosen, Line::system(text, now));
}

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut chat: ResMut<Chat>,
    wording: Res<Wording>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Welcome { name, .. } => {
                if chat.own_name.as_ref().is_some_and(|own| own != name) {
                    *chat = Chat::default();
                }
                chat.own_name = Some(name.clone());
            }
            ServerMessage::Chat(line) => take(&mut chat, line, &wording.0, unix_now()),
            ServerMessage::Group(news) => group_news(&mut chat, news, &wording.0, unix_now()),
            _ => {}
        }
    }
}

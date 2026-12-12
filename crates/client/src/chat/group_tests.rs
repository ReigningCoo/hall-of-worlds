use shared::chat::{ChatAsk, ChatKind, ChatLine, Where};
use shared::group::{GroupAsk, GroupNews, GroupRefusal};
use shared::id::Id;
use shared::lang::{Lang, Language};

use super::receive::{group_news, take};
use super::send::{Typed, typed};
use super::state::{Chat, Kind, TabKey};
use super::words::{GROUP_WORDS, runs};
use crate::common::{ChatPrefs, OwnGroup, TradePartners, led_group};

fn lang() -> Lang {
    Lang::new(Language::English)
}

fn type_in(chat: &mut Chat, text: &str, group: &OwnGroup) -> Typed {
    typed(text, chat, &lang(), 0, (&TradePartners::default(), group))
}

/// The last line of the tab chosen.
fn last_said(chat: &Chat) -> String {
    let tab = &chat.tabs[chat.chosen];
    tab.lines
        .back()
        .map(|line| line.text.clone())
        .unwrap_or_default()
}

#[test]
fn group_commands_ask_the_server_or_open_the_panel() {
    let (mut chat, group) = (Chat::default(), led_group());
    assert_eq!(type_in(&mut chat, "/group", &group), Typed::GroupPanel);
    let invite = GroupAsk::Invite("Mara Tull".into());
    assert_eq!(
        type_in(&mut chat, "/group invite \"Mara Tull\"", &group),
        Typed::Group(invite)
    );
    let remove = GroupAsk::Remove(Id::for_test(2));
    assert_eq!(
        type_in(&mut chat, "/group kick BOB", &group),
        Typed::Group(remove)
    );
    let promote = GroupAsk::Promote(Id::for_test(2));
    assert_eq!(
        type_in(&mut chat, "/group promote bob", &group),
        Typed::Group(promote)
    );
    let cancel = GroupAsk::Cancel(Id::for_test(3));
    assert_eq!(
        type_in(&mut chat, "/group cancel cid", &group),
        Typed::Group(cancel)
    );
    assert_eq!(
        type_in(&mut chat, "/group leave", &group),
        Typed::Group(GroupAsk::Leave)
    );
}

#[test]
fn group_commands_say_why_not_here() {
    let (mut chat, group) = (Chat::default(), led_group());
    assert_eq!(
        type_in(&mut chat, "/group remove zed", &group),
        Typed::Nothing
    );
    assert_eq!(last_said(&chat), "zed is not in your group.");
    assert_eq!(
        type_in(&mut chat, "/group cancel bob", &group),
        Typed::Nothing
    );
    assert!(last_said(&chat).starts_with("bob has no invite"));
    assert_eq!(type_in(&mut chat, "/group invite", &group), Typed::Nothing);
    assert!(last_said(&chat).starts_with("Give a name"));
    let alone = OwnGroup::default();
    assert_eq!(type_in(&mut chat, "/group leave", &alone), Typed::Nothing);
    assert_eq!(last_said(&chat), "You are not in a group.");
    assert_eq!(type_in(&mut chat, "/group frob", &alone), Typed::Nothing);
}

#[test]
fn group_chat_opens_its_tab_and_words_there_go_to_the_group() {
    let (mut chat, group) = (Chat::default(), led_group());
    assert_eq!(type_in(&mut chat, "/group chat", &group), Typed::Nothing);
    assert_eq!(chat.tabs[chat.chosen].key, TabKey::Group);
    assert_eq!(
        type_in(&mut chat, "hello all", &group).ask(),
        Some(ChatAsk::Group("hello all".into()))
    );
    assert_eq!(
        type_in(&mut chat, "/s everyone", &group).ask(),
        Some(ChatAsk::Say("everyone".into()))
    );
    chat.choose(0);
    assert_eq!(
        type_in(&mut chat, "/g quick", &group).ask(),
        Some(ChatAsk::Group("quick".into()))
    );
    assert_eq!(chat.tabs.len(), 2, "one Group tab");
    assert!(chat.on_group());
}

#[test]
fn group_lines_go_to_the_group_tab_in_its_colour() {
    let mut chat = Chat::default();
    let line = ChatLine {
        kind: ChatKind::Group,
        name: "Bob".into(),
        mark: None,
        place: Where::Same,
        text: "here".into(),
        args: Vec::new(),
    };
    take(&mut chat, &line, &lang(), 0);
    assert_eq!(chat.tabs[1].key, TabKey::Group);
    assert!(chat.tabs[1].unread);
    let kept = &chat.tabs[1].lines[0];
    assert_eq!(kept.kind, Kind::Group);
    let prefs = ChatPrefs {
        show_time: false,
        ..ChatPrefs::default()
    };
    assert_eq!(runs(kept, None, prefs).last().unwrap().colour, GROUP_WORDS);
}

#[test]
fn refusals_and_the_end_are_said_in_chat() {
    let mut chat = Chat::default();
    let denied = GroupRefusal::Denied { name: "Bob".into() };
    group_news(&mut chat, &GroupNews::Refused(denied), &lang(), 0);
    assert_eq!(last_said(&chat), "Bob said no to joining your group.");
    group_news(&mut chat, &GroupNews::Ended, &lang(), 0);
    assert_eq!(last_said(&chat), "You are no longer in a group.");
    group_news(
        &mut chat,
        &GroupNews::Uninvited {
            by: Id::for_test(2),
        },
        &lang(),
        0,
    );
    assert_eq!(chat.tabs[0].lines.len(), 2);
}

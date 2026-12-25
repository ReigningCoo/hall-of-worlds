use shared::chat::{ChatAsk, ChatKind, ChatLine, Where};
use shared::lang::{Lang, Language};

use super::markup::{BUTTON, PANEL};
use super::panel::tab_words;
use super::receive::take;
use super::send::typed;
use super::state::{Chat, Kind, LINES_KEPT, Line, TabKey};
use super::words::{SYSTEM_MARK, name_at, runs, time_words};
use crate::common::{ChatPrefs, OwnGroup, TradePartners};

fn lang() -> Lang {
    Lang::new(Language::English)
}

fn line(kind: ChatKind, name: &str, text: &str) -> ChatLine {
    ChatLine {
        kind,
        name: name.into(),
        mark: None,
        place: Where::Same,
        text: text.into(),
        args: Vec::new(),
    }
}

#[test]
fn the_markup_is_good() {
    PANEL.assert_good();
    BUTTON.assert_good();
}

#[test]
fn times_are_written_on_either_clock() {
    assert_eq!(time_words(0, 5, false), "[12:05am] ");
    assert_eq!(time_words(12, 45, false), "[12:45pm] ");
    assert_eq!(time_words(21, 7, false), "[9:07pm] ");
    assert_eq!(time_words(21, 7, true), "[21:07] ");
}

#[test]
fn a_line_is_its_time_name_and_words() {
    let said = Line {
        kind: Kind::Said,
        name: "Mara".into(),
        mark: None,
        place: Where::Same,
        text: "hello".into(),
        at: 0,
    };
    let prefs = ChatPrefs::default();
    let written = runs(&said, Some("Tom"), prefs);
    let at = name_at(&said, prefs).unwrap();
    assert_eq!(written[at].text, "Mara");
    assert!(written[at].bold);
    assert_eq!(written.last().unwrap().text, ": hello");
    let me = Line {
        kind: Kind::Me,
        ..said.clone()
    };
    let untimed = ChatPrefs {
        show_time: false,
        ..prefs
    };
    let written = runs(&me, None, untimed);
    assert_eq!(written[0].text, "* ");
    assert_eq!(written[name_at(&me, untimed).unwrap()].text, "Mara");
    assert_eq!(written.last().unwrap().text, " hello");
    let system = runs(&Line::system("Hi".into(), 0), None, untimed);
    assert_eq!(system[0].text, SYSTEM_MARK);
}

#[test]
fn plain_words_are_said_or_told_on_a_tell_tab() {
    let (mut chat, lang) = (Chat::default(), lang());
    assert_eq!(
        typed(
            "  hi  ",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        Some(ChatAsk::Say("hi".into()))
    );
    // `/tell` alone opens the tab, then words go to them.
    assert_eq!(
        typed(
            "/t \"Mara Tull\"",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        None
    );
    assert_eq!(chat.tabs[chat.chosen].key, TabKey::Tell("Mara Tull".into()));
    assert_eq!(
        typed(
            "there?",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        Some(ChatAsk::Tell {
            to: "Mara Tull".into(),
            text: "there?".into()
        })
    );
    assert_eq!(
        typed(
            "/s all",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        Some(ChatAsk::Say("all".into()))
    );
}

#[test]
fn local_commands_answer_here() {
    let (mut chat, lang) = (Chat::default(), lang());
    assert_eq!(
        typed(
            "/r hi",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        None
    );
    assert_eq!(
        typed(
            "/nonsense",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        None
    );
    assert_eq!(
        typed(
            "/help",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        None
    );
    let lines = &chat.tabs[0].lines;
    assert!(lines.len() >= 8);
    assert!(lines.iter().all(|line| line.kind == Kind::System));
    assert!(lines.iter().all(|line| !line.text.starts_with("chat-")));
}

#[test]
fn a_claim_code_is_sent_but_never_kept() {
    let (mut chat, lang) = (Chat::default(), lang());
    assert_eq!(
        typed(
            "/claim secret",
            &mut chat,
            &lang,
            0,
            (&TradePartners::default(), &OwnGroup::default())
        )
        .ask(),
        Some(ChatAsk::Claim("secret".into()))
    );
    assert!(chat.sent.is_empty());
}

#[test]
fn up_and_down_step_through_lines_sent() {
    let (mut chat, lang) = (Chat::default(), lang());
    typed(
        "one",
        &mut chat,
        &lang,
        0,
        (&TradePartners::default(), &OwnGroup::default()),
    )
    .ask();
    typed(
        "two",
        &mut chat,
        &lang,
        0,
        (&TradePartners::default(), &OwnGroup::default()),
    )
    .ask();
    assert_eq!(chat.step(true).as_deref(), Some("two"));
    assert_eq!(chat.step(true).as_deref(), Some("one"));
    assert_eq!(chat.step(true).as_deref(), Some("one"));
    assert_eq!(chat.step(false).as_deref(), Some("two"));
    assert_eq!(chat.step(false).as_deref(), Some(""));
}

#[test]
fn lines_go_to_their_tabs() {
    let (mut chat, lang) = (Chat::default(), lang());
    chat.own_name = Some("Tom".into());
    take(&mut chat, &line(ChatKind::Say, "Mara", "hi"), &lang, 0);
    take(
        &mut chat,
        &line(ChatKind::TellFrom, "Ann", "psst"),
        &lang,
        0,
    );
    assert_eq!(chat.tabs.len(), 2);
    assert_eq!(chat.last_teller.as_deref(), Some("Ann"));
    assert!(chat.tabs[1].unread);
    take(&mut chat, &line(ChatKind::TellTo, "ann", "yes?"), &lang, 0);
    assert_eq!(chat.tabs.len(), 2, "the same player, by name key");
    assert_eq!(chat.tabs[1].lines[1].name, "Tom");
    chat.choose(1);
    assert!(!chat.tabs[1].unread);
    assert_eq!(tab_words(&chat.tabs[1].key, true), "\u{2022} Ann");
    take(&mut chat, &line(ChatKind::Say, "Mara", "hi"), &lang, 0);
    assert!(chat.tabs[0].unread);
    chat.close(1);
    assert_eq!((chat.tabs.len(), chat.chosen), (1, 0));
    assert!(!chat.tabs[0].unread, "shown in its place");
    chat.close(0);
    assert_eq!(chat.tabs.len(), 1, "Global stays");
}

#[test]
fn system_lines_are_worded_and_tabs_keep_their_last_lines() {
    let (mut chat, lang) = (Chat::default(), lang());
    let mut system = line(ChatKind::System, "", "chat-too-long");
    system.args = vec![("most".into(), "256".into())];
    take(&mut chat, &system, &lang, 0);
    assert!(chat.tabs[0].lines[0].text.contains("256"));
    for _ in 0..LINES_KEPT + 5 {
        chat.add(0, Line::system("x".into(), 0));
    }
    assert_eq!(chat.tabs[0].lines.len(), LINES_KEPT);
    assert_eq!(chat.tabs[0].added, LINES_KEPT as u64 + 6);
}

#[test]
fn trade_opens_on_someone_listed_or_says_why_not() {
    use crate::common::TradePartner;
    use shared::id::Id;
    let partner = |n: u128, name: &str, never: bool| TradePartner {
        with: Id::for_test(n),
        name: name.into(),
        never,
    };
    let mut partners = TradePartners {
        list: vec![
            partner(1, "Mara Tull, baker", false),
            partner(2, "Mara Tull, baker 2", false),
            partner(3, "Bo", true),
        ],
        busy: false,
    };
    let (mut chat, lang) = (Chat::default(), lang());
    let mut trade = |line: &str, partners: &TradePartners| {
        typed(line, &mut chat, &lang, 0, (partners, &OwnGroup::default()))
    };
    let with = |n| super::send::Typed::Trade(Id::for_test(n));
    // An exact name wins over others beginning with it; quotes optional.
    assert_eq!(trade("/trade mara tull, baker", &partners), with(1));
    assert_eq!(trade("/trade \"Mara Tull, baker 2\"", &partners), with(2));
    let nothing = super::send::Typed::Nothing;
    // Two begin with it: nobody chosen.
    assert_eq!(trade("/trade Mara", &partners), nothing);
    assert_eq!(trade("/trade Zed", &partners), nothing);
    assert_eq!(trade("/trade bo", &partners), nothing);
    assert_eq!(trade("/trade", &partners), nothing);
    partners.busy = true;
    assert_eq!(trade("/trade mara tull, baker", &partners), nothing);
    let said: Vec<String> = chat.tabs[0]
        .lines
        .iter()
        .map(|line| line.text.clone())
        .collect();
    assert_eq!(
        said,
        [
            "Nobody called Mara is near enough to trade.",
            "Nobody called Zed is near enough to trade.",
            "Bo won't trade.",
            "/trade name: trade with someone near enough, as the trade window lists them.",
            "Finish or cancel the trade you are in first.",
        ]
    );
}

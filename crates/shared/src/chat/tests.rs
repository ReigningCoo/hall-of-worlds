use super::*;
use crate::id::Id;
use crate::item_text::item_token;
use crate::lang::{Args, Lang, Language};

fn tell(to: &str, text: &str) -> Command {
    Command::Tell {
        to: to.into(),
        text: text.into(),
    }
}

#[test]
fn plain_words_are_said_and_commands_read() {
    assert_eq!(parse("  hello there "), Command::Say("hello there".into()));
    assert_eq!(parse("/s hi"), Command::Say("hi".into()));
    assert_eq!(parse("//shrug"), Command::Say("/shrug".into()));
    assert_eq!(parse("/me waves"), Command::Me("waves".into()));
    assert_eq!(parse("/EMOTE waves"), Command::Me("waves".into()));
    assert_eq!(parse("/r ok"), Command::Reply("ok".into()));
    assert_eq!(parse("/help"), Command::Help);
    assert_eq!(parse("/?"), Command::Help);
    assert_eq!(
        parse("/claim  ABC123 "),
        Command::Claim {
            code: "ABC123".into()
        }
    );
    assert_eq!(parse("/dance now"), Command::Unknown("dance".into()));
    assert_eq!(parse(""), Command::Say(String::new()));
}

#[test]
fn tells_read_a_name_then_the_words() {
    assert_eq!(parse("/tell Brin hello you"), tell("Brin", "hello you"));
    assert_eq!(parse("/w Brin"), tell("Brin", ""));
    assert_eq!(parse("/t \"Mara Tull\" hi"), tell("Mara Tull", "hi"));
    assert_eq!(parse("/whisper \"Mara Tull"), tell("Mara Tull", ""));
    assert_eq!(parse("/tell"), Command::Unknown("tell".into()));
    assert_eq!(parse("/tell \"\" hi"), Command::Unknown("tell".into()));
}

#[test]
fn the_speaker_is_coloured_by_where_they_are() {
    assert_eq!(Where::of(1, false, 1), Where::Same);
    assert_eq!(Where::of(1, false, 2), Where::Elsewhere);
    assert_eq!(Where::of(1, true, 1), Where::HallOrInn);
    assert_eq!(Where::of(1, true, 2), Where::HallOrInn);
}

#[test]
fn items_count_as_one_character() {
    let item = item_token(Id::for_test(7));
    assert_eq!(length(&format!("a {item} b")), 5);
    assert!(fits(&"x".repeat(MAX_CHAT)));
    assert!(!fits(&"x".repeat(MAX_CHAT + 1)));
    assert!(fits(&format!("{}{item}", "x".repeat(MAX_CHAT - 1))));
}

#[test]
fn a_full_line_fits_whatever_it_is_written_with() {
    let item = item_token(Id::for_test(7));
    let kind = format!("${{kind:herb:{}}}", "a".repeat(80 - "herb:".len()));
    // Accents, right to left, letters of four bytes, items, and the longest
    // kinds there can be.
    for one in ["é", "ש", "م", "\u{1F409}", &item, &kind] {
        assert!(fits(&one.repeat(MAX_CHAT)), "{one}");
        assert!(!fits(&one.repeat(MAX_CHAT + 1)), "{one}");
    }
}

#[test]
fn lines_are_cleaned_and_items_swapped() {
    assert_eq!(clean(" a\nb\tc\u{7} "), "a b c");
    let (old, new) = (Id::for_test(1), Id::for_test(2));
    let text = format!("see {} and ${{kind:egg}}!", item_token(old));
    let swapped = swap_items(&text, |id| if id == old { new } else { id });
    assert_eq!(
        swapped,
        format!("see {} and ${{kind:egg}}!", item_token(new))
    );
}

#[test]
fn five_lines_come_at_once_then_one_a_second() {
    let mut rate = ChatRate::default();
    for _ in 0..RATE_LINES {
        assert!(rate.allow(100));
    }
    assert!(!rate.allow(100));
    assert!(!rate.allow(119));
    assert!(rate.allow(120));
    assert!(!rate.allow(120));
    // Quiet for long enough, it is full again.
    for _ in 0..RATE_LINES {
        assert!(rate.allow(1_000));
    }
}

#[test]
fn asks_never_show_their_words() {
    let shown = format!("{:?}", ChatAsk::Claim("SECRET".into()));
    assert!(!shown.contains("SECRET"), "{shown}");
    let shown = format!("{:?}", ChatAsk::Say("hello".into()));
    assert!(!shown.contains("hello"), "{shown}");
}

#[test]
fn every_system_line_is_worded() {
    let lang = Lang::new(Language::English);
    for line in SystemLine::SAMPLES {
        let chat = ChatLine::system(line.clone());
        let args = chat
            .args
            .iter()
            .fold(Args::new(), |args, (key, value)| args.text(key, value));
        let words = lang.render(&chat.text, &args);
        assert!(words.is_ok(), "{line:?}: {words:?}");
    }
}

#[test]
fn trade_reads_the_whole_rest_as_a_name() {
    let trade = |with: &str| Command::Trade { with: with.into() };
    assert_eq!(parse("/trade Mara"), trade("Mara"));
    assert_eq!(
        parse("/TRADE  Mara Tull, baker "),
        trade("Mara Tull, baker")
    );
    assert_eq!(
        parse("/trade \"Mara Tull, baker\""),
        trade("Mara Tull, baker")
    );
    assert_eq!(parse("/trade \"Mara"), trade("Mara"));
    assert_eq!(parse("/trade"), trade(""));
}

#[test]
fn commands_are_named_for_completing() {
    for word in COMMANDS {
        assert_ne!(parse(&format!("/{word} x")), Command::Unknown(word.into()));
    }
    assert!(COMMANDS.is_sorted());
    assert_eq!(target_of("Whisper"), Some(Target::Player));
    assert_eq!(target_of("trade"), Some(Target::TradePartner));
    assert_eq!(target_of("me"), None);
    assert!(complete_alone("help"));
    assert!(!complete_alone("trade"));
    assert!(GROUP_SUBCOMMANDS.is_sorted());
    for sub in GROUP_SUBCOMMANDS {
        assert!(super::group_command::parse_group(sub).is_ok(), "{sub}");
    }
    assert_eq!(group_target("Invite"), Some(Target::Player));
    assert_eq!(group_target("kick"), Some(Target::Member));
    assert_eq!(group_target("cancel"), Some(Target::Invited));
    assert_eq!(group_target("leave"), None);
    assert!(group_alone("leave"));
    assert!(!group_alone("invite"));
}

#[test]
fn group_reads_its_subcommands() {
    use GroupCommand as G;
    let group = |line: &str| match parse(line) {
        Command::Group(group) => Some(group),
        _ => None,
    };
    assert_eq!(group("/group"), Some(G::Panel));
    assert_eq!(group("/GROUP invite Ana"), Some(G::Invite("Ana".into())));
    assert_eq!(
        group("/group invite \"Old Tom\""),
        Some(G::Invite("Old Tom".into()))
    );
    assert_eq!(group("/group cancel Ana"), Some(G::Cancel("Ana".into())));
    assert_eq!(group("/group remove Ana"), Some(G::Remove("Ana".into())));
    assert_eq!(group("/group promote Ana"), Some(G::Promote("Ana".into())));
    assert_eq!(group("/group leave"), Some(G::Leave));
    assert_eq!(group("/group chat"), Some(G::Chat(String::new())));
    assert_eq!(group("/group chat hi all"), Some(G::Chat("hi all".into())));
    assert_eq!(group("/g hi all"), Some(G::Chat("hi all".into())));
    assert_eq!(
        parse("/group dance"),
        Command::Unknown("group dance".into())
    );
}

#[test]
fn a_line_stays_one_line_in_its_own_direction() {
    let typed = " one\u{2028}two\u{2029}three\nfour\u{202E}five\u{2066}six\u{2069} ";
    assert_eq!(clean(typed), "one two three fourfivesix");
    assert_eq!(
        clean("caf\u{e9} \u{5e9}\u{5dc}\u{5d5}\u{5dd}"),
        "caf\u{e9} \u{5e9}\u{5dc}\u{5d5}\u{5dd}"
    );
}

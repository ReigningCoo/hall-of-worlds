use super::*;

fn players() -> Vec<String> {
    ["Bo", "Bobby", "Mara Tull"].map(String::from).to_vec()
}

fn partners() -> Vec<String> {
    [
        "Mara Tull, baker",
        "Elien Radwell, tavern keeper",
        "Human 2",
    ]
    .map(String::from)
    .to_vec()
}

fn complete_in(text: &str) -> Option<Completion> {
    let (players, partners) = (players(), partners());
    let names = Names {
        players: &players,
        partners: &partners,
        members: &[],
        invited: &[],
    };
    complete(text, names)
}

/// The suggestions Tab shows in turn, starting from the first.
fn cycle(text: &str, back: bool) -> Vec<String> {
    let Some(mut found) = complete_in(text) else {
        return Vec::new();
    };
    (0..found.matches.len())
        .map(|_| {
            let shown = found.suggestion();
            found.cycle(back);
            shown
        })
        .collect()
}

#[test]
fn command_words_complete_alphabetically_and_wrap() {
    assert_eq!(cycle("/t", false), ["ell", "rade"]);
    assert_eq!(
        cycle("/t", true),
        ["ell", "rade"].map(String::from).to_vec()
    );
    let mut found = complete_in("/t").unwrap();
    found.cycle(true);
    assert_eq!(found.suggestion(), "rade");
    found.cycle(false);
    assert_eq!(found.suggestion(), "ell");
    assert_eq!(cycle("/", false).len(), COMMANDS.len());
    assert_eq!(cycle("/HE", false), ["lp"]);
}

#[test]
fn spaces_after_a_partial_word_are_left_off() {
    let found = complete_in("/tr  ").unwrap();
    assert_eq!(found.shown(), "/tr");
    assert_eq!(found.suggestion(), "ade");
    assert_eq!(found.taken(true), "/trade ");
}

#[test]
fn nothing_to_add_shows_nothing() {
    assert_eq!(complete_in("/me"), None);
    assert_eq!(complete_in("/x"), None);
    assert_eq!(complete_in("/tell Zed"), None);
    assert_eq!(complete_in("hello"), None);
    assert_eq!(complete_in("//t"), None);
}

#[test]
fn taking_puts_the_rest_in() {
    let found = complete_in("/t").unwrap();
    assert_eq!(found.taken(false), "/tell");
    assert_eq!(found.taken(true), "/tell ");
    assert!(!found.sends());
    let help = complete_in("/he").unwrap();
    assert_eq!(help.taken(false), "/help");
    assert!(help.sends());
}

#[test]
fn tell_completes_players_quoting_names_with_spaces() {
    assert_eq!(cycle("/tell ", false), ["Bo", "Bobby", "\"Mara Tull\""]);
    assert_eq!(cycle("/w b", false), ["o", "obby"]);
    let mara = complete_in("/tell m").unwrap();
    assert_eq!(mara.suggestion(), "ara Tull\"");
    assert_eq!(mara.taken(true), "/tell \"Mara Tull\" ");
    assert!(!mara.sends());
    let quoted = complete_in("/tell \"Mara T").unwrap();
    assert_eq!(quoted.suggestion(), "ull\"");
    assert_eq!(quoted.taken(false), "/tell \"Mara Tull\"");
    // Past the name, the words aren't completed.
    assert_eq!(complete_in("/tell Bo hi"), None);
}

#[test]
fn trade_completes_the_dropdown_in_order() {
    let all = cycle("/trade ", false);
    assert_eq!(all[0], "\"Mara Tull, baker\"");
    assert_eq!(all.len(), 3);
    let human = complete_in("/trade hum").unwrap();
    assert_eq!(human.taken(false), "/trade \"Human 2\"");
    assert!(human.sends());
    // The whole rest is the name, spaces and all.
    assert_eq!(cycle("/trade Elien R", false), ["adwell, tavern keeper\""]);
}

#[test]
fn at_completes_players_after_a_word_break() {
    assert_eq!(cycle("hi @", false), ["Bo", "Bobby", "Mara Tull"]);
    assert_eq!(cycle("@b", false), ["o", "obby"]);
    assert_eq!(cycle("(@bob", false), ["by"]);
    assert_eq!(cycle("/me waves at @Ma", false), ["ra Tull"]);
    assert_eq!(complete_in("a@b"), None);
    assert_eq!(complete_in("@Bo hi"), None);
    let found = complete_in("hi @ma").unwrap();
    assert_eq!(found.taken(false), "hi @Mara Tull");
    assert!(!found.sends());
}

#[test]
fn typing_through_moves_letters_across_in_its_case() {
    let mut found = complete_in("/tell m").unwrap();
    assert_eq!(found.type_through('A'), Some("/tell ma".into()));
    assert_eq!(found.suggestion(), "ra Tull\"");
    assert_eq!(found.type_through('x'), None);
    let mut found = complete_in("@").unwrap();
    assert_eq!(found.type_through('b'), Some("@B".into()));
    // Only the matches still fitting are cycled through.
    found.cycle(false);
    assert_eq!(found.suggestion(), "obby");
    found.cycle(false);
    assert_eq!(found.suggestion(), "o");
}

#[test]
fn typing_the_closing_quote_takes_the_name() {
    let mut found = complete_in("/tell ").unwrap();
    found.cycle(true);
    assert_eq!(found.type_through('"'), Some("/tell \"".into()));
    assert_eq!(found.suggestion(), "Mara Tull\"");
    let mut found = complete_in("/tell \"Mara Tull").unwrap();
    assert_eq!(found.suggestion(), "\"");
    assert_eq!(found.type_through('"'), Some("/tell \"Mara Tull\"".into()));
}

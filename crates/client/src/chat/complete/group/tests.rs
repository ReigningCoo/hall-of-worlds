use super::super::{Completion, Names, complete};

fn complete_in(text: &str) -> Option<Completion> {
    let players = ["Bo", "Mara Tull"].map(String::from);
    let members = ["Bob", "Cid Ward"].map(String::from);
    let invited = ["Dee"].map(String::from);
    let names = Names {
        players: &players,
        partners: &[],
        members: &members,
        invited: &invited,
    };
    complete(text, names)
}

/// The suggestions Tab shows in turn.
fn cycle(text: &str) -> Vec<String> {
    let Some(mut found) = complete_in(text) else {
        return Vec::new();
    };
    (0..found.matches.len())
        .map(|_| {
            let shown = found.suggestion();
            found.cycle(false);
            shown
        })
        .collect()
}

#[test]
fn subcommands_complete_after_group() {
    assert_eq!(cycle("/group c"), ["ancel", "hat"]);
    assert_eq!(cycle("/GROUP p"), ["romote"]);
    assert_eq!(cycle("/group ").len(), 6);
    let found = complete_in("/group l").unwrap();
    assert_eq!(found.taken(false), "/group leave");
    assert!(found.sends());
    assert!(!complete_in("/group i").unwrap().sends());
}

#[test]
fn each_subcommand_completes_its_own_names() {
    assert_eq!(cycle("/group invite "), ["Bo", "\"Mara Tull\""]);
    assert_eq!(cycle("/group remove "), ["Bob", "\"Cid Ward\""]);
    assert_eq!(cycle("/group kick c"), ["id Ward\""]);
    assert_eq!(cycle("/group promote \"C"), ["id Ward\""]);
    assert_eq!(cycle("/group cancel "), ["Dee"]);
    assert!(complete_in("/group leave ").is_none());
    assert!(complete_in("/group chat B").is_none());
}

#[test]
fn a_name_completed_sends_the_command() {
    let found = complete_in("/group remove Cid").unwrap();
    assert_eq!(found.taken(false), "/group remove \"Cid Ward\"");
    assert!(found.sends());
}

use shared::id::Id;
use shared::protocol::CharacterId;

use super::{open_paths, set_open};
use crate::common::{CurrentCharacter, Preferences};

#[test]
fn rows_open_and_close_once() {
    let mut paths = Vec::new();
    assert!(set_open(&mut paths, "combat", true));
    assert!(!set_open(&mut paths, "combat", true), "open already");
    assert!(set_open(&mut paths, "combat/melee", true));
    assert!(set_open(&mut paths, "combat", false));
    assert_eq!(paths, ["combat/melee"]);
    assert!(!set_open(&mut paths, "lore", false), "never open");
}

#[test]
fn each_character_on_each_server_has_their_own() {
    let one = CharacterId(Id::for_test(1));
    let two = CharacterId(Id::for_test(2));
    let mut preferences = Preferences::default();
    let here = preferences
        .open_skills
        .entry("built-in".into())
        .or_default();
    here.insert(one, vec!["lore".into()]);
    let playing = |server: &str, id| CurrentCharacter {
        server: server.into(),
        id,
    };
    assert_eq!(
        open_paths(&preferences, &playing("built-in", Some(one))),
        ["lore"]
    );
    assert!(open_paths(&preferences, &playing("built-in", Some(two))).is_empty());
    assert!(open_paths(&preferences, &playing("wss://elsewhere", Some(one))).is_empty());
    assert!(open_paths(&preferences, &playing("built-in", None)).is_empty());
}

use std::fs;
use std::path::PathBuf;

use shared::grimoire::Role;

use super::*;

/// A folder of its own for this test, emptied.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join("how-grimoire-mods").join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn written(spells: &[shared::grimoire::GrimoireSpell]) -> String {
    ron::ser::to_string_pretty(&spells.to_vec(), Default::default()).unwrap()
}

#[test]
fn without_mods_the_games_grimoire_is_all_there_is() {
    let empty = folder("none");
    assert_eq!(with_mods(&empty.join("grimoire")), Grimoire::built_in());
    assert_eq!(*load(None), Grimoire::built_in());
}

#[test]
fn mods_replace_and_add_spells_and_wrong_files_are_left_out() {
    let folder = folder("some");
    let game = Grimoire::built_in();
    let mut mend = game.get("mend").expect("the game's mend").clone();
    mend.roles = vec![Role::HealSelf, Role::HealFriend];
    let mut added = mend.clone();
    added.key = "mod_mend".to_owned();
    fs::write(folder.join("a.ron"), written(&[mend, added])).unwrap();
    let mut wrong = game.get("mend").unwrap().clone();
    wrong.key = "Not A Key".to_owned();
    fs::write(folder.join("b.ron"), written(&[wrong])).unwrap();
    fs::write(folder.join("c.ron"), "not a list").unwrap();
    fs::write(folder.join("notes.txt"), "not a mod").unwrap();
    let grimoire = with_mods(&folder);
    assert_eq!(grimoire.len(), game.len() + 1);
    assert!(grimoire.get("mend").unwrap().has(Role::HealFriend));
    assert!(grimoire.get("mod_mend").is_some());
}

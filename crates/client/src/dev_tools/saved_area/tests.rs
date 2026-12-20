use shared::creature::CreatureKind;
use shared::protocol::SavedAreaAsk;
use shared::site::DevMobs;

use super::parse_saved_area;

#[test]
fn a_name_alone_has_the_files_own_mobs() {
    let ask = parse_saved_area("tavern").unwrap();
    let mobs = DevMobs::Default;
    assert_eq!(
        ask,
        SavedAreaAsk::Enter {
            name: "tavern".into(),
            mobs
        }
    );
}

#[test]
fn mobs_and_a_count_may_follow() {
    let none = parse_saved_area("tavern,none").unwrap();
    let mobs = DevMobs::None;
    assert_eq!(
        none,
        SavedAreaAsk::Enter {
            name: "tavern".into(),
            mobs
        }
    );
    let wolves = parse_saved_area("tavern, wolf, 5").unwrap();
    let mobs = DevMobs::Kind {
        kind: CreatureKind::Wolf,
        count: 5,
    };
    assert_eq!(
        wolves,
        SavedAreaAsk::Enter {
            name: "tavern".into(),
            mobs
        }
    );
}

#[test]
fn no_name_or_a_bad_count_is_refused() {
    assert!(parse_saved_area("").is_err());
    assert!(parse_saved_area("tavern,wolf,many").is_err());
}

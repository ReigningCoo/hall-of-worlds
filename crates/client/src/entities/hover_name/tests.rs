use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::lang::{Lang, Language};
use shared::mob::{EntityLook, MobTitle, Occupation};
use shared::story::Person;

use super::hover_name;

fn look(title: Option<MobTitle>) -> EntityLook {
    EntityLook {
        id: shared::id::Id::for_test(7),
        kind: CreatureKind::Human,
        gender: Gender::Female,
        name: None,
        appearance: shared::sheet::Appearance::default(),
        feeling: shared::sheet::Feeling::Friendly,
        x: 0,
        y: 0,
        worn: Vec::new(),
        mark: None,
        heading: shared::facing::Heading::WEST,
        boss: None,
        stage: shared::livestock::Stage::Adult,
        light: 0,
        never_trades: false,
        sneaking: false,
        title,
        size: None,
        flight: None,
    }
}

#[test]
fn a_named_mob_goes_by_its_name_and_occupation_others_by_their_kind() {
    let lang = Lang::new(Language::English);
    let title = MobTitle {
        person: Person {
            kind: CreatureKind::Human,
            gender: Gender::Female,
            given: "Mara".into(),
            family: Some("Tull".into()),
        },
        occupation: Occupation::Waiter,
    };
    assert_eq!(hover_name(&look(Some(title)), &lang).0, "Mara Tull, waiter");
    assert_eq!(hover_name(&look(None), &lang).0, "Human");
}

#[test]
fn a_hive_member_goes_by_its_colour_and_caste() {
    use shared::behaviour::Caste;
    use shared::sheet::Trait;
    let lang = Lang::new(Language::English);
    let ant = |colour: u8, caste: Caste| {
        let mut appearance = shared::sheet::Appearance::default();
        appearance.0.insert(Trait::CoatColour, colour);
        caste.show_on(&mut appearance);
        let look = EntityLook {
            kind: CreatureKind::GiantAnt,
            appearance,
            ..look(None)
        };
        hover_name(&look, &lang).0
    };
    assert_eq!(ant(0, Caste::Worker), "Giant Ant Worker");
    assert_eq!(ant(1, Caste::Soldier), "Giant Red Ant Soldier");
    assert_eq!(ant(1, Caste::Queen), "Giant Red Ant Queen");
}

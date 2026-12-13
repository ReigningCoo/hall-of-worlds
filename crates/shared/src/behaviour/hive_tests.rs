use super::*;
use crate::creature::CreatureKind::{self, GiantAnt, Wolf};
use crate::sheet::{Appearance, Attributes};

fn ants() -> &'static BehaviourDef {
    Behaviours::built_in_ref().of(GiantAnt)
}

#[test]
fn giant_ants_come_in_a_black_and_a_red_breed() {
    let keys: Vec<_> = ants().breeds.iter().map(|b| b.key.as_str()).collect();
    assert_eq!(keys, ["black", "red"]);
    let (black, red) = (&ants().breeds[0], &ants().breeds[1]);
    assert_eq!(
        (black.defence, red.defence),
        (Defence::Queen, Defence::Member)
    );
    assert!(red.sting && !black.sting);
    assert!(red.castes.soldiers > black.castes.soldiers);
}

#[test]
fn only_hive_races_have_breeds() {
    for kind in CreatureKind::ALL {
        let def = Behaviours::built_in_ref().of(kind);
        assert_eq!(def.breeds.is_empty(), kind != GiantAnt, "{kind:?}");
    }
}

#[test]
fn every_breed_is_rolled_by_some_hive() {
    let breeds = &ants().breeds;
    for at in 0..breeds.len() {
        assert!(
            (0..200).any(|n| Breed::rolled(breeds, Family(n)).map(|(i, _)| i) == Some(at)),
            "{at}"
        );
    }
    assert!(Breed::rolled(&[], Family(1)).is_none());
}

#[test]
fn a_breed_with_a_colour_its_race_lacks_is_refused() {
    let mut def = ants().clone();
    def.breeds[0].colour = "Tartan".into();
    assert!(def.check().is_err());
    let mut def = ants().clone();
    def.breeds[1].key = "black".into();
    assert!(def.check().is_err());
    let mut def = ants().clone();
    def.breeds[0].members = (5, 2);
    assert!(def.check().is_err());
    let mut def = ants().clone();
    def.breeds[0].weights.protecting = 101;
    assert!(def.check().is_err());
    // A wolf lives in no hive.
    let mut wolf = Behaviours::built_in_ref().of(Wolf).clone();
    wolf.breeds = vec![ants().breeds[0].clone()];
    assert!(wolf.check().is_err());
}

#[test]
fn soldiers_are_stronger_and_scouts_quicker_than_workers() {
    let race = Attributes::all(100);
    let worker = Caste::Worker.attributes(&race);
    assert_eq!(worker, race);
    assert!(Caste::Soldier.attributes(&race).strength > worker.strength);
    assert!(Caste::Scout.attributes(&race).agility > worker.agility);
    assert!(Caste::Queen.attributes(&race).toughness > worker.toughness);
}

#[test]
fn a_queen_is_a_size_bigger() {
    let race = GiantAnt.def().size;
    assert_eq!(Caste::Worker.size(race), race);
    assert_eq!(Caste::Queen.size(race), race.stepped(1));
}

#[test]
fn a_caste_shown_on_a_look_is_read_back() {
    for caste in Caste::ALL {
        let mut look = Appearance::default();
        caste.show_on(&mut look);
        assert_eq!(Caste::of_look(&look, GiantAnt), Some(caste));
        assert_eq!(Caste::of_look(&look, Wolf), None);
    }
}

use shared::creature::CreatureKind;

use super::*;

const PEOPLES: [CreatureKind; 7] = [
    CreatureKind::Human,
    CreatureKind::Halfling,
    CreatureKind::Dwarf,
    CreatureKind::Elf,
    CreatureKind::Orc,
    CreatureKind::Goblin,
    CreatureKind::Giant,
];

fn build(kind: CreatureKind, sex: Gender) -> Build {
    Build::of(&Layout::of_gender(kind, sex).expect("a body"))
}

#[test]
fn nobody_is_broader_than_what_worn_things_are_made_to_fit() {
    for kind in PEOPLES {
        for sex in Gender::ALL {
            let build = build(kind, sex);
            let all = [build.across, build.front, build.back, build.arm, build.leg];
            let most =
                (all.iter().flatten().chain(&build.slope)).fold(build.neck, |a, b| a.max(*b));
            assert!(most <= 1.0, "{kind:?} {sex:?}: {build:?}");
        }
    }
}

#[test]
fn men_are_broader_in_the_shoulder_and_women_slimmer_in_the_waist() {
    for kind in PEOPLES {
        let [man, woman, neither] =
            [Gender::Male, Gender::Female, Gender::Neutral].map(|sex| build(kind, sex));
        assert!(man.across[3] > woman.across[3], "{kind:?}");
        assert!(man.across[1] > woman.across[1], "{kind:?}");
        assert!(woman.across[0] >= man.across[0], "{kind:?}");
        let between = (woman.across[3]..=man.across[3]).contains(&neither.across[3]);
        assert!(between, "{kind:?}");
    }
}

#[test]
fn between_places_is_between_their_values() {
    let (places, values) = ([0.0, 1.0, 2.0, 4.0], [1.0, 2.0, 0.0, 4.0]);
    for (at, value) in [(-1.0, 1.0), (0.5, 1.5), (2.0, 0.0), (3.0, 2.0), (9.0, 4.0)] {
        assert_eq!(between(&places, &values, at), value, "{at}");
    }
}

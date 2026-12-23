use super::bumps::bump;
use super::*;

const PEOPLES: [People; 7] = [
    People::Human,
    People::Halfling,
    People::Dwarf,
    People::Elf,
    People::Orc,
    People::Goblin,
    People::Giant,
];

#[test]
fn a_push_is_strongest_where_it_is_and_none_across_the_middle() {
    let bumps = [bump((20.0, 0.0), (10.0, 10.0), [0.1, 0.0, 0.2])];
    assert_eq!(pushed(&bumps, (20.0, 0.0)), Vec3::new(0.1, 0.0, 0.2));
    assert!(pushed(&bumps, (30.0, 0.0)).z < 0.1);
    assert!(pushed(&bumps, (90.0, 0.0)).length() < 1.0e-6);
    assert_eq!(pushed(&bumps, (0.0, 0.0)).x, 0.0);
}

#[test]
fn men_have_squarer_jaws_and_thicker_brows_than_women() {
    for people in PEOPLES {
        let [man, woman] = [Gender::Male, Gender::Female].map(|sex| Features::of(people, sex));
        assert!(man.jaw > woman.jaw, "{people:?}");
        assert!(man.brows[0] > woman.brows[0], "{people:?}");
        assert!(man.lips[1] < woman.lips[1], "{people:?}");
    }
}

#[test]
fn an_eye_grows_and_turns_about_its_middle() {
    for people in PEOPLES {
        let eyes = Features::of(people, Gender::Neutral).eyes;
        let (turn, rise) = eyes.at((EYE.x, EYE.y));
        assert!((turn - EYE.x).abs() + (rise - EYE.y).abs() < 1.0e-4);
        // Its two corners never meet its fellow's or go round the side of the head.
        let [inner, outer] = [14.0, 38.0].map(|turn| eyes.at((turn, -3.0)).0);
        assert!(inner > 9.0 && outer < 43.0, "{people:?}: {inner} {outer}");
    }
}

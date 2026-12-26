use super::*;

const ADDRESS: GateCode = GateCode([4, 9, 4, 0, 31, 9, 2]);

fn percent(skills: &Skills, rune: u8) -> u32 {
    skills.percent(skill_of(rune).unwrap())
}

#[test]
fn every_rune_has_its_own_skill_in_order() {
    let keys: Vec<_> = (0..32).map(|rune| skill_of(rune).unwrap().key()).collect();
    assert_eq!(
        keys.join(" "),
        "feoh ur thorn os rad cen gyfu wynn haegl nyd is ger eoh peorth eolh sigel \
         tiw beorc eh mann lagu ing ethel daeg ac yr ior ear gar calc cweorth stan"
    );
    assert_eq!((skill_of(32), skill_of(255)), (None, None));
}

#[test]
fn a_gate_teaches_one_rune_and_gives_the_others_points() {
    let mut skills = Skills::default();
    assert_eq!(learn_from_gate(&mut skills, ADDRESS), Some(4));
    let percents = [4, 9, 0, 31, 2].map(|rune| percent(&skills, rune));
    assert_eq!(percents, [50, 5, 5, 5, 5]);
    assert_eq!(skills.known().count(), 5, "nothing flows up to Runes");
    assert_eq!(KnownRunes::of(&skills).iter().collect::<Vec<_>>(), [4]);
    // The next teaches the next, and the known one gains.
    assert_eq!(learn_from_gate(&mut skills, ADDRESS), Some(9));
    let percents = [4, 9, 0, 31, 2].map(|rune| percent(&skills, rune));
    assert_eq!(percents, [55, 50, 10, 10, 10]);
}

#[test]
fn points_alone_teach_a_rune_in_the_end_and_stop_at_75() {
    let mut skills = Skills::default();
    // Always taught the first, so the last only ever gains points.
    let last = |first| GateCode([first, 20, 20, 20, 20, 20, 20]);
    for first in 0..9 {
        assert_eq!(learn_from_gate(&mut skills, last(first)), Some(first));
        assert!(!KnownRunes::of(&skills).knows(20));
    }
    learn_from_gate(&mut skills, last(9));
    assert!(KnownRunes::of(&skills).knows(20));
    for _ in 0..10 {
        assert_eq!(learn_from_gate(&mut skills, last(9)), None);
    }
    assert_eq!((percent(&skills, 20), percent(&skills, 9)), (75, 75));
}

#[test]
fn a_known_rune_is_never_lost_to_rust() {
    let mut skills = Skills::default();
    teach(&mut skills, 7);
    skills.rust_for_hours(24);
    assert_eq!(percent(&skills, 7), 48);
    assert!(KnownRunes::of(&skills).knows(7));
    // Just short of it isn't known.
    skills.practise(skill_of(8).unwrap(), practice_for(50) - 1);
    assert!(!KnownRunes::of(&skills).knows(8));
}

#[test]
fn teaching_never_takes_anything_away() {
    let mut skills = Skills::default();
    skills.set_percent(skill_of(7).unwrap(), 90);
    teach(&mut skills, 7);
    teach(&mut skills, 200);
    assert_eq!(percent(&skills, 7), 90);
}

use super::*;
use crate::skill::practice_for;

#[test]
fn points_are_given_to_that_node_alone_up_to_the_limit() {
    let feoh = SkillId::find("runes/feoh").unwrap();
    let mut skills = Skills::default();
    for percent in (5..=75).step_by(5) {
        assert!(skills.give(feoh, 5, 75));
        assert_eq!(skills.practice(feoh), practice_for(percent));
    }
    assert!(!skills.give(feoh, 5, 75));
    assert!(!skills.knows(feoh.parent().unwrap()));
    // Near the limit, only as far as it; past it, nothing is taken.
    skills.set_percent(feoh, 73);
    assert!(skills.give(feoh, 5, 75));
    assert_eq!(skills.percent(feoh), 75);
    skills.set_percent(feoh, 90);
    assert!(!skills.give(feoh, 5, 75));
    assert_eq!(skills.percent(feoh), 90);
}

#[test]
fn points_add_to_a_percentage_that_is_not_whole() {
    let feoh = SkillId::find("runes/feoh").unwrap();
    for practice in [1, 77, 12_345, 124_999, 400_000] {
        let mut skills = Skills::default();
        skills.practise(feoh, practice);
        let before = skills.value(feoh);
        assert!(skills.give(feoh, 5, 75));
        let expected = (before + 500).min(7500);
        assert!((expected..=expected + 1).contains(&skills.value(feoh)));
    }
}

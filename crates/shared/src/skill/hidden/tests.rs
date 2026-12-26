use super::*;

fn find(path: &str) -> SkillId {
    SkillId::find(path).unwrap()
}

#[test]
fn runes_and_nothing_else_are_hidden() {
    for id in SkillId::all() {
        assert_eq!(id.is_hidden(), id.path().starts_with("runes"));
    }
    assert!(SkillId::shown().all(|id| !id.is_hidden()));
    let mut skills = Skills::default();
    skills.practise(find("runes/feoh"), 100);
    skills.practise(find("lore"), 100);
    assert!(skills.knows(find("runes")), "practice flows up");
    assert_eq!(skills.known_shown().collect::<Vec<_>>(), [find("lore")]);
}

#[test]
fn hidden_skills_are_carried_over_and_no_others() {
    let (feoh, ur, lore) = (find("runes/feoh"), find("runes/ur"), find("lore"));
    let mut old = Skills::default();
    old.practise(feoh, 100);
    old.practise(lore, 100);
    let mut new = Skills::default();
    new.practise(ur, 100);
    new.take_hidden(&old);
    assert_eq!(new.practice(feoh), 100);
    assert!(!new.knows(ur) && !new.knows(lore));
}

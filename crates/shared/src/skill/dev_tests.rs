use super::*;

fn first_leaf() -> SkillId {
    SkillId::all()
        .find(|id| id.children().is_empty() && id.depth() > 1)
        .expect("a leaf under a top level")
}

#[test]
fn a_percentage_is_set_on_that_node_alone() {
    let mut skills = Skills::default();
    let leaf = first_leaf();
    skills.set_percent(leaf, 50);
    assert_eq!(skills.percent(leaf), 50);
    assert_eq!(skills.practice(leaf), 125_000);
    let parent = leaf.parent().expect("a parent");
    assert!(!skills.knows(parent));
    skills.set_percent(leaf, 100);
    assert_eq!(skills.practice(leaf), 1_000_000);
    skills.set_percent(leaf, 0);
    assert!(!skills.knows(leaf));
}

#[test]
fn learning_flows_up_and_forgetting_takes_what_is_under() {
    let mut skills = Skills::default();
    let leaf = first_leaf();
    skills.learn(leaf);
    assert_eq!(skills.percent(leaf), DEV_LEARN_PERCENT);
    let top = leaf.upwards().last().expect("a top level");
    assert!(skills.knows(top));
    skills.forget(top);
    assert!(skills.is_empty());
}

#[test]
fn everything_can_be_set_and_cleared() {
    let mut skills = Skills::default();
    skills.set_all(20);
    assert!(SkillId::shown().all(|id| skills.percent(id) == 20));
    let hidden = SkillId::find("runes/feoh").unwrap();
    assert!(!skills.knows(hidden));
    skills.set_percent(hidden, 50);
    skills.clear();
    assert_eq!(
        skills.known().map(|(id, _)| id).collect::<Vec<_>>(),
        [hidden]
    );
    assert_eq!(practice_for(5000), practice_for(1625));
}

#[test]
fn clocks_pushed_on_keep_what_was_set_from_rusting_at_once() {
    let played = 100 * HOUR;
    let leaf = SkillId::all()
        .find(|id| id.children().is_empty() && id.rust().disuse_after.is_some())
        .expect("one that rusts by disuse");
    let mut skills = Skills::default();
    skills.set_percent(leaf, 50);
    assert!(skills.clone().rust(played), "unused since the start");
    skills.push_clocks(leaf, played);
    assert!(!skills.rust(played));
    assert_eq!(skills.percent(leaf), 50);
}

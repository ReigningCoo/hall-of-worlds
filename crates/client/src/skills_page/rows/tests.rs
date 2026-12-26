use shared::skill::{SkillId, Skills};

use super::{all_rows, known_rows as rows};

fn find(path: &str) -> SkillId {
    SkillId::find(path).unwrap()
}

#[test]
fn rows_nest_under_their_known_parents_in_order() {
    let mut skills = Skills::default();
    skills.practise(find("lore/history"), 100);
    skills.practise(find("athletics/climbing"), 100);
    let rows = rows(&skills);
    let athletics = find("athletics");
    let climbing = find("athletics/climbing");
    let ids: Vec<SkillId> = rows.iter().map(|row| row.id).collect();
    // Parents before children, branch by branch, as the tree is.
    let at = |id| ids.iter().position(|it| *it == id).unwrap();
    assert!(at(athletics) < at(climbing));
    assert!(at(climbing) < at(find("lore")));
    let row = |id| *rows.iter().find(|row| row.id == id).unwrap();
    assert_eq!(row(athletics).under, None);
    assert_eq!(row(athletics).depth, 0);
    assert!(row(athletics).branch);
    assert_eq!(row(climbing).under, Some(athletics));
    assert_eq!(row(climbing).depth, 1);
    assert!(!row(climbing).branch, "nothing known under it: a leaf");
}

#[test]
fn nothing_known_or_only_runes_is_no_rows() {
    let mut skills = Skills::default();
    skills.practise(find("runes/feoh"), 100);
    assert!(rows(&skills).is_empty());
    assert!(rows(&Skills::default()).is_empty());
}

#[test]
fn every_skill_has_a_row_under_its_parent() {
    let rows = all_rows();
    assert_eq!(rows.len(), SkillId::shown().count());
    let row = |id| *rows.iter().find(|row| row.id == id).unwrap();
    assert!(rows.iter().all(|row| !row.id.is_hidden()));
    let combat = find("combat");
    assert_eq!(row(combat).depth, 0);
    assert!(row(combat).branch);
    let melee = find("combat/melee");
    assert_eq!(row(melee).under, Some(combat));
    assert_eq!(row(melee).depth, 1);
    let leaf = rows.iter().find(|row| !row.branch).unwrap();
    assert!(leaf.id.children().is_empty());
}

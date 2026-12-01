//! The skill tree's blunt weapons (blunt weapons plan PR 2).

use super::*;

/// The leaves the tree had for blunt weapons before they were items: each is
/// still a weapon's name, so practice saved in them stays where it was.
const PLACEHOLDERS: [&str; 6] = [
    "combat/melee/club/club",
    "combat/melee/mace/mace",
    "combat/melee/hammer/warhammer",
    "combat/melee/flail/flail",
    "combat/melee/staff/quarterstaff",
    "combat/melee/whip/whip",
];

#[test]
fn practice_in_the_old_blunt_leaves_is_kept() {
    for (n, path) in PLACEHOLDERS.iter().enumerate() {
        let practice = 10 * (n as u32 + 1);
        let old: Skills = ron::from_str(&format!("[(\"{path}\", {practice})]")).unwrap();
        assert_eq!(old.known().count(), 1, "{path}");
        let (id, kept) = old.known().next().unwrap();
        assert_eq!(kept, practice, "{path}");
        assert_eq!(id.path(), *path);
    }
}

#[test]
fn every_blunt_weapon_name_has_a_leaf_under_its_type() {
    use crate::blunt::{Family, weapon_names};
    use crate::combat::WeaponType;
    for family in Family::ALL
        .into_iter()
        .filter(|&family| family != Family::Fist)
    {
        let key = WeaponType::Blunt(family).key();
        for name in weapon_names(family) {
            let path = format!("combat/melee/{key}/{}", key_of(name));
            assert!(SkillId::find(&path).is_some(), "{path}");
        }
        assert!(SkillId::find(&format!("combat/melee/defence/{key}")).is_some());
    }
}

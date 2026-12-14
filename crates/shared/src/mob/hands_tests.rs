use super::*;
use crate::blade::limits_for_wielder;
use crate::id::Id;
use crate::item::ItemKind;
use crate::item_form::{give_blade_within, give_blunt_within};

/// A minotaur's axes and hammers can be made two-handed for it, often enough
/// that a few tries find one.
#[test]
fn minotaurs_find_two_handed_axes_and_hammers() {
    let size = CreatureKind::Minotaur.def().size;
    let limits = limits_for_wielder(size, 20_000);
    for kind in [ItemKind::Axe, ItemKind::Hammer] {
        let suiting = (1..200)
            .filter(|&n| {
                let mut item = Item::new(Id::stand_in(n), kind);
                let made = match kind.blade_family() {
                    Some(_) => give_blade_within(&mut item, &limits),
                    None => give_blunt_within(&mut item, &limits),
                };
                made && suits_hands(CreatureKind::Minotaur, &item, false)
            })
            .count();
        assert!(suiting > 30, "{kind:?}: {suiting}");
    }
}

#[test]
fn only_minotaurs_and_birdfolk_are_choosy_and_never_about_anything_else() {
    assert_eq!(gear_hands(CreatureKind::Orc), None);
    let pouch = Item::new(Id::stand_in(1), ItemKind::Pouch);
    for kind in CreatureKind::ALL {
        assert!(suits_hands(kind, &pouch, true), "{kind:?}");
    }
}

/// A weapon beside a shield is held in one hand, whatever the kind.
#[test]
fn a_weapon_beside_a_shield_is_one_handed() {
    let size = CreatureKind::ScorpionMan.def().size;
    let limits = limits_for_wielder(size, 20_000);
    let (mut one, mut two) = (0, 0);
    for n in 1..200 {
        let mut spear = Item::new(Id::stand_in(n), ItemKind::Spear);
        if !give_blade_within(&mut spear, &limits) {
            continue;
        }
        let two_handed = !suits_hands(CreatureKind::ScorpionMan, &spear, true);
        assert!(suits_hands(CreatureKind::ScorpionMan, &spear, false));
        match two_handed {
            true => two += 1,
            false => one += 1,
        }
    }
    assert!(one > 30 && two > 0, "{one} one-handed, {two} two-handed");
}

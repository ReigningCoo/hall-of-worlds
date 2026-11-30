use super::*;
use crate::combat::DamageType;
use crate::creature::{Coat, CreatureKind, Layer};
use crate::hit_location::{PartKind, hit_parts};

fn part(kind: CreatureKind, part: PartKind) -> crate::hit_location::HitPart {
    *hit_parts(kind)
        .iter()
        .find(|p| p.kind == part)
        .unwrap_or_else(|| panic!("{kind:?} has a {part:?}"))
}

#[test]
fn peoples_have_next_to_no_natural_armour() {
    for kind in CreatureKind::ALL.into_iter().filter(|k| k.def().playable) {
        let Some(armour) = kind.natural_armour() else {
            continue;
        };
        let most = coat_reduction(armour.coat);
        for damage in DamageType::ALL {
            assert!(most.of_type(damage) <= 60, "{kind:?} {damage:?}");
        }
    }
    assert_eq!(CreatureKind::Human.natural_armour(), None);
}

#[test]
fn hides_take_off_more_than_skins_and_fleece_most_against_blunt() {
    let hide = coat_reduction(Coat::Hide);
    let skin = coat_reduction(Coat::ToughSkin);
    for damage in DamageType::ALL {
        assert!(hide.of_type(damage) > skin.of_type(damage));
    }
    let fleece = coat_reduction(Coat::Fleece);
    assert!(fleece.blunt > fleece.cut);
    let chitin = coat_reduction(Coat::Chitin);
    assert!(chitin.cut > hide.cut);
}

#[test]
fn a_coat_guards_as_the_innermost_layer_where_it_lies() {
    let flank = part(CreatureKind::Cattle, PartKind::Flank);
    let guard = natural_guard(CreatureKind::Cattle, &flank).unwrap();
    assert_eq!(guard.layer, Layer::Skin);
    assert_eq!(guard.reduction, coat_reduction(Coat::Hide));
    assert_eq!(guard.cover, 1000);
    let chest = part(CreatureKind::Human, PartKind::Chest);
    assert_eq!(natural_guard(CreatureKind::Human, &chest), None);
    // A drider's spider half has its shell, its person none.
    let leg = part(CreatureKind::Drider, PartKind::Leg);
    assert!(natural_guard(CreatureKind::Drider, &leg).is_some());
    let face = part(CreatureKind::Drider, PartKind::Face);
    assert_eq!(natural_guard(CreatureKind::Drider, &face), None);
    // Through a hide, a cut loses its share.
    let left = expected_through(&[guard], DamageType::Cut, 1000);
    assert_eq!(left, 880);
}

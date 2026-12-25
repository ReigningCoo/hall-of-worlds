use super::*;
use crate::armour::arms;
use crate::armour::waist::{self, WaistForm, WaistKind, WaistPiece};
use crate::creature::Size;
use crate::item::Quality;
use crate::rng::{Rng, Seed};

fn rolled(kind: SetKind) -> impl Iterator<Item = SetForm> {
    (0..300u64).map(move |seed| {
        let mut rng = Seed::new(seed).derive("set").rng();
        roll(&mut rng, kind, None, Quality::Uncommon)
    })
}

/// The locations a set has pieces for.
fn covered(set: &SetForm) -> Vec<Location> {
    use Location::{Arms, Feet, Hands, Head, Legs, Neck, Shoulders, Torso, Waist};
    let mut have = vec![Torso];
    let pieces = [
        (Head, set.head.is_some()),
        (Neck, set.neck.is_some()),
        (Shoulders, set.shoulders.is_some()),
        (Arms, set.arms.is_some()),
        (Waist, set.waist.is_some()),
        (Hands, set.hands.is_some()),
        (Legs, set.legs.is_some()),
        (Feet, set.feet.is_some()),
    ];
    have.extend(pieces.into_iter().filter(|(_, has)| *has).map(|(at, _)| at));
    have
}

#[test]
fn every_set_has_a_sensible_piece_for_each_location_it_covers() {
    for kind in SetKind::ALL {
        for set in rolled(kind) {
            assert!(set.allowed(), "{set:?}");
            let mut want = kind.locations().to_vec();
            let mut have = covered(&set);
            want.sort();
            have.sort();
            assert_eq!(have, want, "{kind:?}");
            assert!(set.torso.back, "{set:?}");
            assert_ne!(set.construction(), Construction::Padded);
            assert!(!set.name().is_empty());
            assert!(set.grams_at(Size::Medium) > set.torso.grams_at(Size::Medium));
        }
    }
}

#[test]
fn every_piece_shares_the_style_and_nearly_all_the_material() {
    let (mut pieces, mut matching) = (0, 0);
    for kind in SetKind::ALL {
        for set in rolled(kind) {
            let style = set.style();
            let materials = [
                set.head.map(|p| (p.style, p.material)),
                set.neck.map(|p| (p.style, p.material)),
                set.shoulders.map(|p| (p.style, p.material)),
                set.arms.map(|p| (p.style, p.material)),
                set.waist.map(|p| (p.style, p.material)),
                set.hands.map(|p| (p.style, p.material)),
                set.legs.map(|p| (p.style, p.material)),
                set.feet.map(|p| (p.style, p.material)),
            ];
            for (piece_style, material) in materials.into_iter().flatten() {
                assert_eq!(piece_style, style);
                pieces += 1;
                matching += u32::from(material == set.material());
            }
        }
    }
    // Padding and some regional pieces can't take every metal.
    assert!(matching * 10 >= pieces * 8, "{matching} of {pieces}");
}

/// Whether any of many rolls is one `wanted`.
fn ever<F>(roll: impl Fn(&mut Rng) -> F, wanted: impl Fn(&F) -> bool) -> bool {
    (0..2000u64).any(|seed| wanted(&roll(&mut Seed::new(seed).derive("ever").rng())))
}

/// Its sleeves and skirt are of its body's construction wherever its style makes
/// such sleeves and skirts, and it has a skirt wherever its style makes one.
#[test]
fn a_coat_is_one_construction_with_a_skirt() {
    let quality = Quality::Uncommon;
    for set in rolled(SetKind::Coat) {
        let (style, body) = (Some(set.style()), set.construction());
        let arms = set.arms.expect("a coat has sleeves");
        if arms.construction != body {
            let roll = |rng: &mut Rng| arms::roll(rng, style, quality);
            assert!(!ever(roll, |form| form.construction == body), "{set:?}");
        }
        let waist = set.waist.expect("and a skirt");
        let skirt = waist.piece == WaistPiece::Skirt;
        if skirt && waist.construction == body {
            continue;
        }
        let roll = |rng: &mut Rng| waist::roll(rng, WaistKind::Armour, style, quality);
        let suits = |form: &WaistForm| {
            form.piece == WaistPiece::Skirt && (!skirt || form.construction == body)
        };
        assert!(!ever(roll, suits), "{set:?}");
    }
}

#[test]
fn harnesses_are_named_by_their_style() {
    let names: Vec<String> = rolled(SetKind::Full).map(|set| set.name()).collect();
    assert!(names.iter().any(|name| name == "Full Mail"), "{names:?}");
    assert!(
        names.iter().any(|name| name.ends_with("Harness")),
        "{names:?}"
    );
    assert!(rolled(SetKind::Coat).any(|set| set.name() == "Hauberk"));
}

#[test]
fn dragon_scale_is_never_scale_twice() {
    let named = |kind| {
        let mut set = rolled(kind).next().unwrap();
        set.torso.construction = Construction::Scale;
        set.torso.material = Material::DragonScale;
        set.torso.style = Style::Chinese;
        set.name()
    };
    assert_eq!(named(SetKind::Coat), "Dragon Scale Coat");
    assert_eq!(named(SetKind::Half), "Dragon Scale Half Armour");
    assert_eq!(named(SetKind::Full), "Dragon Scale Full Armour");
}

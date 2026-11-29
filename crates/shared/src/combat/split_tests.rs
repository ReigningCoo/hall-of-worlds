use super::*;
use crate::blade::{
    Back, BladeForm, BladeWidth, Build, Curve, Edges, Family, Point, SidePart, Top, roll_blade,
};
use crate::item::Quality;
use crate::rng::Seed;

fn rolled(family: Family, seed: u64) -> BladeForm {
    roll_blade(&mut Seed::new(seed).rng(), family, Quality::Common)
}

/// A plain blade along the handle of this family: straight, pointed, normal width.
fn along(family: Family, edges: Edges) -> BladeForm {
    BladeForm {
        family,
        build: Build::Along,
        edges,
        point: Point::Sharp,
        curve: Curve::Straight,
        width: BladeWidth::Normal,
        ..rolled(Family::Sword, 1)
    }
}

#[test]
fn the_owners_first_guesses_come_out_of_plain_blades() {
    let sword = Split::of(&along(Family::Sword, Edges::Double));
    assert_eq!(sword, Split::new(600, 300, 100));
    assert_eq!(
        Split::of(&along(Family::Dagger, Edges::Double)),
        Split::new(400, 600, 0)
    );
    assert_eq!(
        Split::of(&along(Family::Spear, Edges::Double)),
        Split::new(0, 850, 150)
    );
    let axe = BladeForm {
        family: Family::Axe,
        build: Build::Side,
        sides: [SidePart::AxeBlade, SidePart::None],
        top: Top::None,
        back: Back::None,
        ..rolled(Family::Axe, 1)
    };
    assert_eq!(Split::of(&axe), Split::new(750, 0, 250));
}

#[test]
fn points_only_stab_and_blades_without_points_never_do() {
    let stiletto = Split::of(&along(Family::Dagger, Edges::PointOnly));
    assert_eq!(stiletto, Split::new(0, 1000, 0));
    let blunt_tip = BladeForm {
        point: Point::None,
        ..along(Family::Sword, Edges::Double)
    };
    assert_eq!(Split::of(&blunt_tip).stab, 0);
}

#[test]
fn curved_blades_cut_more_and_narrow_ones_stab_more() {
    let straight = Split::of(&along(Family::Sword, Edges::Single));
    let sabre = Split::of(&BladeForm {
        curve: Curve::Strong,
        ..along(Family::Sword, Edges::Single)
    });
    let rapier = Split::of(&BladeForm {
        width: BladeWidth::Narrow,
        ..along(Family::Sword, Edges::Double)
    });
    assert!(sabre.cut > straight.cut);
    assert!(rapier.stab > straight.stab);
}

#[test]
fn every_weapon_adds_to_a_whole_and_daggers_and_knives_never_strike_blunt() {
    for family in Family::ALL {
        for seed in 0..300 {
            let split = Split::of(&rolled(family, seed));
            assert_eq!(split.cut + split.stab + split.blunt, 1000);
            if matches!(family, Family::Knife | Family::Dagger) {
                assert_eq!(split.blunt, 0, "{family:?}");
            }
        }
    }
}

#[test]
fn fists_are_all_blunt() {
    assert_eq!(Weapon::UNARMED.split, Split::BLUNT);
    assert_eq!(Weapon::UNARMED.split.of_type(DamageType::Blunt), 1000);
}

#[test]
fn ideal_damage_spans_half_to_one_and_a_half_times_the_average() {
    let range = ideal_damage(&Weapon::UNARMED, MEDIAN as u16);
    assert_eq!(range.average, UNARMED_DAMAGE);
    assert_eq!(range.low, range.average / 2);
    assert_eq!(range.high, range.average * 3 / 2);
}

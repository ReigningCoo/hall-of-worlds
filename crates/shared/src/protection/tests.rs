use super::*;
use crate::armour::Construction;
use crate::combat::DamageType;
use crate::creature::{CreatureKind, Layer, Location};
use crate::id::Id;
use crate::item::{Item, ItemCategory, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::material::Material;
use crate::rng::Seed;
use crate::sheet::Attributes;

fn made(kind: ItemKind, quality: Quality, seed: u64) -> Item {
    make_item(
        &ItemOrder::plain(kind, quality),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(seed),
        None,
        &mut || Id::for_test(2),
    )
}

fn torso(construction: Construction, material: Material, back: bool) -> Item {
    let mut item = made(ItemKind::TorsoArmour, Quality::Common, 3);
    let Some(ItemForm::Torso(form)) = item.form.as_mut() else {
        panic!("torso armour has a torso form");
    };
    form.construction = construction;
    form.material = material;
    form.back = back;
    item
}

#[test]
fn material_and_quality_add_to_at_most_half() {
    let plate = Reduction::of(Construction::Plate, Material::Steel, Some(Quality::Common));
    assert_eq!(plate, Reduction::new(250, 237, 200));
    let best = Reduction::of(
        Construction::Plate,
        Material::Adamantine,
        Some(Quality::Artifact),
    );
    assert_eq!(best.cut, 500);
    for construction in Construction::ALL {
        let shape = profile(construction);
        for kind in DamageType::ALL {
            assert!(shape.of_type(kind) <= 1000, "{construction:?} {kind:?}");
        }
    }
}

#[test]
fn constructions_differ_by_damage_type() {
    let at = |construction| Reduction::of(construction, Material::Steel, Some(Quality::Rare));
    let (plate, mail) = (at(Construction::Plate), at(Construction::Mail));
    assert!(plate.cut > plate.blunt, "blunt loses less to plate");
    assert!(mail.cut > 2 * mail.stab && mail.cut > 2 * mail.blunt);
    let padded = profile(Construction::Padded);
    assert!(padded.blunt > padded.cut && padded.blunt > padded.stab);
    for construction in Construction::ALL {
        let other = profile(construction);
        for kind in DamageType::ALL {
            assert!(
                profile(Construction::Plate).of_type(kind) >= other.of_type(kind)
                    || kind == DamageType::Blunt
            );
        }
    }
}

#[test]
fn a_breastplate_alone_leaves_the_back() {
    let cover = |item: &Item| pieces(item)[0].cover;
    assert_eq!(
        cover(&torso(Construction::Plate, Material::Steel, true)),
        FULL_COVER
    );
    assert_eq!(
        cover(&torso(Construction::Plate, Material::Steel, false)),
        600
    );
}

#[test]
fn arms_cover_by_reach_and_sides() {
    use crate::armour::arms::{Reach, Sides};
    let mut item = made(ItemKind::ArmArmour, Quality::Common, 5);
    let Some(ItemForm::Arms(form)) = item.form.as_mut() else {
        panic!("arm armour has an arms form");
    };
    form.reach = Reach::Whole;
    form.sides = Sides::Both;
    form.closed = true;
    let whole = pieces(&item)[0].cover;
    assert_eq!(whole, FULL_COVER);
    let Some(ItemForm::Arms(form)) = item.form.as_mut() else {
        unreachable!()
    };
    form.sides = Sides::Left;
    assert_eq!(pieces(&item)[0].cover, FULL_COVER / 2);
    let Some(ItemForm::Arms(form)) = item.form.as_mut() else {
        unreachable!()
    };
    form.sides = Sides::Both;
    form.reach = Reach::Forearm;
    let forearm = pieces(&item)[0].cover;
    assert!(forearm > 300 && forearm < 600, "forearm {forearm}");
}

#[test]
fn every_armour_kind_guards_where_it_is_worn() {
    for kind in ItemKind::ALL {
        // A shield blocks (shields plan PR 3) rather than guarding where it
        // is held.
        if kind.category() != ItemCategory::Armour || kind == ItemKind::Shield {
            continue;
        }
        for seed in 0..40 {
            let item = made(kind, Quality::Common, seed);
            let list = pieces(&item);
            let worn = item.worn_locations();
            assert!(!list.is_empty(), "{kind:?} seed {seed} guards nothing");
            for piece in &list {
                assert!(worn.contains(&piece.location));
                assert!(piece.cover > 0 && piece.cover <= FULL_COVER, "{piece:?}");
            }
        }
    }
}

#[test]
fn layers_add_up_outermost_first() {
    let plate = torso(Construction::Plate, Material::Steel, true);
    let vest = made(ItemKind::Gambeson, Quality::Common, 1);
    let strong = Attributes::all(200);
    let both = guards_at(&[vest.clone(), plate.clone()], Location::Torso, &strong);
    assert_eq!(both.len(), 2);
    assert_eq!(both[0].layer, Layer::Outer);
    assert_eq!(both[1].layer, Layer::Middle);
    let alone = guards_at(&[plate], Location::Torso, &strong);
    let harm = 10_000;
    for kind in DamageType::ALL {
        assert!(expected_through(&both, kind, harm) < expected_through(&alone, kind, harm));
    }
    assert!(guards_at(&[vest], Location::Legs, &strong).is_empty());
}

#[test]
fn working_at_less_takes_less_off() {
    let plate = torso(Construction::Plate, Material::Steel, true);
    let strong = guards_at(
        std::slice::from_ref(&plate),
        Location::Torso,
        &Attributes::all(200),
    );
    let weak = guards_at(&[plate], Location::Torso, &Attributes::all(40));
    assert_eq!(strong[0].reduction.cut, 250);
    assert_eq!(weak[0].reduction, Reduction::NONE);
}

#[test]
fn a_blow_missing_the_cover_goes_through() {
    let guard = |cover| Guard {
        layer: Layer::Outer,
        reduction: Reduction::new(500, 500, 500),
        cover,
        item: None,
        hardness: 100,
    };
    let mut rng = Seed::new(9).rng();
    let missed = through(&[guard(0)], DamageType::Cut, 1000, &mut rng);
    let met = through(&[guard(1000)], DamageType::Cut, 1000, &mut rng);
    assert_eq!((missed, met), (1000, 500));
    let half = expected_through(&[guard(500)], DamageType::Cut, 1000);
    assert_eq!(half, 750);
}

#[test]
fn sets_guard_each_place_by_its_own_piece() {
    for seed in 0..20 {
        let set = made(ItemKind::FullArmour, Quality::Rare, seed);
        let list = pieces(&set);
        assert!(list.len() >= 6, "seed {seed}: {list:?}");
    }
}

use super::*;
use crate::cask::CaskSize;
use crate::creature::{CreatureKind, Size};
use crate::id::{Id, stand_ins};
use crate::item::{ItemCategory, ItemKind, Quality};
use crate::item_form::{Field, ItemForm, ItemOrder, Refused, RollRequest, choices, try_make_item};
use crate::material::Material;
use crate::ranged::Head;
use crate::rng::Seed;

/// A part of `kind` made as `request` asks, from `seed`.
fn make(kind: ItemKind, request: RollRequest, seed: u64) -> Result<crate::item::Item, Refused> {
    let order = ItemOrder {
        request,
        ..ItemOrder::plain(kind, Quality::Common)
    };
    let mut ids = stand_ins();
    try_make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(0),
        Seed::new(seed),
        None,
        &mut ids,
    )
}

fn part(item: &crate::item::Item) -> &PartForm {
    match &item.form {
        Some(ItemForm::Part(part)) => part,
        other => panic!("not a part: {other:?}"),
    }
}

#[test]
fn every_part_kind_is_a_part_and_rolls() {
    for kind in PART_KINDS {
        assert!(kind.is_part(), "{kind:?}");
        assert_eq!(kind.category(), ItemCategory::Materials);
        for seed in 0..20 {
            let item =
                make(kind, RollRequest::NONE, seed).unwrap_or_else(|e| panic!("{kind:?}: {e:?}"));
            let form = part(&item);
            assert!(form.grams() > 0, "{}", form.name());
            assert!(!form.name().is_empty());
            assert_eq!(item.own_weight(), form.grams());
        }
    }
    assert!(!ItemKind::Ingot.is_part());
}

#[test]
fn counted_parts_come_in_batches() {
    assert!(ItemKind::Rivets.def().counted);
    assert!(ItemKind::Arrowheads.def().counted);
    assert!(ItemKind::BoltHeads.def().counted);
    assert!(!ItemKind::Buckle.def().counted);
    assert_eq!(batch(ItemKind::Rivets), 20);
    assert_eq!(batch(ItemKind::Arrowheads), 12);
    assert_eq!(batch(ItemKind::Buckle), 1);
}

#[test]
fn asked_designs_and_metals_are_kept() {
    let request = RollRequest {
        part: Some(PartDesign::Buckle(BuckleShape::DRing)),
        material: Some(Material::Brass),
        ..RollRequest::NONE
    };
    let buckle = make(ItemKind::Buckle, request, 3).unwrap();
    assert_eq!(part(&buckle).name(), "Brass D-ring Buckle");
    let hoops = RollRequest {
        cask_size: Some(CaskSize::Barrel),
        material: Some(Material::Iron),
        ..RollRequest::NONE
    };
    let hoops = make(ItemKind::CaskHoops, hoops, 1).unwrap();
    assert_eq!(part(&hoops).name(), "Iron Barrel Hoops");
    let bolt = RollRequest {
        part: Some(PartDesign::Head(Head::Bodkin)),
        material: Some(Material::Steel),
        ..RollRequest::NONE
    };
    let bolt = make(ItemKind::BoltHeads, bolt, 1).unwrap();
    assert_eq!(part(&bolt).name(), "Steel Bodkin Bolt Heads");
}

#[test]
fn refused_designs_and_materials_name_the_option() {
    let wrong = RollRequest {
        part: Some(PartDesign::Head(Head::Barbed)),
        ..RollRequest::NONE
    };
    assert_eq!(
        make(ItemKind::BoltHeads, wrong, 1).err(),
        Some(Refused(Field::Part))
    );
    let wood = RollRequest {
        material: Some(Material::Oak),
        ..RollRequest::NONE
    };
    assert_eq!(
        make(ItemKind::Rivets, wood, 1).err(),
        Some(Refused(Field::Material))
    );
}

#[test]
fn a_weapon_head_keeps_its_weapon_and_hafts_with_wood() {
    for head in HeadOf::ALL {
        let request = RollRequest {
            part: Some(PartDesign::Weapon(head)),
            material: Some(Material::Iron),
            ..RollRequest::NONE
        };
        let item = make(ItemKind::WeaponHead, request, 7).unwrap();
        let fitted = part(&item).fitted().expect("a head is fitted");
        assert!(HeadOf::of(fitted.becomes).is_some(), "{head:?}");
        assert_eq!(fitted.metal(), Some(Material::Iron));
        let whole = fitted.weapon.grams_at(fitted.size).unwrap();
        assert!(
            fitted.grams() < whole,
            "{head:?}: the head alone is lighter"
        );
        let hafted = fitted.with_wood(Material::Ash);
        match hafted {
            ItemForm::Blade(blade) => assert_eq!(blade.handle_material, Material::Ash),
            ItemForm::Blunt(blunt) => assert_eq!(blunt.haft_material, Material::Ash),
            other => panic!("{head:?}: {other:?}"),
        }
        assert!(part(&item).name().ends_with(" Head"));
    }
}

#[test]
fn a_prod_keeps_its_crossbow() {
    let request = RollRequest {
        material: Some(Material::Steel),
        ..RollRequest::NONE
    };
    let item = make(ItemKind::CrossbowProd, request, 2).unwrap();
    let fitted = part(&item).fitted().expect("a prod is fitted");
    assert_eq!(fitted.becomes, ItemKind::Crossbow);
    assert_eq!(fitted.metal(), Some(Material::Steel));
    assert!(
        matches!(fitted.with_wood(Material::Oak), ItemForm::Ranged(r) if r.second == Some(Material::Oak))
    );
}

#[test]
fn heavier_metals_weigh_more() {
    let rivet = |metal| PartForm::Rivets { metal }.grams();
    assert!(rivet(Material::Lead) > rivet(Material::Iron));
    let hoops = |size| {
        PartForm::CaskHoops {
            size,
            metal: Material::Iron,
        }
        .grams()
    };
    assert!(hoops(CaskSize::Tun) > hoops(CaskSize::Pin));
}

#[test]
fn choices_offer_designs_metals_and_sizes() {
    let buckle = choices(ItemKind::Buckle, Quality::Common, &RollRequest::NONE);
    assert_eq!(buckle.parts.len(), BuckleShape::ALL.len());
    assert!(buckle.materials.contains(&Material::Bronze));
    assert!(!buckle.materials.contains(&Material::Oak));
    let hoops = choices(ItemKind::CaskHoops, Quality::Common, &RollRequest::NONE);
    assert_eq!(hoops.cask_sizes.len(), CaskSize::ALL.len());
    let head = choices(ItemKind::WeaponHead, Quality::Common, &RollRequest::NONE);
    assert!(head.limits);
    assert!(head.materials.contains(&Material::Iron));
    let _ = Size::Medium;
}

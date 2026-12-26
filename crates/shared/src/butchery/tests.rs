use super::*;
use crate::cooking::{Ingredients, Source};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{ItemKind, Quality};
use crate::livestock::Carcass;

fn carcass(kind: CreatureKind) -> Carcass<'static> {
    Carcass::of_kind(kind).expect("an animal")
}

fn corpse(kind: CreatureKind, condition: Condition) -> Corpse {
    let weight = kind.def().weight;
    Corpse::new(&carcass(kind), Id::for_test(7), weight, condition)
}

fn offer(corpse: &Corpse, piece: &Piece, butchery: u8) -> PartOffer {
    let part = corpse.parts.iter().find(|part| part.piece == *piece);
    let part = part.unwrap_or_else(|| panic!("no {piece:?} in {:?}", corpse.parts));
    corpse.offer(part.slot, butchery).expect("still there")
}

#[test]
fn a_cow_holds_meat_hide_and_organs_but_no_blood() {
    let cow = corpse(CreatureKind::Cattle, Condition::default());
    let meat = cow.parts.iter().filter(|part| part.piece.is_meat()).count();
    assert_eq!(meat, 8, "a big animal's meat in the most cuts");
    let has = |piece: Piece| cow.parts.iter().any(|part| part.piece == piece);
    assert!(has(Piece::Hide));
    assert!(has(Piece::Organ("liver".into())) && has(Piece::Organ("tripe".into())));
    assert!(has(Piece::Fat("suet".into())) && !has(Piece::Fat("tallow".into())));
    assert!(!has(Piece::Organ("blood".into())), "blood wants a bottle");
    assert!(!has(Piece::Organ("sweetbreads".into())), "only the young's");
    assert!(
        !has(Piece::Organ("testicles".into())),
        "never a part (owner)"
    );
    let glands = Piece::Organ("scent_glands".into());
    let goat = corpse(CreatureKind::Goat, Condition::default());
    assert!(
        !goat.parts.iter().any(|part| part.piece == glands),
        "not an intact male"
    );
    let billy = Condition {
        intact_male: true,
        ..Condition::default()
    };
    let billy = corpse(CreatureKind::Goat, billy);
    assert!((billy.parts.iter()).any(|part| part.piece == glands));
    let testicles = Piece::Organ("testicles".into());
    assert!(
        !billy.parts.iter().any(|part| part.piece == testicles),
        "kept, not taken"
    );
}

#[test]
fn quality_follows_the_margin_and_falls_to_poor_then_beyond() {
    let cow = corpse(CreatureKind::Cattle, Condition::default());
    let liver = Piece::Organ("liver".into());
    assert_eq!(liver.requirement(false), 21);
    assert_eq!(offer(&cow, &liver, 15).taking, Taking::Beyond);
    assert_eq!(offer(&cow, &liver, 16).taking, Taking::At(Quality::Poor));
    assert_eq!(offer(&cow, &liver, 21).taking, Taking::At(Quality::Common));
    assert_eq!(offer(&cow, &liver, 46).taking, Taking::At(Quality::Rare));
    assert_eq!(offer(&cow, &liver, 66).taking, Taking::At(Quality::Epic));
    assert_eq!(
        offer(&cow, &liver, 100).taking,
        Taking::At(Quality::Legendary)
    );
    assert_eq!(quality_by_margin(70), Quality::Legendary);
    assert_eq!(offer(&cow, &liver, 21).name, "Cattle Liver");
    // Meat anyone can take, named by the quality taken.
    let unskilled = offer(&cow, &Piece::Meat, 0);
    assert_eq!(unskilled.taking, Taking::At(Quality::Common));
    let master = offer(&cow, &Piece::Meat, 100);
    assert_eq!(master.taking, Taking::At(Quality::Legendary));
    assert_ne!(unskilled.name, master.name);
}

#[test]
fn a_part_taken_is_gone_for_everyone() {
    let mut cow = corpse(CreatureKind::Cattle, Condition::default());
    let count = cow.parts.len();
    let slot = cow.parts[3].slot;
    assert!(cow.take(slot).is_some());
    assert!(cow.take(slot).is_none() && cow.offer(slot, 100).is_none());
    assert_eq!(cow.offers(50).len(), count - 1);
    // The others keep their places.
    assert_eq!(cow.parts[3].slot, slot + 1);
}

#[test]
fn stones_are_rolled_once_from_the_id() {
    let old = Condition {
        old: true,
        ..Condition::default()
    };
    let has_stone = |n: u64| {
        let cow = Corpse::new(
            &carcass(CreatureKind::Cattle),
            Id::for_test(u128::from(n)),
            500_000,
            old,
        );
        (cow.parts.iter()).any(|part| part.piece == Piece::Organ("gallstone".into()))
    };
    let stones = (0..2_000).filter(|&n| has_stone(n)).count();
    assert!((5..=50).contains(&stones), "about 1%: {stones}");
    assert!((0..200).all(|n| has_stone(n) == has_stone(n)));
}

#[test]
fn wolves_leave_a_pelt_meat_and_fangs() {
    let wolf = corpse(CreatureKind::Wolf, Condition::default());
    let has = |piece: Piece| wolf.parts.iter().any(|part| part.piece == piece);
    assert!(has(Piece::Hide) && has(Piece::Other("fangs".into())));
    assert_eq!(offer(&wolf, &Piece::Hide, 30).name, "Wolf Skin");
    // A wolf's best meat is Rare.
    assert_eq!(
        offer(&wolf, &Piece::Meat, 100).taking,
        Taking::At(Quality::Rare)
    );
}

#[test]
fn the_young_give_less_and_finer() {
    let calf = Condition {
        young: true,
        ..Condition::default()
    };
    let calf = corpse(CreatureKind::Cattle, calf);
    let grown = corpse(CreatureKind::Cattle, Condition::default());
    let weight = |corpse: &Corpse| corpse.parts.iter().map(|p| p.grams).sum::<u32>();
    assert!(weight(&calf) * 3 < weight(&grown));
    assert!((calf.parts.iter()).any(|p| p.piece == Piece::Organ("sweetbreads".into())));
    assert!(Piece::Hide.requirement(true) > Piece::Hide.requirement(false));
}

#[test]
fn parts_become_items_cooking_and_values_know() {
    let cow = corpse(CreatureKind::Cattle, Condition::default());
    let taken = |piece: &Piece| {
        let part = cow.parts.iter().find(|part| part.piece == *piece).unwrap();
        let offer = cow.offer(part.slot, 50).unwrap();
        let quality = offer.taking.quality().unwrap();
        new_part_item(
            (&cow.animal, None),
            part,
            (offer.name, quality),
            Id::for_test(1),
            None,
        )
    };
    let ingredients = Ingredients::built_in();
    let meat = taken(&Piece::Meat);
    assert_eq!(meat.kind, ItemKind::Meat);
    assert_eq!(meat.own_weight(), cow.parts[0].grams);
    let as_food = ingredients
        .of_item(&meat)
        .map(|def| (def.source, def.key.as_str()));
    assert_eq!(as_food, Some((Source::Meat, "cattle")));
    let liver = taken(&Piece::Organ("liver".into()));
    assert_eq!(liver.kind, ItemKind::AnimalPart);
    assert_eq!(liver.name(), "Cattle Liver");
    assert_eq!(
        ingredients.of_item(&liver).map(|def| def.source),
        Some(Source::Part)
    );
    let hide = taken(&Piece::Hide);
    assert!(ingredients.of_item(&hide).is_none());
    for item in [&meat, &liver, &hide] {
        assert!(crate::value::each(item) > 0, "{}", item.name());
    }
}

#[test]
fn a_drakes_scales_are_few_and_ready_for_smithing() {
    let drake = corpse(CreatureKind::Drake, Condition::default());
    let key = Piece::Other("dragon_scales".into());
    let part = (drake.parts.iter())
        .find(|part| part.piece == key)
        .expect("scales");
    assert_eq!(key.requirement(false), 50);
    let item = new_part_item(
        (&drake.animal, None),
        part,
        ("Dragon Scales".into(), Quality::Rare),
        Id::for_test(1),
        None,
    );
    assert_eq!(item.kind, ItemKind::DragonScales);
    assert_eq!(item.name(), "Dragon Scales");
    assert_eq!(item.own_weight(), part.grams);
    assert!((1_000..=5_000).contains(&part.grams), "{}", part.grams);
    let (metal, _) = crate::smithing::workable(&item).expect("workable");
    assert_eq!(metal, crate::material::Material::DragonScale);
    let piece = |piece: Piece| drake.parts.iter().any(|part| part.piece == piece);
    assert!(piece(Piece::Meat) && piece(Piece::Hide));
    // A dragon's body gives the same, and more of it.
    let dragon = corpse(CreatureKind::Dragon, Condition::default());
    let grams = |body: &Corpse, piece: &Piece| {
        let part = body.parts.iter().find(|part| part.piece == *piece);
        part.map_or(0, |part| part.grams)
    };
    for piece in [&key, &Piece::Meat, &Piece::Hide] {
        assert!(grams(&dragon, piece) > grams(&drake, piece), "{piece:?}");
    }
}

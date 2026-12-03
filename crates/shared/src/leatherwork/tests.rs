//! Leatherwork's tools, bench, parts and products (leatherwork plan PR 4).

use super::*;
use crate::crafting_bench::{Craft, LEATHER_BENCH_TOOLS};
use crate::creature::CreatureKind;
use crate::footwear::{FootwearAsk, FootwearPiece, Heel, Toe, roll, roll_to};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Field, ItemForm, ItemOrder, RollRequest, choices, fields, try_make_item};
use crate::material::Material;
use crate::recipe::Craft as RecipeCraft;
use crate::rng::Seed;
use crate::skill::SkillId;

#[test]
fn tools_have_items_sub_skills_and_a_bench() {
    for tool in Tool::ALL {
        let item = Item::new(Id::for_test(1), tool.item());
        assert_eq!(Tool::of_item(&item), Some(tool));
        assert!(SkillId::find(tool.sub_skill()).is_some(), "{tool:?}");
        assert!(Craft::LeatherBench.takes_item(&item), "{tool:?}");
        assert!(item.kind.is_leather_tool());
    }
    assert!(SkillId::find(LEATHERWORK).is_some());
    let names: Vec<_> = Tool::ALL.iter().map(|tool| tool.name()).collect();
    assert_eq!(names, ["Round Knife", "Awl", "Last", "Stamps"]);
    assert_eq!(Craft::LeatherBench.tools(), LEATHER_BENCH_TOOLS.to_vec());
    assert_eq!(Craft::LeatherBench.length(), 2);
    assert!(!Craft::LeatherBench.is_stone());
    assert!(RecipeCraft::Leatherwork.takes_drafts());
}

fn made(kind: ItemKind, request: RollRequest, seed: u64) -> Option<Item> {
    let order = ItemOrder {
        request,
        ..ItemOrder::plain(kind, Quality::Common)
    };
    let human = CreatureKind::Human;
    try_make_item(
        &order,
        human,
        Id::for_test(2),
        Seed::new(seed),
        None,
        &mut stand_ins(),
    )
    .ok()
}

#[test]
fn straps_and_cords_are_counted_leather() {
    let rawhide = RollRequest {
        material: Some(Material::Rawhide),
        ..RollRequest::NONE
    };
    let strap = made(ItemKind::Strap, rawhide, 1).unwrap();
    let Some(ItemForm::Lace(form)) = strap.form else {
        panic!("a lace form")
    };
    assert_eq!((form.lace, form.leather), (Lace::Strap, Material::Rawhide));
    assert_eq!(strap.name(), "Rawhide Strap");
    assert!(strap.is_counted());
    assert_eq!(strap.own_weight(), STRAP_GRAMS);
    assert_eq!(fields(ItemKind::LeatherCord), &[Field::Material]);
    let laces: Vec<Lace> = (0..20)
        .filter_map(|seed| made(ItemKind::LeatherCord, RollRequest::NONE, seed))
        .filter_map(|item| match item.form {
            Some(ItemForm::Lace(form)) => Some(form.lace),
            _ => None,
        })
        .collect();
    assert!(laces.contains(&Lace::Cord) && laces.contains(&Lace::Thong));
    let fur = RollRequest {
        material: Some(Material::Fur),
        ..RollRequest::NONE
    };
    assert!(
        made(ItemKind::Strap, fur, 1).is_none(),
        "laces aren't of fur"
    );
}

#[test]
fn every_product_comes_in_some_leather() {
    let leathers = [
        Material::Leather,
        Material::Suede,
        Material::Rawhide,
        Material::BuffLeather,
        Material::Fur,
        Material::HardenedLeather,
    ];
    for product in Product::all() {
        let takes = fields(product.kind);
        let makes = leathers.iter().any(|&leather| {
            let request = RollRequest {
                material: takes.contains(&Field::Material).then_some(leather),
                construction: product.construction,
                vessel: takes.contains(&Field::Vessel).then_some(LEATHER_VESSEL),
                ..RollRequest::NONE
            };
            (0..10).any(|seed| made(product.kind, request, seed).is_some())
        });
        assert!(makes, "{:?} {:?}", product.kind, product.construction);
        assert!(
            product.tools.contains(&Tool::RoundKnife),
            "{:?}",
            product.kind
        );
        assert!(product.batch >= 1);
    }
}

#[test]
fn products_are_found_by_kind_and_construction() {
    use crate::armour::Construction;
    let leather = Product::of(ItemKind::TorsoArmour, None).unwrap();
    assert_eq!(leather.construction, Some(Construction::Leather));
    let brigandine = Product::of(ItemKind::TorsoArmour, Some(Construction::PlatesInCloth));
    assert!(brigandine.unwrap().riveted);
    assert!(Product::of(ItemKind::TorsoArmour, Some(Construction::Plate)).is_none());
    assert_eq!(Product::of(ItemKind::LeatherCord, None).unwrap().batch, 12);
    assert!(Product::of(ItemKind::Longsword, None).is_none());
    assert_eq!(Product::of(ItemKind::Belt, None).unwrap().buckles, 1);
}

#[test]
fn options_belong_to_tools() {
    let boots = ItemKind::Boots;
    assert_eq!(
        OPTIONS.tool_for(boots, Field::Toe),
        Some(ItemKind::RoundKnife)
    );
    assert_eq!(OPTIONS.tool_for(boots, Field::Build), Some(ItemKind::Awl));
    assert_eq!(OPTIONS.tool_for(boots, Field::Heel), Some(ItemKind::Last));
    assert_eq!(
        OPTIONS.tool_for(boots, Field::Decoration),
        Some(ItemKind::Stamps)
    );
    assert_eq!(OPTIONS.tool_for(boots, Field::Dye), Some(ItemKind::Stamps));
    assert_eq!(
        OPTIONS.tool_for(boots, Field::Material),
        None,
        "the stock's"
    );
    let torso = ItemKind::TorsoArmour;
    assert_eq!(
        OPTIONS.tool_for(torso, Field::Construction),
        Some(ItemKind::Awl)
    );
    assert_eq!(
        OPTIONS.tool_for(torso, Field::Style),
        Some(ItemKind::RoundKnife)
    );
}

#[test]
fn footwear_keeps_its_asked_options() {
    for seed in 0..30 {
        let plain = roll(
            &mut Seed::new(seed).rng(),
            FootwearPiece::Shoes,
            Quality::Common,
        );
        let asked = roll_to(
            &mut Seed::new(seed).rng(),
            FootwearPiece::Shoes,
            Quality::Common,
            &FootwearAsk::NONE,
        );
        assert_eq!(asked, Ok(plain), "asking nothing rolls the same");
    }
    let ask = FootwearAsk {
        toe: Some(Toe::Square),
        heel: Some(Heel::Low),
        ..FootwearAsk::NONE
    };
    let kept = (0..50).find_map(|seed| {
        let rng = &mut Seed::new(seed).rng();
        roll_to(rng, FootwearPiece::Shoes, Quality::Common, &ask).ok()
    });
    let kept = kept.expect("square-toed shoes with low heels");
    assert_eq!((kept.toe, kept.heel), (Toe::Square, Heel::Low));
}

#[test]
fn footwear_choices_list_its_options() {
    let listed = choices(ItemKind::Shoes, Quality::Common, &RollRequest::NONE);
    assert!(!listed.toes.is_empty() && !listed.heels.is_empty());
    assert!(!listed.builds.is_empty() && !listed.fastenings.is_empty());
    let request = RollRequest {
        toe: listed.toes.first().copied(),
        ..RollRequest::NONE
    };
    let shoes = (0..10).find_map(|seed| made(ItemKind::Shoes, request, seed));
    let Some(ItemForm::Footwear(form)) = shoes.and_then(|item| item.form) else {
        panic!("shoes as asked")
    };
    assert_eq!(Some(form.toe), request.toe);
    assert!(
        choices(ItemKind::Sword, Quality::Common, &RollRequest::NONE)
            .toes
            .is_empty()
    );
}

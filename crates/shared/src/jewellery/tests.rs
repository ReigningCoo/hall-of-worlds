use super::*;
use crate::crafting_bench::{Craft, JEWELLERS_BENCH_TOOLS};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::skill::{SkillId, Skills};

#[test]
fn every_sub_skill_is_in_the_tree() {
    assert!(SkillId::find(JEWELLERY).is_some());
    for (tool, path) in Tool::ALL.into_iter().zip(SUB_SKILLS) {
        assert_eq!(tool.sub_skill(), path, "{tool:?}");
        assert!(SkillId::find(path).is_some(), "{path}");
    }
}

#[test]
fn every_tool_but_the_lap_is_an_item_the_bench_takes() {
    for tool in Tool::ALL {
        match tool.item() {
            Some(kind) => {
                assert!(Craft::JewellersBench.takes(kind), "{tool:?}");
                let item = Item::new(Id::for_test(1), kind);
                assert_eq!(Tool::of_item(&item), Some(tool));
            }
            None => assert_eq!(tool, Tool::Lap),
        }
    }
    assert_eq!(
        Craft::JewellersBench.tools(),
        JEWELLERS_BENCH_TOOLS.to_vec()
    );
    assert!(Craft::LapidaryWheel.tools().is_empty());
}

#[test]
fn only_the_crucible_and_blowpipe_need_heat() {
    let hot: Vec<Tool> = Tool::ALL.into_iter().filter(|t| t.needs_heat()).collect();
    assert_eq!(hot, [Tool::Crucible, Tool::Blowpipe]);
}

#[test]
fn carrying_a_tool_teaches_its_sub_skill_once() {
    let mut carried = Inventory::default();
    let pliers = Item::new(Id::for_test(2), ItemKind::Pliers);
    let stand_ins = &mut crate::id::stand_ins();
    (carried.give(pliers, StackLimits::default(), stand_ins)).unwrap();
    let mut skills = Skills::default();
    assert!(learn_sub_skills(&carried, &mut skills));
    assert!(skills.knows(SkillId::find(LINKING).unwrap()));
    assert!(!skills.knows(SkillId::find(FORMING).unwrap()));
    assert!(!learn_sub_skills(&carried, &mut skills), "once");
}

mod data {
    use crate::crafting_bench::{Craft, town_jewellers_bench, town_lapidary_wheel};
    use crate::id::Id;
    use crate::item::{Item, ItemKind, Quality};
    use crate::item_form::{Cut, ItemForm, RollRequest, choices, give_form_to};
    use crate::material::{Category, Material};
    use crate::poi::PoiKind;
    use crate::rng::Seed;
    use crate::shop::{sells, stock_request};
    use crate::site::BuildingKind;
    use crate::stock::{ABRASIVES, Stock};

    fn ring(seed: u64, request: &RollRequest) -> Option<Item> {
        let mut item = Item::new(Id::for_test(1), ItemKind::Ring);
        item.quality = Some(Quality::Common);
        let mut next = 1 << 64;
        let mut new_id = || {
            next += 1;
            Id::for_test(next)
        };
        give_form_to(&mut item, None, Seed::new(seed), request, &mut new_id).ok()?;
        Some(item)
    }

    fn metal(item: &Item) -> Material {
        let Some(ItemForm::Ring(ring)) = &item.form else {
            panic!("a ring");
        };
        ring.metal
    }

    #[test]
    fn crafted_rings_take_any_metal_rolled_ones_keep_four() {
        let listed = choices(ItemKind::Ring, Quality::Common, &RollRequest::NONE).materials;
        assert!(listed.contains(&Material::Steel) && listed.contains(&Material::Bronze));
        assert!(!listed.contains(&Material::Lead), "too soft, as necklaces'");
        let steel = RollRequest {
            material: Some(Material::Steel),
            ..RollRequest::NONE
        };
        let made = (0..24).find_map(|seed| ring(seed, &steel)).expect("made");
        assert_eq!(metal(&made), Material::Steel);
        for seed in 0..64 {
            let rolled = metal(&ring(seed, &RollRequest::NONE).expect("rolled"));
            let four = [
                Material::Copper,
                Material::Gold,
                Material::Iron,
                Material::Silver,
            ];
            assert!(four.contains(&rolled), "{rolled:?}");
        }
    }

    #[test]
    fn gems_have_hardness_and_soft_ones_favour_cabochons() {
        for gem in Material::GEMS {
            let hardness = gem.hardness().expect("every gem");
            assert!(
                hardness.least <= hardness.most && hardness.most <= 100,
                "{gem:?}"
            );
        }
        assert_eq!(Material::Diamond.hardness().unwrap().least, 100);
        assert_eq!(Material::Garnet.hardness().unwrap().least, 60);
        assert!(Material::Iron.hardness().is_none());
        assert!(Cut::ALL.contains(&Cut::Cabochon));
        let cabochons = |gem| {
            let request = RollRequest {
                gem_material: Some(gem),
                ..RollRequest::NONE
            };
            let listed = choices(ItemKind::Gem, Quality::Common, &request).gem_cuts;
            listed.contains(&Cut::Cabochon)
        };
        assert!(cabochons(Material::Onyx) && cabochons(Material::Diamond));
    }

    #[test]
    fn abrasives_are_stock_of_their_own_minerals() {
        assert_eq!(Stock::of(ItemKind::Abrasive), Some(Stock::Abrasive));
        assert_eq!(Stock::Abrasive.materials(), ABRASIVES.to_vec());
        for abrasive in ABRASIVES {
            assert_eq!(abrasive.category(), Category::Mineral);
            assert!(abrasive.hardness().is_some());
        }
        assert_eq!(Material::DiamondDust.name(), "Diamond Dust");
        assert!(Craft::LapidaryWheel.stores(ItemKind::Abrasive));
        assert!(!Craft::LapidaryWheel.stores(ItemKind::Gem));
    }

    #[test]
    fn benches_are_wooden_and_only_the_jewellers_is_fired() {
        assert_eq!(Craft::JewellersBench.length(), 2);
        assert_eq!(Craft::LapidaryWheel.length(), 1);
        assert!(Craft::JewellersBench.is_fired() && !Craft::JewellersBench.kept_lit());
        assert!(!Craft::JewellersBench.is_stone() && !Craft::LapidaryWheel.is_stone());
        assert!(!Craft::LapidaryWheel.is_fired());
        assert!(Craft::Forge.kept_lit() && Craft::Forge.is_stone());
    }

    #[test]
    fn towns_have_virtual_benches_by_their_shops() {
        let jeweller = [BuildingKind::Jeweller];
        let cutter = [BuildingKind::GemCutter];
        assert!(town_jewellers_bench(PoiKind::Town, &jeweller));
        assert!(!town_jewellers_bench(PoiKind::Town, &cutter));
        assert!(town_lapidary_wheel(PoiKind::Town, &cutter));
        assert!(!town_lapidary_wheel(PoiKind::Castle, &cutter));
    }

    #[test]
    fn jewellers_sell_tools_and_precious_ingots_gem_cutters_gems_and_abrasives() {
        let jeweller = sells(BuildingKind::Jeweller);
        for kind in [
            ItemKind::JewellersHammer,
            ItemKind::Burnisher,
            ItemKind::Ingot,
        ] {
            assert!(jeweller.iter().any(|&(sold, _)| sold == kind), "{kind:?}");
        }
        for seed in 0..32 {
            let request = stock_request(BuildingKind::Jeweller, ItemKind::Ingot, Seed::new(seed));
            let metal = request.material.expect("a metal");
            assert!(matches!(metal, Material::Silver | Material::Gold));
        }
        let cutter = sells(BuildingKind::GemCutter);
        for kind in [ItemKind::Gem, ItemKind::Abrasive] {
            assert!(cutter.iter().any(|&(sold, _)| sold == kind), "{kind:?}");
        }
        let rough = (0..64)
            .filter(|&seed| {
                let request =
                    stock_request(BuildingKind::GemCutter, ItemKind::Gem, Seed::new(seed));
                request.gem_cut == Some(Cut::Uncut)
            })
            .count();
        assert!((16..48).contains(&rough), "about half rough: {rough}");
    }
}

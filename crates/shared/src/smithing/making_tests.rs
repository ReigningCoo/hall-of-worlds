//! Planning and making (smithing plan PR 2): chance and quality, blanks
//! shaped from ingots and finished into items, pattern-welded and alloyed
//! ingots.

use super::*;
use crate::craft::{CERTAIN, Draft, Quench, WorkHistory, finish_seed};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn skilled(paths: &[(&str, u32)]) -> Skills {
    let mut skills = Skills::default();
    for &(path, percent) in paths {
        skills.set_percent(SkillId::find(path).unwrap(), percent);
    }
    skills
}

fn row(steps: &[Step]) -> Vec<SmithStep> {
    (steps.iter())
        .map(|&step| SmithStep {
            step,
            quality: Some(Quality::Common),
            small_anvil: false,
        })
        .collect()
}

fn ingot(metal: Material, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material: metal,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn work<'a>(steps: &'a [SmithStep], metal: Material, before: &'a WorkHistory) -> Work<'a> {
    Work {
        steps,
        metal,
        materials: Quality::Common,
        before,
        quench: None,
        draft: None,
        folds: 0,
        forge: true,
    }
}

#[test]
fn a_steps_root_leans_on_its_first_sub_skill() {
    // Power 64% (∛ 4), Precision 0%: (2 × 4 + 0) ÷ 3.
    let skills = skilled(&[(POWER, 64)]);
    assert_eq!(step_root(Step::Forge, &skills), 2);
    assert_eq!(step_root(Step::Swage, &skilled(&[(PRECISION, 64)])), 4);
}

#[test]
fn below_the_metals_level_or_beyond_the_pattern_halves_the_chance() {
    let none = WorkHistory::default();
    let steps = row(&[Step::Forge]);
    let able = skilled(&[(SMITHING, 40)]);
    let iron = plan_smithing(&work(&steps, Material::Iron, &none), &able);
    let steel = plan_smithing(&work(&steps, Material::Steel, &none), &able);
    let mithril = plan_smithing(&work(&steps, Material::Mithril, &none), &able);
    assert_eq!(iron.chance, steel.chance);
    assert_eq!(mithril.chance, iron.chance / 2);
    assert_eq!(
        skill_halvings(Material::Steel, None, &skilled(&[(SMITHING, 39)])),
        1
    );
    let sword = Draft::new(ItemKind::Longsword, None, RollRequest::NONE);
    let skills = skilled(&[(SMITHING, 40)]);
    // A draft asking nothing never goes beyond skill.
    assert_eq!(
        skill_halvings(Material::Iron, Some((&sword, WEAPONSMITHING)), &skills),
        0
    );
}

#[test]
fn folds_past_endurance_halve_the_chance() {
    assert_eq!(fold_halvings(0, &Skills::default()), 0);
    assert_eq!(fold_halvings(5, &Skills::default()), 1);
    assert_eq!(fold_halvings(6, &Skills::default()), 2);
    assert_eq!(fold_halvings(20, &skilled(&[(ENDURANCE, 100)])), 0);
}

#[test]
fn a_quench_that_holds_and_cold_work_raise_quality() {
    let none = WorkHistory::default();
    let finishing = row(&[Step::Sharpen, Step::Harden, Step::Fit]);
    let skills = skilled(&[(SMITHING, 100)]);
    let mut steel = work(&finishing, Material::Steel, &none);
    let plain = plan_smithing(&steel, &skills).quality;
    steel.quench = Some(&Quench::Brine);
    let brined = plan_smithing(&steel, &skills).quality;
    assert_eq!(brined, crate::craft::moved(plain, 2));
    let raised = row(&[Step::Raise, Step::Fit]);
    let bronze = plan_smithing(&work(&raised, Material::Bronze, &none), &skills).quality;
    let iron = plan_smithing(&work(&raised, Material::Iron, &none), &skills).quality;
    assert_eq!(bronze, crate::craft::moved(iron, COLD_WORK_STEPS));
    assert_eq!(
        metal_steps(Material::Iron, &[Step::Harden], Some(&Quench::Brine)),
        0
    );
}

fn new_ids() -> impl FnMut() -> Id {
    let mut n = 100;
    move || {
        n += 1;
        Id::for_test(n)
    }
}

#[test]
fn an_iron_longsword_is_shaped_then_finished() {
    let draft = Draft::new(ItemKind::Longsword, None, RollRequest::NONE);
    let blank = Blank::for_draft(&draft).unwrap();
    let shaping = [Step::Forge, Step::Swage];
    assert_eq!(check_shaping(blank, &shaping), Ok(()));
    let piece_id = Id::for_test(50);
    let grams = product_grams(
        &draft,
        Material::Iron,
        finish_seed(piece_id),
        CreatureKind::Human,
    )
    .unwrap();
    let used = ingot_use(blank, grams, &shaping);
    assert_eq!(used.grams, blank_grams(blank, grams));
    assert!(used.taken() > grams);

    let skills = skilled(&[(SMITHING, 100)]);
    let none = WorkHistory::default();
    let rows = row(&shaping);
    let planned = plan_smithing(&work(&rows, Material::Iron, &none), &skills);
    assert!(planned.chance >= CERTAIN);
    let history = planned.history.clone();
    let piece = shaped(
        &draft,
        Material::Iron,
        used.grams,
        (history, Quality::Common, planned.quality),
        piece_id,
        None,
    );
    assert_eq!(piece.work().unwrap().history.steps, 2);
    assert_eq!(Blank::of_piece(piece.work().unwrap()), Some(Blank::Blade));

    let finishing = [Step::Sharpen, Step::Fit];
    assert_eq!(
        check_finishing(blank, Material::Iron, &finishing, None),
        Ok(())
    );
    let mut ids = new_ids();
    let sword = completed(
        &piece,
        &draft,
        &finishing,
        None,
        Quality::Rare,
        CreatureKind::Human,
        (Id::for_test(60), None),
        &mut ids,
    )
    .expect("finishes");
    assert_eq!(sword.kind, ItemKind::Longsword);
    assert_eq!(sword.quality, Some(Quality::Rare));
    // Its weight is the one the ingot was measured for, from the same seed.
    let mut stand = stand_ins();
    let again = completed(
        &piece,
        &draft,
        &finishing,
        None,
        Quality::Rare,
        CreatureKind::Human,
        (Id::for_test(61), None),
        &mut stand,
    )
    .unwrap();
    assert_eq!(sword.own_weight(), again.own_weight());
    assert_eq!(sword.own_weight(), grams);
}

#[test]
fn two_ingots_weld_into_a_pattern_and_melt_into_an_alloy() {
    let iron = ingot(Material::Iron, 1000, 1);
    let steel = ingot(Material::Steel, 1000, 2);
    assert_eq!(check_weld(&iron, &steel, &[Step::Weld], 10), Ok(()));
    let refused = Err(SmithRefused::MissingStep(Step::Weld));
    assert_eq!(check_weld(&iron, &steel, &[Step::Forge], 10), refused);
    let refused = Err(SmithRefused::StepNotHere(Step::Harden));
    assert_eq!(
        check_weld(&iron, &steel, &[Step::Weld, Step::Harden], 1),
        refused
    );
    let leather = new_item(
        StockForm {
            stock: Stock::Leather,
            material: Material::Leather,
            ..ingot(Material::Iron, 1, 3).stock().unwrap().clone()
        },
        Quality::Common,
        Id::for_test(3),
        None,
    );
    assert_eq!(
        check_weld(&iron, &leather, &[Step::Weld], 1),
        Err(SmithRefused::NotIngot)
    );

    let a = ingot_of(&iron).unwrap();
    let b = ingot_of(&steel).unwrap();
    let welded = weld_ingot(
        a,
        b,
        (&[Step::Weld], 10),
        Quality::Rare,
        Id::for_test(4),
        None,
    );
    let form = welded.stock().unwrap();
    assert_eq!(form.material, Material::Steel);
    assert_eq!(form.pattern.unwrap().folds, 10);
    // Each fold 2%, the weld's heat 3%: 23% of 2 kg gone.
    assert_eq!(form.grams, 1540);
    assert_eq!(form.name(), "Pattern-welded Steel Ingot");
    // Welded once, never again.
    let refused = Err(SmithRefused::NotIngot);
    assert_eq!(check_weld(&welded, &iron, &[Step::Weld], 1), refused);
    // Worth more than a plain ingot of its weight.
    let plain = ingot(Material::Steel, 1540, 5);
    let plain = Item {
        quality: Some(Quality::Rare),
        ..plain
    };
    assert!(crate::value::each(&welded) > crate::value::each(&plain));

    let copper = (Material::Copper, 900);
    assert_eq!(
        alloy_of(copper, Some((Material::Tin, 100)), 0),
        Ok(Material::Bronze)
    );
    assert_eq!(
        alloy_of((Material::Iron, 1000), None, 1),
        Ok(Material::Steel)
    );
    let bronze = alloy_ingot(
        Material::Bronze,
        1000,
        Quality::Common,
        Id::for_test(6),
        None,
    );
    assert_eq!(bronze.stock().unwrap().grams, 980);
}

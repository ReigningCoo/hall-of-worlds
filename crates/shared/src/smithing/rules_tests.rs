//! Smithing's rules (smithing plan PR 2): metals, pattern welding,
//! alloying, waste and times, the quench, blanks and the checks.

use super::*;
use crate::armour::Construction;
use crate::craft::{CERTAIN, Draft, Quench};
use crate::item::{ItemKind, Quality};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::skill::{SkillId, Skills};

fn skilled(path: &str, percent: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(path).unwrap(), percent);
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

const LIT: ForgeHeat = ForgeHeat {
    forge: true,
    lit: true,
    always_lit: false,
};

#[test]
fn iron_cant_be_quenched_steel_can_copper_works_cold() {
    assert_eq!(hardening(Material::Iron), Hardening::None);
    assert_eq!(hardening(Material::Steel), Hardening::Quench);
    assert_eq!(hardening(Material::Adamantine), Hardening::Quench);
    for metal in [Material::Copper, Material::Bronze, Material::Brass] {
        assert_eq!(hardening(metal), Hardening::ColdWork, "{metal:?}");
        assert!(is_copper_family(metal));
    }
    assert!(!is_copper_family(Material::Gold));
}

#[test]
fn copper_cracks_past_the_cold_limit_unless_annealed() {
    use Step::{Draw, Forge, Raise};
    assert_eq!(cracks_at(Material::Copper, &[Raise, Raise, Raise]), None);
    assert_eq!(
        cracks_at(Material::Copper, &[Raise, Raise, Raise, Draw]),
        Some(3)
    );
    assert_eq!(
        cracks_at(Material::Copper, &[Raise, Raise, Forge, Raise, Raise]),
        None
    );
    // Steel and iron never crack this way.
    assert_eq!(cracks_at(Material::Steel, &[Raise; 6]), None);
    assert!(work_hardened(Material::Bronze, &[Forge, Raise]));
    assert!(!work_hardened(Material::Bronze, &[Raise, Forge]));
    assert!(!work_hardened(Material::Iron, &[Forge, Raise]));
}

#[test]
fn a_pattern_weld_takes_the_stronger_metal_and_folds_help_to_twenty() {
    let (metal, pattern) = welded((Material::Iron, 1000), (Material::Steel, 1000), 10);
    assert_eq!(metal, Material::Steel);
    assert_eq!(pattern.with, Material::Iron);
    assert_eq!(pattern.with_percent, 50);
    // Iron 1000‰, steel 1100‰: a mean of 1050, 10 folds 50 more.
    assert_eq!(pattern.strength(metal), 1100);
    let twenty = Pattern {
        folds: 20,
        ..pattern
    };
    let thirty = Pattern {
        folds: 30,
        ..pattern
    };
    assert_eq!(twenty.strength(metal), thirty.strength(metal));
    assert_eq!(pattern.value_percent(metal), PATTERN_VALUE_PERCENT);
    assert_eq!(pattern_steps(0), 1);
    assert_eq!(pattern_steps(10), 2);
    assert_eq!(pattern_steps(30), 3);
}

#[test]
fn copper_alloys_weld_poorly_but_are_worth_more() {
    let (metal, pattern) = welded((Material::Copper, 500), (Material::Silver, 500), 20);
    assert_eq!(metal, Material::Silver);
    assert!(pattern.poor_weld(metal));
    let sound = Pattern {
        with: Material::Gold,
        ..pattern
    };
    assert!(pattern.strength(metal) < sound.strength(metal));
    assert_eq!(pattern.value_percent(metal), POOR_WELD_VALUE_PERCENT);
}

#[test]
fn bronze_brass_and_steel_come_of_the_crucible() {
    let copper = (Material::Copper, 900);
    assert_eq!(alloy(copper, (Material::Tin, 100)), Ok(Material::Bronze));
    assert_eq!(alloy((Material::Zinc, 300), copper), Ok(Material::Brass));
    assert_eq!(
        alloy(copper, (Material::Tin, 20)),
        Err(AlloyRefused::TooLittle)
    );
    assert_eq!(
        alloy(copper, (Material::Tin, 900)),
        Err(AlloyRefused::TooMuch)
    );
    assert_eq!(
        alloy(copper, (Material::Iron, 100)),
        Err(AlloyRefused::NoAlloy)
    );
    assert_eq!(steel_kindling(2500), 3);
    assert_eq!(steel(Material::Iron, 2500, 3), Ok(Material::Steel));
    assert_eq!(steel(Material::Iron, 2500, 2), Err(AlloyRefused::Kindling));
    assert_eq!(alloyed_grams(1000), 980);
}

#[test]
fn waste_and_time_by_step() {
    use Step::{Draw, Forge, Sharpen, WeaveMail, Weld};
    assert_eq!(waste_percent(&[Forge, Sharpen], 0), 13);
    assert_eq!(waste_percent(&[Weld], 5), 13);
    assert_eq!(waste_percent(&[Draw], 0), 0);
    assert_eq!(waste_percent(&[Weld], 30), 63);
    let none = Skills::default();
    assert_eq!(Forge.seconds(0, &none), 20);
    assert_eq!(Forge.seconds(1600, &none), 60);
    assert_eq!(Forge.seconds(100_000, &none), 90);
    assert_eq!(WeaveMail.seconds(0, &none), 120);
    let skilled = skilled(POWER, 100);
    assert!(Forge.seconds(1600, &skilled) < 60);
    // Steel's quench is tempered after; a fold adds its own.
    let iron = run_seconds(&[Step::Harden], Material::Iron, 0, 0, &none);
    let steel = run_seconds(&[Step::Harden], Material::Steel, 0, 0, &none);
    assert_eq!(steel, iron + TEMPER_SECONDS);
    let folded = run_seconds(&[Weld], Material::Iron, 0, 4, &none);
    assert_eq!(folded, 20 + 4 * FOLD_SECONDS);
}

#[test]
fn quenches_fail_less_with_precision_and_lower_quality() {
    let none = Skills::default();
    assert_eq!(quench_fails(&Quench::Brine, &none), 3_300);
    assert_eq!(quench_fails(&Quench::Oil, &none), 1_500);
    assert_eq!(quench_fails(&Quench::Brine, &skilled(PRECISION, 100)), 0);
    assert!(quench_holds(0, 0));
    assert!(!quench_holds(2_500, 2_499));
    assert!(quench_holds(2_500, 2_500));
    assert!(quench_holds(0, CERTAIN - 1));
    assert_eq!(quench_steps(&Quench::Brine), 2);
    assert_eq!(quench_steps(&Quench::Water), 1);
    let mut piece = crate::item::Item::new(crate::id::Id::for_test(1), ItemKind::WorkPiece);
    piece.quality = Some(Quality::Rare);
    quench_failed(&mut piece);
    assert_eq!(piece.quality, Some(Quality::Uncommon));
    piece.quality = Some(Quality::Poor);
    quench_failed(&mut piece);
    assert_eq!(piece.quality, Some(Quality::Poor));
}

fn armour(construction: Construction) -> Draft {
    let request = RollRequest {
        construction: Some(construction),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::TorsoArmour, None, request)
}

#[test]
fn blanks_by_what_is_made() {
    let sword = Draft::new(ItemKind::Longsword, None, RollRequest::NONE);
    assert_eq!(Blank::for_draft(&sword), Some(Blank::Blade));
    let flail = Draft::new(ItemKind::Flail, None, RollRequest::NONE);
    assert_eq!(Blank::for_draft(&flail), Some(Blank::Head));
    // Maces are made as heads for Woodwork to haft (PR 7).
    let mace = Draft::new(ItemKind::Mace, None, RollRequest::NONE);
    assert_eq!(Blank::for_draft(&mace), None);
    assert_eq!(
        Blank::for_draft(&armour(Construction::Plate)),
        Some(Blank::Sheet)
    );
    assert_eq!(
        Blank::for_draft(&armour(Construction::Mail)),
        Some(Blank::Rings)
    );
    assert_eq!(
        Blank::for_draft(&armour(Construction::Lamellar)),
        Some(Blank::Scale)
    );
    assert_eq!(Blank::for_draft(&armour(Construction::Leather)), None);
    let bare = Draft::new(ItemKind::TorsoArmour, None, RollRequest::NONE);
    assert_eq!(Blank::for_draft(&bare), None);
    assert_eq!(Blank::Blade.product_skill(), WEAPONSMITHING);
    assert_eq!(Blank::Rings.product_skill(), ARMOURSMITHING);
    assert_eq!(Blank::Bar.product_skill(), BLACKSMITHING);
}

#[test]
fn hot_steps_need_a_lit_forge_and_the_metal_its_tools() {
    let forge = row(&[Step::Forge]);
    assert_eq!(check_work(&forge, Material::Iron, 1000, LIT), Ok(()));
    let cold = ForgeHeat { lit: false, ..LIT };
    let refused = Err(SmithRefused::NeedsForge(Step::Forge));
    assert_eq!(check_work(&forge, Material::Iron, 1000, cold), refused);
    // Cold steps work anywhere.
    let files = row(&[Step::Finish]);
    assert_eq!(
        check_work(&files, Material::Iron, 1000, ForgeHeat::default()),
        Ok(())
    );
    let refused = Err(SmithRefused::ToolTooPoor(Step::Forge));
    assert_eq!(check_work(&forge, Material::Mithril, 1000, LIT), refused);
    let rare = [SmithStep {
        quality: Some(Quality::Epic),
        ..forge[0]
    }];
    assert_eq!(check_work(&rare, Material::Mithril, 1000, LIT), Ok(()));
    let refused = Err(SmithRefused::NeedsAlwaysLit);
    assert_eq!(check_work(&rare, Material::Adamantine, 1000, LIT), refused);
    let always = ForgeHeat {
        always_lit: true,
        ..LIT
    };
    assert_eq!(
        check_work(&rare, Material::Adamantine, 1000, always),
        Ok(())
    );
    assert_eq!(
        check_work(&[], Material::Iron, 1, LIT),
        Err(SmithRefused::NoSteps)
    );
}

#[test]
fn the_small_anvil_works_only_small_pieces() {
    let small = [SmithStep {
        small_anvil: true,
        ..row(&[Step::Forge])[0]
    }];
    assert_eq!(
        check_work(&small, Material::Iron, SMALL_ANVIL_GRAMS, LIT),
        Ok(())
    );
    let refused = Err(SmithRefused::TooBigForSmallAnvil);
    assert_eq!(
        check_work(&small, Material::Iron, SMALL_ANVIL_GRAMS + 1, LIT),
        refused
    );
}

#[test]
fn each_blank_has_its_route() {
    use Step::*;
    assert_eq!(check_shaping(Blank::Blade, &[Forge, Swage]), Ok(()));
    let missing = Err(SmithRefused::MissingStep(Swage));
    assert_eq!(check_shaping(Blank::Blade, &[Forge]), missing);
    let stray = Err(SmithRefused::StepNotHere(Harden));
    assert_eq!(check_shaping(Blank::Blade, &[Forge, Swage, Harden]), stray);
    assert_eq!(check_shaping(Blank::Head, &[Found]), Ok(()));
    assert_eq!(check_shaping(Blank::Rings, &[Draw]), Ok(()));

    let steel = Material::Steel;
    let water = Quench::Water;
    let blade = check_finishing(Blank::Blade, steel, &[Sharpen, Harden, Fit], Some(&water));
    assert_eq!(blade, Ok(()));
    let early = check_finishing(Blank::Blade, steel, &[Sharpen, Fit, Harden], Some(&water));
    assert_eq!(early, Err(SmithRefused::FitBeforeHarden));
    let dry = check_finishing(Blank::Blade, steel, &[Sharpen, Harden, Fit], None);
    assert_eq!(dry, Err(SmithRefused::Quench));
    let wet = check_finishing(Blank::Blade, steel, &[Sharpen, Fit], Some(&water));
    assert_eq!(wet, Err(SmithRefused::Quench));
    let iron = check_finishing(
        Blank::Blade,
        Material::Iron,
        &[Sharpen, Harden, Fit],
        Some(&water),
    );
    assert_eq!(iron, Err(SmithRefused::CannotHarden));
    let bronze = check_finishing(Blank::Sheet, Material::Bronze, &[Raise, Fit], None);
    assert_eq!(bronze, Ok(()));
    let mail = check_finishing(Blank::Rings, Material::Iron, &[Fit], None);
    assert_eq!(mail, Err(SmithRefused::MissingStep(WeaveMail)));
}

#[test]
fn the_anvil_decides_a_blades_shape_and_files_armours_finish() {
    use crate::item_form::Field;
    assert_eq!(
        OPTIONS.tool_for(ItemKind::Longsword, Field::Limits),
        Some(ItemKind::Anvil)
    );
    assert_eq!(
        OPTIONS.tool_for(ItemKind::TorsoArmour, Field::Style),
        Some(ItemKind::Vise)
    );
    assert_eq!(
        OPTIONS.tool_for(ItemKind::TorsoArmour, Field::Finish),
        Some(ItemKind::Files)
    );
    assert_eq!(
        OPTIONS.tool_for(ItemKind::TorsoArmour, Field::Construction),
        None
    );
    let plate = armour(Construction::Plate);
    let request = request_for(&plate, &[]);
    assert_eq!(request.construction, Some(Construction::Plate));
}

//! Tailoring's tools and processes (tailoring plan PR 3).

use super::*;
use crate::clothing::{Pattern, Weave};
use crate::dye::Tint;
use crate::fibre::Fibre;
use crate::herb::Rgb;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::potion::{BottleForm, Liquid};
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};
use crate::underclothes::Cloth;

pub(super) fn piece(form: StockForm, id: u128) -> Item {
    new_item(form, Quality::Common, Id::for_test(id), None)
}

pub(super) fn stock(stock: Stock, material: Material, grams: u32) -> StockForm {
    StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    }
}

pub(super) fn fibre(fibre: Fibre, grams: u32) -> StockForm {
    StockForm {
        source: Some(fibre.key().to_owned()),
        ..stock(Stock::Fibre, fibre.thread(), grams)
    }
}

fn thread(material: Material, colour: Option<Rgb>, grade: Grade) -> StockForm {
    StockForm {
        textile: Some(Textile {
            colour,
            grade: Some(grade),
            ..Textile::default()
        }),
        ..stock(Stock::Thread, material, 500)
    }
}

pub(super) fn dye_bottle(id: u128, colour: Rgb, fixed: bool) -> Item {
    let liquid = Liquid::Dye(Tint { colour, fixed });
    Item {
        form: Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 1))),
        ..Item::new(Id::for_test(id), ItemKind::Bottle)
    }
}

pub(super) fn steps(tools: &[Tool]) -> Vec<TailorStep> {
    (tools.iter())
        .map(|&tool| TailorStep {
            tool,
            quality: Some(Quality::Common),
        })
        .collect()
}

fn process<'a>(row: &'a [TailorStep], inputs: &'a [&'a Item]) -> Process<'a> {
    Process {
        steps: row,
        inputs,
        combed: false,
        cloth: ClothAsk::default(),
        dyes: &[],
        water: false,
        heat: true,
        bench: false,
        loom: false,
        wheel: false,
    }
}

pub(super) fn master() -> Skills {
    let mut skills = Skills::default();
    for path in [
        TAILORING,
        CARDING,
        SPINNING,
        WEAVING,
        DYEING,
        CUTTING_OUT,
        SEWING,
    ] {
        skills.practise(SkillId::find(path).unwrap(), 1_000_000);
    }
    skills
}

#[test]
fn each_tool_is_an_item_with_a_sub_skill_in_the_tree() {
    for tool in Tool::ALL {
        let item = Item::new(Id::for_test(1), tool.item());
        assert!(item.kind.is_tailor_tool());
        assert_eq!(Tool::of_item(&item), Some(tool));
        assert!(SkillId::find(tool.sub_skill()).is_some(), "{tool:?}");
        assert!(tool.sub_skill().starts_with(TAILORING));
    }
    assert!(
        SkillId::find(TAILORING).is_some(),
        "old saves' Tailoring kept"
    );
}

#[test]
fn wool_carded_and_spun_becomes_thread_by_the_spinners_skill() {
    let wool = piece(fibre(Fibre::SheepWool, 1000), 1);
    let row = steps(&[Tool::Cards, Tool::Spindle]);
    let novice = process(&row, &[&wool]).check(&Skills::default()).unwrap();
    assert_eq!(novice.form.stock, Stock::Thread);
    assert_eq!(novice.form.grams, 902);
    assert_eq!(novice.form.name(), "Coarse Wool Thread");
    let fine = process(&row, &[&wool]).check(&master()).unwrap();
    assert_eq!(fine.form.textile.unwrap().grade, Some(Grade::Fine));
}

#[test]
fn combing_leaves_tow_which_spins_only_coarse() {
    let flax = piece(fibre(Fibre::Flax, 1000), 1);
    let row = steps(&[Tool::Cards]);
    let combed = Process {
        combed: true,
        ..process(&row, &[&flax])
    }
    .check(&master())
    .unwrap();
    let tow = combed.tow.unwrap();
    assert_eq!(tow.grams, 237);
    assert_eq!(combed.form.grams, 950 - 237);
    assert_eq!(tow.name(), "Tow of Flax");
    let tow = piece(tow, 2);
    let row = steps(&[Tool::Cards, Tool::Spindle]);
    let spun = process(&row, &[&tow]).check(&master()).unwrap();
    assert_eq!(spun.form.textile.unwrap().grade, Some(Grade::Coarse));
    let inputs = [&tow];
    let again = Process {
        combed: true,
        ..process(&row, &inputs)
    };
    assert_eq!(again.check(&master()), Err(ProcessRefused::Combing));
}

#[test]
fn a_second_spindle_plies_and_a_third_is_refused() {
    let wool = piece(fibre(Fibre::SheepWool, 1000), 1);
    let row = steps(&[Tool::Cards, Tool::Spindle, Tool::Spindle]);
    let plied = process(&row, &[&wool]).check(&master()).unwrap();
    assert!(plied.form.textile.unwrap().plied);
    let row = steps(&[Tool::Cards, Tool::Spindle, Tool::Spindle, Tool::Spindle]);
    let refused = process(&row, &[&wool]).check(&master());
    assert_eq!(refused, Err(ProcessRefused::CantTake(Tool::Spindle)));
    let row = steps(&[Tool::Spindle]);
    let raw = process(&row, &[&wool]).check(&master());
    assert_eq!(raw, Err(ProcessRefused::CantTake(Tool::Spindle)));
}

#[test]
fn the_band_loom_weaves_narrow_cloth_patterned_by_its_thread_colours() {
    let red = piece(
        thread(Material::Wool, Some(Rgb(200, 0, 0)), Grade::Medium),
        1,
    );
    let blue = piece(
        thread(Material::Wool, Some(Rgb(0, 0, 200)), Grade::Medium),
        2,
    );
    let row = steps(&[Tool::BandLoom]);
    let ask = |weave, pattern| ClothAsk {
        weave,
        pattern,
        cloth: Cloth::Plain,
    };
    let woven = |ask: ClothAsk, inputs: &[&Item]| {
        Process {
            cloth: ask,
            ..process(&row, inputs)
        }
        .check(&master())
    };
    let tartan = woven(ask(Weave::Twill, Pattern::Tartan), &[&red, &blue]).unwrap();
    let textile = tartan.form.textile.clone().unwrap();
    assert!(textile.narrow);
    assert_eq!(textile.colour, Some(Rgb(200, 0, 0)));
    assert_eq!(textile.contrast, Some(Rgb(0, 0, 200)));
    assert_eq!(tartan.form.grams, 900);
    assert!(tartan.form.name().ends_with("Tartan Wool Twill Band"));
    let refused = woven(ask(Weave::Plain, Pattern::Tartan), &[&red, &blue]);
    assert_eq!(refused, Err(ProcessRefused::Pattern));
    let refused = woven(ask(Weave::Plain, Pattern::Plain), &[&red, &blue]);
    assert_eq!(refused, Err(ProcessRefused::Pattern));
    let refused = woven(ask(Weave::Velvet, Pattern::Plain), &[&red]);
    assert_eq!(refused, Err(ProcessRefused::NeedsLoom));
    let linen = piece(thread(Material::Linen, None, Grade::Medium), 3);
    let lawn = ClothAsk {
        cloth: Cloth::Lawn,
        ..ClothAsk::default()
    };
    assert_eq!(woven(lawn, &[&linen]), Err(ProcessRefused::Cloth));
    let fine = piece(thread(Material::Linen, None, Grade::Fine), 4);
    assert!(woven(lawn, &[&fine]).is_ok());
}

#[test]
fn the_vat_dyes_with_enough_dye_when_heated() {
    let cloth = piece(stock(Stock::Cloth, Material::Wool, 300), 1);
    let one = dye_bottle(2, Rgb(150, 20, 20), false);
    let two = dye_bottle(3, Rgb(150, 20, 20), true);
    let row = steps(&[Tool::Vat]);
    let dyed = |dyes: &[&Item], heat| {
        Process {
            dyes,
            heat,
            ..process(&row, &[&cloth])
        }
        .check(&master())
    };
    assert_eq!(dyed(&[&one], true), Err(ProcessRefused::TooLittleDye));
    assert_eq!(dyed(&[&one, &two], false), Err(ProcessRefused::NoHeat));
    let done = dyed(&[&one, &two], true).unwrap();
    assert_eq!(done.dye_ml, 150);
    assert!(done.unfixed, "one bottle unfixed makes the bath unfixed");
    assert_eq!(
        done.form.textile.clone().unwrap().colour,
        Some(Rgb(150, 20, 20))
    );
    let fixed = dyed(&[&two, &two], true).unwrap();
    let skills = master();
    let inputs = [&cloth];
    let process = Process {
        dyes: &[&two, &two],
        ..process(&row, &inputs)
    };
    let unfixed = Process {
        dyes: &[&one, &two],
        ..process.clone()
    };
    let poorer = plan_process(&unfixed, &done, &skills).quality;
    assert!(poorer < plan_process(&process, &fixed, &skills).quality);
}

#[test]
fn water_in_the_vat_felts_loose_wool_and_fulls_wool_cloth() {
    let row = steps(&[Tool::Vat]);
    let wool = piece(fibre(Fibre::SheepWool, 1000), 1);
    let watered = |item: &Item| {
        Process {
            water: true,
            ..process(&row, &[item])
        }
        .check(&master())
    };
    let felt = watered(&wool).unwrap();
    assert_eq!(felt.form.stock, Stock::Cloth);
    assert_eq!(felt.form.material, Material::Felt);
    let cloth = piece(stock(Stock::Cloth, Material::Wool, 1000), 2);
    let fulled = watered(&cloth).unwrap();
    assert!(fulled.form.textile.clone().unwrap().fulled);
    assert_eq!(
        watered(&piece(fulled.form, 3)),
        Err(ProcessRefused::NotFulling)
    );
    let linen = piece(stock(Stock::Cloth, Material::Linen, 1000), 4);
    assert_eq!(watered(&linen), Err(ProcessRefused::NotFulling));
}

#[test]
fn processes_refuse_design_tools_and_mixed_inputs() {
    let wool = piece(fibre(Fibre::SheepWool, 1000), 1);
    let flax = piece(fibre(Fibre::Flax, 1000), 2);
    let row = steps(&[Tool::Cards]);
    assert_eq!(
        process(&row, &[&wool, &flax]).check(&master()),
        Err(ProcessRefused::Mixed)
    );
    let row = steps(&[Tool::Shears]);
    assert_eq!(
        process(&row, &[&wool]).check(&master()),
        Err(ProcessRefused::NeedsDesign(Tool::Shears))
    );
}

#[test]
fn a_hard_fibre_is_a_step_harder_until_the_sub_skill_grows() {
    let row = steps(&[Tool::Cards, Tool::Spindle, Tool::BandLoom]);
    let hard = Tool::ALL
        .into_iter()
        .any(|tool| tool.ease(Fibre::HorseHair) == crate::fibre::Ease::Hard);
    let counted = hard_steps(&row, Some(Fibre::HorseHair), &Skills::default());
    assert_eq!(hard, counted > 0);
    assert_eq!(hard_steps(&row, Some(Fibre::HorseHair), &master()), 0);
}

#[test]
fn steps_take_less_time_with_skill() {
    let row = steps(&Tool::ALL);
    assert_eq!(run_seconds(&row, &Skills::default(), false), 180);
    assert!(run_seconds(&row, &master(), false) <= 108);
}

#[test]
fn a_spinning_wheel_spins_faster_and_finer() {
    let spin = steps(&[Tool::Spindle]);
    let skills = Skills::default();
    assert_eq!(run_seconds(&spin, &skills, false), 30);
    assert_eq!(run_seconds(&spin, &skills, true), 30 / WHEEL_SPEED);
    let card = steps(&[Tool::Cards]);
    assert_eq!(
        run_seconds(&card, &skills, true),
        run_seconds(&card, &skills, false)
    );
    let grades = |root: u32| {
        let by_hand = spun_grade(root, Some(Fibre::Flax), Prep::Carded, false);
        (
            by_hand,
            spun_grade(root, Some(Fibre::Flax), Prep::Carded, true),
        )
    };
    assert!((0..6).map(grades).all(|(hand, wheel)| wheel >= hand));
    assert!((0..6).map(grades).any(|(hand, wheel)| wheel > hand));
}

/// Bought thread says nothing of what was done to it; thread that was dyed
/// says so. Both go on the loom together.
#[test]
fn bought_thread_weaves_with_dyed_thread_of_its_kind() {
    let bought = piece(stock(Stock::Thread, Material::Wool, 500), 1);
    let mut form = stock(Stock::Thread, Material::Wool, 500);
    form.textile = Some(Textile {
        colour: Some(Rgb(200, 20, 20)),
        ..Textile::default()
    });
    let red = piece(form, 2);
    let row = steps(&[Tool::BandLoom]);
    let both = [&bought, &red];
    let mut weaving = process(&row, &both);
    weaving.cloth.pattern = Pattern::Striped;
    let woven = weaving.check(&master()).unwrap();
    let textile = woven.form.textile.unwrap();
    assert_eq!(textile.pattern, Some(Pattern::Striped));
    assert_eq!(textile.contrast, Some(Rgb(200, 20, 20)));
}

#[test]
fn thread_dyed_in_the_vat_is_woven_in_its_new_colour() {
    let green = thread(Material::Wool, Some(Rgb(20, 120, 20)), Grade::Medium);
    let green = piece(green, 1);
    let dyes: Vec<Item> = (2..8)
        .map(|id| dye_bottle(id, Rgb(150, 20, 20), true))
        .collect();
    let dyes: Vec<&Item> = dyes.iter().collect();
    let row = steps(&[Tool::Vat, Tool::BandLoom]);
    let inputs = [&green];
    let woven = Process {
        dyes: &dyes,
        heat: true,
        ..process(&row, &inputs)
    };
    let done = woven.check(&master()).unwrap();
    assert_eq!(done.form.stock, Stock::Cloth);
    let textile = done.form.textile.unwrap();
    assert_eq!(textile.colour, Some(Rgb(150, 20, 20)));
    assert_eq!(textile.contrast, None);
}

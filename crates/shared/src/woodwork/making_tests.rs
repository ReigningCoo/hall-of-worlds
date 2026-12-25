//! Making things from drafts (woodwork plan PR 2).

use super::*;
use crate::cask::Toast;
use crate::craft::{CERTAIN, Draft, Quench};
use crate::creature::CreatureKind;
use crate::herb::Stat;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::{Material, WOODS};
use crate::potion::{Contents, Dose};
use crate::ranged::{Ammo, AmmoMake, Head};
use crate::skill::{SkillId, Skills};

fn piece(wood: Material, blank: Blank, green_day: Option<u64>) -> Item {
    let cut = WoodCut { blank, green_day };
    new_wood_piece(wood, cut, 20_000, Quality::Common, Id::for_test(9), None)
}

fn steps(tools: &[Tool]) -> Vec<WoodStep> {
    let quality = |tool: Tool| (tool != Tool::Lathe).then_some(Quality::Common);
    (tools.iter())
        .map(|&tool| WoodStep {
            tool,
            quality: quality(tool),
        })
        .collect()
}

const BENCH_FIRE: Place = Place {
    workbench: true,
    fire: true,
};

fn making<'a>(draft: &'a Draft, row: &'a [WoodStep], parts: &'a [&'a Item]) -> Making<'a> {
    Making {
        draft,
        steps: row,
        parts,
        metal: &[],
        finish: None,
        toast: Toast::Untoasted,
        place: BENCH_FIRE,
        today: 0,
        wearer: CreatureKind::Human,
    }
}

fn skilled(percent: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(WOODWORK).unwrap(), percent);
    skills
}

fn ammo_draft(make: AmmoMake) -> Draft {
    let request = RollRequest {
        ammo: Some(make),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Arrow, None, request)
}

/// Makes a checked `making` at Common.
fn made(making: &Making) -> Made {
    let product = making.check().unwrap();
    let uses = part_uses(making, product, Id::for_test(50)).unwrap();
    let history = plan_making(making, product, &skilled(0)).history;
    let wearer = making.wearer;
    let (id, mut ids) = (Id::for_test(50), stand_ins());
    make(
        making,
        product,
        &uses,
        history,
        Quality::Common,
        wearer,
        id,
        None,
        &mut ids,
    )
    .unwrap()
}

/// Makes the product of `kind` in the first wood that suits it, from parts
/// of its blanks, with only its own tools.
fn make_in_any_wood(kind: ItemKind) -> (Material, Made) {
    let product = Product::of(kind).unwrap();
    let draft = Draft::new(kind, None, RollRequest::NONE);
    let row = steps(product.tools);
    for wood in WOODS.iter().map(|wood| wood.material) {
        let parts: Vec<Item> = product
            .parts
            .iter()
            .map(|&b| piece(wood, b, None))
            .collect();
        let parts: Vec<&Item> = parts.iter().collect();
        let making = making(&draft, &row, &parts);
        assert_eq!(making.check(), Ok(product), "{kind:?}");
        if part_uses(&making, product, Id::for_test(50)).is_ok() {
            return (wood, made(&making));
        }
    }
    panic!("no wood makes a {kind:?}");
}

#[test]
fn every_product_can_be_made_of_wood() {
    for product in &PRODUCTS {
        let (wood, made) = make_in_any_wood(product.kind);
        assert_eq!(made.item.kind, product.kind);
        if let Some(ItemForm::Ranged(form)) = &made.item.form {
            assert_eq!(form.main, wood, "{:?}", product.kind);
        }
    }
}

#[test]
fn arrows_come_by_the_dozen_with_wooden_heads() {
    let (_, arrows) = make_in_any_wood(ItemKind::Arrow);
    assert_eq!(arrows.item.count, 12);
    let make = arrows.item.ammo().unwrap().make;
    assert_eq!((make.ammo, make.head), (Ammo::Arrow, Some(Head::Blunt)));
    let fire = AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(Head::Fire),
        damaged: false,
    };
    let draft = ammo_draft(fire);
    let product = Product::of(ItemKind::Arrow).unwrap();
    // Kept only when the Chisel, which decides it, was used.
    assert_eq!(
        request_for(&draft, product, &[Tool::Chisel]).ammo,
        Some(fire)
    );
    let blunt = request_for(&draft, product, &[Tool::Drawknife])
        .ammo
        .unwrap();
    assert_eq!(blunt.head, Some(Head::Blunt));
    let metal = ammo_draft(AmmoMake {
        head: Some(Head::Bodkin),
        ..fire
    });
    assert!(head_allowed(&draft) && !head_allowed(&metal));
    let shaft = piece(Material::Ash, Blank::Shaft, None);
    let row = steps(&[Tool::Drawknife, Tool::Chisel]);
    let parts = [&shaft];
    assert_eq!(making(&metal, &row, &parts).check(), Err(MakeRefused::Head));
    let fired = made(&making(&draft, &row, &parts));
    assert_eq!(fired.item.ammo().unwrap().make.head, Some(Head::Fire));
}

#[test]
fn a_making_is_checked() {
    let bowl = Draft::new(ItemKind::Bowl, None, RollRequest::NONE);
    let billet = piece(Material::Ash, Blank::Billet, None);
    let row = steps(&[Tool::Lathe]);
    let parts = [&billet];
    let mut away = making(&bowl, &row, &parts);
    away.place.workbench = false;
    assert_eq!(away.check(), Err(MakeRefused::LatheAwayFromBench));
    let none = steps(&[Tool::Chisel]);
    let lacking = making(&bowl, &none, &parts);
    assert_eq!(lacking.check(), Err(MakeRefused::MissingTool(Tool::Lathe)));
    let board = piece(Material::Ash, Blank::Board, None);
    let wrong = [&board];
    let refused = Err(MakeRefused::WrongPart(0));
    assert_eq!(making(&bowl, &row, &wrong).check(), refused);
    assert_eq!(
        making(&bowl, &row, &[]).check(),
        Err(MakeRefused::PartCount)
    );
    let mut toasted = making(&bowl, &row, &parts);
    toasted.toast = Toast::Light;
    assert_eq!(toasted.check(), Err(MakeRefused::Toast));
    let mut watered = making(&bowl, &row, &parts);
    watered.finish = Some(Quench::Water);
    assert_eq!(watered.check(), Err(MakeRefused::Finish));
    let sword = Draft::new(ItemKind::Longsword, None, RollRequest::NONE);
    assert_eq!(
        making(&sword, &row, &parts).check(),
        Err(MakeRefused::NotMade)
    );
}

#[test]
fn casks_bend_and_toast_at_a_fire() {
    let cask = Draft::new(ItemKind::Cask, None, RollRequest::NONE);
    let stave = piece(Material::Oak, Blank::Stave, None);
    let row = steps(&[Tool::Drawknife, Tool::Mallet]);
    let parts = [&stave, &stave];
    let mut cold = making(&cask, &row, &parts);
    cold.place.fire = false;
    assert_eq!(cold.check(), Err(MakeRefused::NeedsFire));
    let mut toasted = making(&cask, &row, &parts);
    toasted.toast = Toast::Heavy;
    let cask = made(&toasted);
    let Some(ItemForm::Cask(form)) = &cask.item.form else {
        panic!("a cask");
    };
    assert_eq!((form.toast, form.wood), (Toast::Heavy, Material::Oak));
    assert!(cask.kindling.is_some(), "a quarter again is offcuts");
    assert_eq!(Toast::Heavy.ageing_percent(), 130);
}

#[test]
fn too_small_a_part_is_refused() {
    let bow = Draft::new(ItemKind::Bow, None, RollRequest::NONE);
    let cut = WoodCut {
        blank: Blank::Stave,
        green_day: None,
    };
    let small = new_wood_piece(
        Material::Yew,
        cut,
        100,
        Quality::Common,
        Id::for_test(1),
        None,
    );
    let row = steps(&[Tool::Axe, Tool::Drawknife]);
    let parts = [&small];
    let bowing = making(&bow, &row, &parts);
    let product = bowing.check().unwrap();
    let short = part_uses(&bowing, product, Id::for_test(50));
    assert_eq!(short, Err(MakeRefused::TooLittle(0)));
}

#[test]
fn riven_seasoned_wood_and_a_workbench_make_better_bows() {
    let bow = Draft::new(ItemKind::Bow, None, RollRequest::NONE);
    let product = Product::of(ItemKind::Bow).unwrap();
    let row = steps(&[Tool::Axe, Tool::Drawknife]);
    let skills = skilled(100);
    let stave = piece(Material::Yew, Blank::Stave, None);
    let green = piece(Material::Yew, Blank::Stave, Some(0));
    let riven = [&stave];
    let greens = [&green];
    let good = plan_making(&making(&bow, &row, &riven), product, &skills);
    let worse = plan_making(&making(&bow, &row, &greens), product, &skills);
    assert!(good.chance >= CERTAIN);
    assert!(good.quality > worse.quality, "{good:?} {worse:?}");
    let mut away = making(&bow, &row, &riven);
    away.place.workbench = false;
    let away = plan_making(&away, product, &skills);
    assert!(away.quality <= AWAY_BEST && away.quality <= good.quality);
    let unlucky = CERTAIN - 1;
    assert_eq!(rolled(&good, false, 0, unlucky), Some(good.quality));
    assert_eq!(rolled(&good, false, 0, 0), Some(AWAY_BEST), "luck held");
    assert_eq!(capped(Quality::Legendary, false), AWAY_BEST);
}

#[test]
fn the_lathe_counts_as_the_workbenchs_and_a_finish_is_a_step() {
    let bowl = Draft::new(ItemKind::Bowl, None, RollRequest::NONE);
    let product = Product::of(ItemKind::Bowl).unwrap();
    let billet = piece(Material::Ash, Blank::Billet, None);
    let row = steps(&[Tool::Lathe]);
    let parts = [&billet];
    let mut finished = making(&bowl, &row, &parts);
    let plain = plan_making(&finished, product, &skilled(0));
    assert_eq!(plain.history.steps, 1);
    assert_eq!(plain.history.bench_roots.len(), 1);
    let strength = Dose {
        stat: Stat::Strength,
        step: 2,
    };
    finished.finish = Some(Quench::Potion(Contents::new([strength])));
    assert_eq!(chance_steps(&finished), 2);
    assert!(
        made(&finished).item.quenched.is_some(),
        "a potion finish lasts"
    );
}

/// A trap draft asking `piece` (traps plan PR 10).
fn trap_draft(kind: ItemKind, piece: Option<crate::trap::TrapPiece>) -> Draft {
    let request = RollRequest {
        trap: piece,
        ..RollRequest::NONE
    };
    Draft::new(kind, None, request)
}

fn trap_of(item: &Item) -> Option<crate::trap::TrapPiece> {
    match &item.form {
        Some(ItemForm::Trap(trap)) => Some(trap.piece),
        _ => None,
    }
}

#[test]
fn deadfalls_and_pressure_plates_are_woodworks_traps() {
    use crate::trap::{Device, TrapPiece, TriggerItem};
    let (_, deadfall) = make_in_any_wood(ItemKind::Trap);
    assert_eq!(
        trap_of(&deadfall.item),
        Some(TrapPiece::Device(Device::Deadfall))
    );
    let (_, plate) = make_in_any_wood(ItemKind::TrapTrigger);
    let plate_piece = TrapPiece::Trigger(TriggerItem::PressurePlate);
    assert_eq!(trap_of(&plate.item), Some(plate_piece));
    // A snare is Leatherwork's.
    let product = Product::of(ItemKind::Trap).unwrap();
    let snare = trap_draft(ItemKind::Trap, Some(TrapPiece::Device(Device::Snare)));
    let row = steps(product.tools);
    let wood = Material::Oak;
    let parts: Vec<Item> = (product.parts.iter())
        .map(|&b| piece(wood, b, None))
        .collect();
    let parts: Vec<&Item> = parts.iter().collect();
    assert_eq!(
        making(&snare, &row, &parts).check(),
        Err(MakeRefused::NotMade)
    );
}

#[test]
fn wood_is_weighed_for_the_size_of_who_holds_it() {
    let product = Product::of(ItemKind::Bow).unwrap();
    let draft = Draft::new(ItemKind::Bow, None, RollRequest::NONE);
    let row = steps(product.tools);
    let stave = piece(Material::Yew, Blank::Stave, None);
    let parts = [&stave];
    let kept = |wearer| {
        let making = Making {
            wearer,
            ..making(&draft, &row, &parts)
        };
        let item = made(&making).item;
        let uses = part_uses(&making, product, Id::for_test(50)).unwrap();
        assert!(uses[0].grams >= item.own_weight(), "{wearer:?}");
        item.own_weight()
    };
    let human = kept(CreatureKind::Human);
    assert!(kept(CreatureKind::Minotaur) > human);
    assert!(kept(CreatureKind::Halfling) < human);
}

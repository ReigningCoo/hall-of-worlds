//! Making goods from drafts (leatherwork plan PR 4).

use super::*;
use crate::armour::Construction;
use crate::craft::{CERTAIN, Draft, Quench};
use crate::creature::CreatureKind;
use crate::footwear::Height;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, RollRequest, try_make_item};
use crate::material::Material;
use crate::rng::Seed;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn stock(stock: Stock, material: Material, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn leather(material: Material, grams: u32) -> Item {
    stock(Stock::Leather, material, grams, 10)
}

fn thread() -> Item {
    stock(Stock::Thread, Material::Linen, 200, 11)
}

fn part(kind: ItemKind, count: u32, id: u128) -> Item {
    let order = ItemOrder::plain(kind, Quality::Common);
    let human = CreatureKind::Human;
    let mut ids = stand_ins();
    let item = try_make_item(
        &order,
        human,
        Id::for_test(id),
        Seed::new(1),
        None,
        &mut ids,
    );
    let mut item = item.unwrap();
    if item.is_counted() {
        item.count = count;
    }
    item
}

fn steps(tools: &[Tool]) -> Vec<LeatherStep> {
    (tools.iter())
        .map(|&tool| LeatherStep {
            tool,
            quality: Some(Quality::Common),
        })
        .collect()
}

fn making<'a>(
    draft: &'a Draft,
    row: &'a [LeatherStep],
    leather: &'a [&'a Item],
    thread: Option<&'a Item>,
) -> Making<'a> {
    Making {
        draft,
        steps: row,
        leather,
        thread,
        metal: &[],
        water: false,
        finish: None,
        bench: true,
        wearer: CreatureKind::Human,
    }
}

fn skilled(percent: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(LEATHERWORK).unwrap(), percent);
    skills
}

/// Makes a checked `making` at Common.
fn made(making: &Making) -> Item {
    let product = making.check().unwrap();
    let uses = part_uses(making, product, Id::for_test(50)).unwrap();
    let history = plan_making(making, &skilled(0)).history;
    let (id, mut ids) = (Id::for_test(50), stand_ins());
    make(
        making,
        product,
        &uses,
        history,
        Quality::Common,
        making.wearer,
        id,
        None,
        &mut ids,
    )
    .unwrap()
}

#[test]
fn boots_are_cut_sewn_and_lasted() {
    let request = RollRequest {
        height: Some(Height::Knee),
        ..RollRequest::NONE
    };
    let draft = Draft::new(ItemKind::Boots, None, request);
    let hide = leather(Material::Leather, 5_000);
    let thread = thread();
    let row = steps(&[Tool::RoundKnife, Tool::Awl, Tool::Last]);
    let pieces1 = [&hide];
    let boots = making(&draft, &row, &pieces1, Some(&thread));
    let item = made(&boots);
    let Some(ItemForm::Footwear(form)) = &item.form else {
        panic!("boots")
    };
    assert_eq!((form.upper, form.height), (Material::Leather, Height::Knee));
    let uses = part_uses(&boots, boots.check().unwrap(), Id::for_test(50)).unwrap();
    assert!(uses.leather[0].grams >= item.own_weight());
    assert!(uses.thread >= LEAST_THREAD);
    assert_eq!(uses.rivets, 0);
    // No Last: refused, and no Round Knife's height kept without one.
    let row = steps(&[Tool::RoundKnife, Tool::Awl]);
    let pieces2 = [&hide];
    let refused = making(&draft, &row, &pieces2, Some(&thread)).check();
    assert_eq!(refused, Err(MakeRefused::MissingTool(Tool::Last)));
}

#[test]
fn what_goes_in_is_checked() {
    let draft = Draft::new(ItemKind::Pouch, None, RollRequest::NONE);
    let row = steps(&[Tool::RoundKnife, Tool::Awl]);
    let hide = leather(Material::Suede, 2_000);
    let other = leather(Material::Leather, 2_000);
    let thread = thread();
    let check = |leather: &[&Item], thread: Option<&Item>| {
        making(&draft, &row, leather, thread).check().map(|_| ())
    };
    assert_eq!(check(&[&hide], Some(&thread)), Ok(()));
    assert_eq!(check(&[&hide], None), Err(MakeRefused::Thread));
    assert_eq!(check(&[], Some(&thread)), Err(MakeRefused::NoLeather));
    assert_eq!(
        check(&[&thread], Some(&thread)),
        Err(MakeRefused::NotLeather(0))
    );
    assert_eq!(
        check(&[&hide, &other], Some(&thread)),
        Err(MakeRefused::MixedLeather)
    );
    assert_eq!(check(&[&hide], Some(&hide)), Err(MakeRefused::Thread));
    let scrap = leather(Material::Suede, 10);
    let pieces3 = [&scrap];
    let small = making(&draft, &row, &pieces3, Some(&thread));
    let product = small.check().unwrap();
    assert_eq!(
        part_uses(&small, product, Id::for_test(50)),
        Err(MakeRefused::TooLittle(0))
    );
}

#[test]
fn hot_water_hardens_leather_armour() {
    let draft = Draft::new(ItemKind::ArmArmour, None, RollRequest::NONE);
    let row = steps(&[Tool::RoundKnife, Tool::Awl, Tool::Last]);
    let hide = leather(Material::Leather, 10_000);
    let thread = thread();
    let pieces4 = [&hide];
    let mut moulded = making(&draft, &row, &pieces4, Some(&thread));
    moulded.water = true;
    let item = made(&moulded);
    let Some(ItemForm::Arms(form)) = &item.form else {
        panic!("arm armour")
    };
    assert_eq!(form.material, Material::HardenedLeather);
    assert_eq!(form.construction, Construction::Leather);
    // Only vegetable-tanned leather, only what is moulded, only with a Last.
    let suede = leather(Material::Suede, 10_000);
    let pieces5 = [&suede];
    let mut soft = making(&draft, &row, &pieces5, Some(&thread));
    soft.water = true;
    assert_eq!(soft.check(), Err(MakeRefused::Hardening));
    let pouch = Draft::new(ItemKind::Pouch, None, RollRequest::NONE);
    let pieces6 = [&hide];
    let mut wet = making(&pouch, &row, &pieces6, Some(&thread));
    wet.water = true;
    assert_eq!(wet.check(), Err(MakeRefused::Hardening));
    // Buff leather can't make leather arm armour at all.
    let buff = leather(Material::BuffLeather, 10_000);
    let pieces7 = [&buff];
    let wrong = making(&draft, &row, &pieces7, Some(&thread));
    let product = wrong.check().unwrap();
    assert_eq!(
        part_uses(&wrong, product, Id::for_test(50)),
        Err(MakeRefused::WrongLeather)
    );
}

#[test]
fn buckles_and_rivets_are_smiths_parts() {
    let belt = Draft::new(ItemKind::Belt, None, RollRequest::NONE);
    let row = steps(&[Tool::RoundKnife, Tool::Awl]);
    let hide = leather(Material::Leather, 2_000);
    let thread = thread();
    let buckle = part(ItemKind::Buckle, 1, 20);
    let pieces8 = [&hide];
    let unbuckled = making(&belt, &row, &pieces8, Some(&thread));
    assert_eq!(unbuckled.check(), Err(MakeRefused::Buckles));
    let metal = [&buckle];
    let buckled = Making {
        metal: &metal,
        ..unbuckled.clone()
    };
    assert!(buckled.check().is_ok());
    let draft = Draft::new(
        ItemKind::TorsoArmour,
        None,
        RollRequest {
            construction: Some(Construction::PlatesInCloth),
            ..RollRequest::NONE
        },
    );
    let row = steps(&[Tool::RoundKnife, Tool::Awl, Tool::Last]);
    let hide = leather(Material::Leather, 30_000);
    let few = part(ItemKind::Rivets, 20, 21);
    let metal = [&few];
    let pieces9 = [&hide];
    let brigandine = Making {
        metal: &metal,
        water: true,
        ..making(&draft, &row, &pieces9, Some(&thread))
    };
    let product = brigandine.check().unwrap();
    assert_eq!(
        part_uses(&brigandine, product, Id::for_test(50)),
        Err(MakeRefused::Rivets)
    );
    let many = part(ItemKind::Rivets, 1_000, 22);
    let metal = [&many];
    let riveted = Making {
        metal: &metal,
        ..brigandine.clone()
    };
    let product = riveted.check().unwrap();
    let uses = part_uses(&riveted, product, Id::for_test(50)).unwrap();
    assert!(uses.rivets > 20);
    let item = made(&riveted);
    assert_eq!(item.kind, ItemKind::TorsoArmour);
}

#[test]
fn straps_and_cords_come_by_the_batch() {
    let row = steps(&[Tool::RoundKnife]);
    let hide = leather(Material::Rawhide, 2_000);
    let strap = Draft::new(ItemKind::Strap, None, RollRequest::NONE);
    let pieces10 = [&hide];
    let straps = made(&making(&strap, &row, &pieces10, None));
    assert_eq!((straps.kind, straps.count), (ItemKind::Strap, 4));
    let cord = Draft::new(ItemKind::LeatherCord, None, RollRequest::NONE);
    let pieces11 = [&hide];
    let cords = made(&making(&cord, &row, &pieces11, None));
    assert_eq!(cords.count, 12);
    let Some(ItemForm::Lace(form)) = cords.form else {
        panic!("a lace")
    };
    assert_eq!(form.leather, Material::Rawhide);
    // Cut, never sewn.
    let thread = thread();
    let pieces12 = [&hide];
    let sewn = making(&strap, &row, &pieces12, Some(&thread));
    assert_eq!(sewn.check(), Err(MakeRefused::Thread));
}

#[test]
fn chance_and_quality_follow_skill_and_bench() {
    let draft = Draft::new(ItemKind::Pouch, None, RollRequest::NONE);
    let row = steps(&[Tool::RoundKnife, Tool::Awl, Tool::Stamps]);
    let hide = leather(Material::Leather, 2_000);
    let thread = thread();
    let pieces13 = [&hide];
    let pouch = making(&draft, &row, &pieces13, Some(&thread));
    let planned = plan_making(&pouch, &skilled(0));
    assert!(planned.chance < CERTAIN, "three steps beyond no skill");
    let planned = plan_making(&pouch, &skilled(100));
    assert!(planned.chance >= CERTAIN);
    assert_eq!(planned.history.steps, 3);
    assert!(planned.quality >= Quality::Common);
    // A finish of oil needs the Stamps; water isn't one.
    let oiled = Making {
        finish: Some(Quench::Water),
        ..pouch.clone()
    };
    assert_eq!(oiled.check(), Err(MakeRefused::Finish));
    let row = steps(&[Tool::RoundKnife, Tool::Awl]);
    let unstamped = Making {
        steps: &row,
        finish: Some(Quench::Oil),
        ..pouch.clone()
    };
    assert_eq!(unstamped.check(), Err(MakeRefused::Finish));
    assert_eq!(
        chance_steps(&Making {
            finish: Some(Quench::Oil),
            ..pouch.clone()
        }),
        4
    );
}

#[test]
fn only_waterskins_are_leather_vessels() {
    use crate::vessel::VesselKind;
    let row = steps(&[Tool::RoundKnife, Tool::Awl]);
    let hide = leather(Material::Leather, 3_000);
    let thread = thread();
    let skin = Draft::new(ItemKind::Vessel, None, RollRequest::NONE);
    let pieces14 = [&hide];
    let item = made(&making(&skin, &row, &pieces14, Some(&thread)));
    let Some(ItemForm::Vessel(form)) = &item.form else {
        panic!("a vessel")
    };
    assert_eq!(form.vessel, VesselKind::Waterskin);
    let cup = RollRequest {
        vessel: Some(VesselKind::Cup),
        ..RollRequest::NONE
    };
    let cup = Draft::new(ItemKind::Vessel, None, cup);
    let pieces15 = [&hide];
    let refused = making(&cup, &row, &pieces15, Some(&thread)).check();
    assert_eq!(refused, Err(MakeRefused::DraftUnfit));
}

#[test]
fn snares_and_tripwires_are_cut_from_leather() {
    use crate::trap::{Device, TrapPiece, TriggerItem};
    let row = steps(&[Tool::RoundKnife]);
    let hide = leather(Material::Leather, 3_000);
    let pieces = [&hide];
    let piece_of = |item: &Item| match &item.form {
        Some(ItemForm::Trap(trap)) => Some(trap.piece),
        _ => None,
    };
    let snare = Draft::new(ItemKind::Trap, None, RollRequest::NONE);
    let item = made(&making(&snare, &row, &pieces, None));
    assert_eq!(piece_of(&item), Some(TrapPiece::Device(Device::Snare)));
    let wire = Draft::new(ItemKind::TrapTrigger, None, RollRequest::NONE);
    let item = made(&making(&wire, &row, &pieces, None));
    let tripwire = TrapPiece::Trigger(TriggerItem::Tripwire);
    assert_eq!(piece_of(&item), Some(tripwire));
    // A jaw trap is a smith's.
    let jaws = RollRequest {
        trap: Some(TrapPiece::Device(Device::JawTrap)),
        ..RollRequest::NONE
    };
    let jaws = Draft::new(ItemKind::Trap, None, jaws);
    let refused = making(&jaws, &row, &pieces, None).check();
    assert_eq!(refused, Err(MakeRefused::DraftUnfit));
}

#[test]
fn leather_is_weighed_for_the_size_of_who_wears_it() {
    let draft = Draft::new(ItemKind::Boots, None, RollRequest::NONE);
    let hide = leather(Material::Leather, 20_000);
    let thread = thread();
    let row = steps(&[Tool::RoundKnife, Tool::Awl, Tool::Last]);
    let pieces = [&hide];
    let kept = |wearer| {
        let boots = Making {
            wearer,
            ..making(&draft, &row, &pieces, Some(&thread))
        };
        let uses = part_uses(&boots, boots.check().unwrap(), Id::for_test(50)).unwrap();
        let item = made(&boots);
        assert_eq!(uses.leather[0].grams, item.own_weight(), "{wearer:?}");
        item.own_weight()
    };
    let human = kept(CreatureKind::Human);
    assert!(kept(CreatureKind::Minotaur) > human);
    assert!(kept(CreatureKind::Halfling) < human);
}

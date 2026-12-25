use super::*;
use crate::creature::CreatureKind;
use crate::durability::{Condition, FULL};
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Field, ItemForm, Limits, RollRequest};
use crate::material::Material;
use crate::stock::{Stock, StockForm, new_item};

const HAMMER: ItemKind = ItemKind::Hammer;
const TONGS: ItemKind = ItemKind::Knife;

fn history(steps: &[(ItemKind, u32, Quality)]) -> WorkHistory {
    let mut history = WorkHistory::default();
    for &(tool, root, quality) in steps {
        history.add_step(tool, root, Some(quality));
    }
    history
}

#[test]
fn chance_halves_past_the_steps_allowed() {
    assert_eq!(chance(0, 1, 0), CERTAIN);
    assert_eq!(chance(0, 2, 0), CERTAIN / 2);
    assert_eq!(chance(100, 10, 0), 2 * CERTAIN);
    assert_eq!(chance(100, 11, 1), CERTAIN / 2);
    assert_eq!(skill_steps(10, &[4, 4]), 4);
    assert_eq!(skill_steps(3, &[]), 0);
}

#[test]
fn history_keeps_each_tools_lowest_root() {
    let mut a = history(&[(HAMMER, 3, Quality::Common), (HAMMER, 4, Quality::Rare)]);
    assert_eq!(a.steps, 2);
    assert_eq!(a.roots, vec![(HAMMER, 3)]);
    assert_eq!(a.tool_tenths, 2);
    a.merge(&history(&[
        (HAMMER, 1, Quality::Poor),
        (TONGS, 4, Quality::Common),
    ]));
    assert_eq!(a.steps, 4);
    assert_eq!(a.roots, vec![(HAMMER, 1), (TONGS, 4)]);
    assert_eq!(a.tool_tenths, 1);
}

#[test]
fn quality_from_steps_tools_and_bench() {
    // 6 steps at a root of 3 is 1.8 steps, an Uncommon tool once 0.1 more.
    let mut steps = vec![(HAMMER, 3, Quality::Common); 5];
    steps.push((HAMMER, 3, Quality::Uncommon));
    let worked = history(&steps);
    assert_eq!(
        least_quality(Quality::Common, CERTAIN, &worked, false),
        Quality::Uncommon
    );
    // × 110% at a bench: 2.09 steps.
    assert_eq!(
        least_quality(Quality::Common, CERTAIN, &worked, true),
        Quality::Rare
    );
    // Not certain: no steps up.
    assert_eq!(
        least_quality(Quality::Common, CERTAIN - 1, &worked, true),
        Quality::Common
    );
    // Poor tools count whatever the chance: ten steps a tenth down each.
    let poor = history(&[(HAMMER, 0, Quality::Poor); 10]);
    assert_eq!(
        least_quality(Quality::Rare, 0, &poor, false),
        Quality::Uncommon
    );
    // Never past Legendary.
    let master = history(&[(HAMMER, 4, Quality::Legendary); 30]);
    assert_eq!(
        least_quality(Quality::Epic, CERTAIN, &master, true),
        Quality::Legendary
    );
}

#[test]
fn plan_adds_this_process_to_the_history() {
    let before = history(&[(HAMMER, 4, Quality::Common); 2]);
    let steps = [StepUse {
        tool: TONGS,
        root: 4,
        quality: Some(Quality::Common),
    }; 3];
    // Three steps at 0% halve twice; the history counts all five.
    let planned = plan(Quality::Common, &before, &steps, 0, 0, false);
    assert_eq!(planned.chance, CERTAIN / 4);
    assert_eq!(planned.history.steps, 5);
    assert_eq!(planned.quality, Quality::Common);
    assert_eq!(outcome(&planned, CERTAIN / 4, LUCKY_ONCE), None);
    assert_eq!(outcome(&planned, 0, 0), Some(Quality::Rare));
    assert_eq!(outcome(&planned, 0, LUCKY_ONCE), Some(Quality::Common));
    // At 25% the three are allowed: certain, so 5 steps × 4 ÷ 10 = 2 up.
    let skilled = plan(Quality::Common, &before, &steps, 25, 0, false);
    assert_eq!(skilled.quality, Quality::Rare);
}

fn ingot(grams: u32, quality: Quality) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material: Material::Iron,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, quality, Id::for_test(1), None)
}

#[test]
fn materials_by_grams_and_waste() {
    let used = MaterialUse {
        grams: 1000,
        waste_percent: 15,
    };
    assert_eq!(used.taken(), 1150);
    let mut piece = ingot(2000, Quality::Common);
    let Some(Taken::Cut(cut)) = take_material(&mut piece, used, Id::for_test(2)) else {
        panic!("a piece cut off");
    };
    assert_eq!(cut.stock().unwrap().grams, 1150);
    assert_eq!(piece.stock().unwrap().grams, 850);
    assert_eq!(take_material(&mut piece, used, Id::for_test(3)), None);
    let mut exact = ingot(1150, Quality::Common);
    assert_eq!(
        take_material(&mut exact, used, Id::for_test(4)),
        Some(Taken::Whole)
    );
    let mixed = [ingot(10, Quality::Rare), ingot(10, Quality::Uncommon)];
    assert_eq!(least_material_quality(&mixed), Quality::Uncommon);
    assert_eq!(least_material_quality(&[]), Quality::Common);
}

const TABLE: OptionTable = OptionTable(&[
    Decides {
        tool: HAMMER,
        field: Field::Limits,
        kinds: &[ItemKind::Longsword],
    },
    Decides {
        tool: TONGS,
        field: Field::Material,
        kinds: &[],
    },
    Decides {
        tool: HAMMER,
        field: Field::Material,
        kinds: &[],
    },
]);

#[test]
fn tools_decide_options_and_the_rest_are_rolled() {
    assert_eq!(
        TABLE.tool_for(ItemKind::Longsword, Field::Material),
        Some(TONGS)
    );
    assert_eq!(TABLE.tool_for(ItemKind::Dagger, Field::Limits), None);
    assert_eq!(
        TABLE.decided_by(ItemKind::Longsword, HAMMER),
        vec![Field::Limits]
    );
    let asked = RollRequest {
        material: Some(Material::Steel),
        limits: Some(Limits::NONE),
        ..RollRequest::NONE
    };
    let kept = TABLE.kept(ItemKind::Longsword, asked, &[TONGS]);
    assert_eq!(kept.material, Some(Material::Steel));
    assert_eq!(kept.limits, None);
}

#[test]
fn drafts_beyond_skill_lose_chance() {
    let draft = Draft {
        kind: ItemKind::Longsword,
        size: None,
        request: RollRequest {
            material: Some(Material::Steel),
            ..RollRequest::NONE
        },
    };
    assert_eq!(draft.asked(), vec![Field::Material]);
    assert_eq!(draft.steps(&TABLE), 2);
    assert!(draft.beyond_skill(&TABLE, 0));
    assert!(!draft.beyond_skill(&TABLE, 4));
    let plain = Draft {
        request: RollRequest::NONE,
        ..draft
    };
    assert!(!plain.beyond_skill(&TABLE, 0));
}

fn blank(becomes: ItemKind) -> Item {
    let form = WorkForm {
        becomes,
        ..dev_work_piece(Some(Material::Iron)).unwrap()
    };
    new_work_piece(form, Quality::Rare, Id::for_test(7), None)
}

fn finished(piece: &Item, draft: &Draft, id: u128) -> Result<Item, FinishRefused> {
    let mut n = 1000;
    let mut new_id = || {
        n += 1;
        Id::for_test(n)
    };
    let (quality, wearer) = (Quality::Rare, CreatureKind::Human);
    finish(
        piece,
        draft,
        quality,
        wearer,
        Id::for_test(id),
        None,
        &mut new_id,
    )
}

#[test]
fn finishing_makes_the_draft_from_the_work_piece() {
    let draft = Draft {
        kind: ItemKind::Longsword,
        size: None,
        request: RollRequest::NONE,
    };
    let piece = blank(ItemKind::Longsword);
    assert_eq!(piece.work().unwrap().name(), "Iron Longsword Blank");
    let sword = finished(&piece, &draft, 8).unwrap();
    assert_eq!(sword.kind, ItemKind::Longsword);
    assert_eq!(sword.quality, Some(Quality::Rare));
    assert!(!sword.made.magical);
    let Some(ItemForm::Blade(blade)) = &sword.form else {
        panic!("a blade");
    };
    assert_eq!(blade.blade_metal, Material::Iron);
    // The same work piece always rolls the same.
    assert_eq!(finished(&piece, &draft, 8).unwrap().form, sword.form);
    let dagger = blank(ItemKind::Dagger);
    assert_eq!(finished(&dagger, &draft, 9), Err(FinishRefused::OtherKind));
    // A metal blades can't be made of: too soft to hold an edge.
    let steel = WorkForm {
        material: Material::Tin,
        ..piece.work().unwrap().clone()
    };
    let steel = new_work_piece(steel, Quality::Rare, Id::for_test(10), None);
    let refused = FinishRefused::Request(crate::item_form::Refused(Field::Material));
    assert_eq!(finished(&steel, &draft, 9), Err(refused));
    let stock = ingot(10, Quality::Common);
    assert_eq!(
        finished(&stock, &draft, 9),
        Err(FinishRefused::NotWorkPiece)
    );
}

#[test]
fn give_item_makes_a_blank() {
    assert!(dev_work_piece(Some(Material::Oak)).is_err());
    let piece = blank(ItemKind::Longsword);
    assert_eq!(piece.own_weight(), 1500);
    assert_eq!(piece.shape(), ItemKind::Longsword.def().shape);
}

#[test]
fn a_draft_asks_only_for_what_its_kind_takes() {
    let request = RollRequest {
        material: Some(Material::Iron),
        settings: Some(2),
        ..RollRequest::default()
    };
    let draft = Draft::new(ItemKind::Longsword, None, request);
    assert_eq!(draft.asked(), vec![Field::Material]);
    assert!(draft.fits());
    let unfitting = Draft { request, ..draft };
    assert!(!unfitting.fits());
}

/// A stack is judged by its top, which is what is used.
#[test]
fn a_worn_top_lowers_its_stacks_quality_as_a_material() {
    let mut stack = Item::new(Id::for_test(1), ItemKind::AnimalPart);
    stack.quality = Some(Quality::Rare);
    assert_eq!(least_material_quality([&stack]), Quality::Rare);
    let mut worn = Item::new(Id::for_test(2), ItemKind::AnimalPart);
    worn.quality = Some(Quality::Rare);
    worn.condition = Condition::new(2_000, FULL);
    let worse = worn.material_quality().unwrap();
    assert!(worse < Quality::Rare, "{worse:?}");
    stack.above.push(worn);
    assert_eq!(least_material_quality([&stack]), worse);
}

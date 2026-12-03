//! An order checked against what is carried and the workshop, how long a
//! run takes, and the sub-skills learned by carrying tools (woodwork plan
//! PR 3).

use super::*;
use crate::cask::Toast;
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::woodcutting::new_log;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn tool(n: u128, kind: ItemKind, quality: Quality) -> Item {
    new_tool(Id::for_test(n), kind, quality)
}

fn billet(n: u128) -> Item {
    let cut = WoodCut {
        blank: Blank::Billet,
        green_day: None,
    };
    new_wood_piece(
        Material::Oak,
        cut,
        1500,
        Quality::Common,
        Id::for_test(n),
        None,
    )
}

fn saw_log(input: u128) -> WoodworkOrder {
    WoodworkOrder {
        steps: vec![Tool::Saw],
        work: Work::Process {
            input: Id::for_test(input),
            rive_into: Blank::Stave,
        },
        bench: None,
        count: 1,
    }
}

fn bowl(part: u128) -> WoodworkOrder {
    WoodworkOrder {
        steps: vec![Tool::Lathe],
        work: Work::Make {
            draft: Draft::new(ItemKind::Bowl, None, RollRequest::NONE),
            parts: vec![Id::for_test(part)],
            metal: Vec::new(),
            finish: None,
            toast: Toast::Untoasted,
        },
        bench: None,
        count: 1,
    }
}

#[test]
fn a_carried_saw_saws_a_log_lying_in_reach() {
    // Logs are heavy: one lying in reach.
    let log = [new_log(Material::Oak, Id::for_test(1), None)];
    let carried = carrying(vec![tool(2, ItemKind::Saw, Quality::Uncommon)]);
    let skills = Skills::default();
    let by_log = Workshop {
        lying: &log,
        ..Workshop::default()
    };
    let checked = carried.check_woodwork(&saw_log(1), &by_log, &skills);
    let Ok(WoodChecked::Process(checked)) = checked else {
        panic!("{checked:?}");
    };
    assert_eq!(checked.processing, Processing::Saw);
    assert_eq!(checked.step.quality, Some(Quality::Uncommon));
    // Neither carried nor lying in reach: refused.
    let refused = carried.check_woodwork(&saw_log(1), &Workshop::default(), &skills);
    assert_eq!(refused.err(), Some(WoodRefused::NotCarried));
}

#[test]
fn tools_come_from_the_bench_then_carried_then_a_town() {
    let carried = carrying(vec![tool(1, ItemKind::Saw, Quality::Poor)]);
    let bench = [tool(2, ItemKind::Saw, Quality::Rare)];
    let at_bench = Workshop {
        bench: Some(&bench),
        ..Workshop::default()
    };
    let (step, from) = carried.woodwork_tool(Tool::Saw, &at_bench).unwrap();
    assert_eq!((step.quality, from), (Some(Quality::Rare), ToolFrom::Bench));
    let (step, from) = carried
        .woodwork_tool(Tool::Saw, &Workshop::default())
        .unwrap();
    assert_eq!(
        (step.quality, from),
        (Some(Quality::Poor), ToolFrom::Carried)
    );
    let town = Workshop {
        town: true,
        ..Workshop::default()
    };
    let (step, from) = carried.woodwork_tool(Tool::Chisel, &town).unwrap();
    assert_eq!(
        (step.quality, from),
        (Some(Quality::Common), ToolFrom::Workshop)
    );
    assert!(
        carried
            .woodwork_tool(Tool::Chisel, &Workshop::default())
            .is_none()
    );
}

#[test]
fn the_lathe_turns_only_at_a_workbench() {
    let carried = carrying(vec![billet(1)]);
    let skills = Skills::default();
    let away = carried.check_woodwork(&bowl(1), &Workshop::default(), &skills);
    assert_eq!(away.err(), Some(WoodRefused::NoTool(Tool::Lathe)));
    let bench: [Item; 0] = [];
    let at_bench = Workshop {
        bench: Some(&bench),
        ..Workshop::default()
    };
    let checked = carried.check_woodwork(&bowl(1), &at_bench, &skills);
    let Ok(WoodChecked::Make(checked)) = checked else {
        panic!("{checked:?}");
    };
    assert_eq!(checked.product.kind, ItemKind::Bowl);
    assert!(checked.place.workbench);
}

#[test]
fn processing_takes_one_step() {
    let log = [new_log(Material::Oak, Id::for_test(1), None)];
    let carried = carrying(vec![tool(2, ItemKind::Saw, Quality::Common)]);
    let by_log = Workshop {
        lying: &log,
        ..Workshop::default()
    };
    let mut order = saw_log(1);
    order.steps.push(Tool::Saw);
    let refused = carried.check_woodwork(&order, &by_log, &Skills::default());
    assert_eq!(refused.err(), Some(WoodRefused::Steps));
}

#[test]
fn runs_take_each_steps_time_less_skill_and_the_finish() {
    let mut skills = Skills::default();
    assert_eq!(run_seconds(&saw_log(1), &skills), 30);
    skills.set_percent(SkillId::find(SAWING).unwrap(), 100);
    assert_eq!(
        run_seconds(&saw_log(1), &skills),
        22,
        "a master saws 8 s quicker"
    );
    let mut finished = bowl(1);
    if let Work::Make { finish, .. } = &mut finished.work {
        *finish = Some(Id::for_test(3));
    }
    assert_eq!(
        run_seconds(&finished, &Skills::default()),
        30 + FINISH_SECONDS
    );
}

#[test]
fn carrying_a_tool_teaches_its_sub_skill() {
    let carried = carrying(vec![tool(1, ItemKind::Hammer, Quality::Common)]);
    let mut skills = Skills::default();
    assert!(learn_sub_skills(&carried, &mut skills));
    assert!(
        skills.knows(SkillId::find(JOINERY).unwrap()),
        "the Mallet's"
    );
    assert!(!skills.knows(SkillId::find(SAWING).unwrap()));
    assert!(!learn_sub_skills(&carried, &mut skills), "only once");
}

//! Woodwork's tools and sub-skills (woodwork plan PR 1).

use super::*;
use crate::creature::Size;
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::item_form::{Limits, give_commission};
use crate::skill::SkillId;

fn made(name: &str) -> Item {
    let mut item = Item::new(Id::for_test(1), ItemKind::CopperCoin);
    assert!(
        give_commission(&mut item, name, Size::Medium, &Limits::NONE),
        "{name}"
    );
    item
}

#[test]
fn every_tool_has_a_sub_skill_under_woodwork() {
    let woodwork = SkillId::find(WOODWORK).expect("woodwork");
    for tool in Tool::ALL {
        let skill = SkillId::find(tool.sub_skill()).unwrap_or_else(|| panic!("{}", tool.name()));
        assert_eq!(skill.parent(), Some(woodwork));
        assert_eq!(
            tool.index(),
            Tool::ALL.iter().position(|&t| t == tool).unwrap()
        );
    }
    assert_eq!(woodwork.children().len(), Tool::ALL.len());
}

#[test]
fn items_serve_as_their_tools() {
    for tool in [Tool::Saw, Tool::Froe, Tool::Drawknife, Tool::Chisel] {
        let kind = tool.item().expect("an item");
        assert_eq!(Tool::of_item(&Item::new(Id::for_test(2), kind)), Some(tool));
    }
    assert_eq!(Tool::Lathe.item(), None, "the Workbench's own");
    assert_eq!(Tool::of_item(&made("Hatchet")), Some(Tool::Axe));
    assert_eq!(Tool::of_item(&made("Dane Axe")), None, "two-handed");
    assert_eq!(Tool::of_item(&made("Mallet")), Some(Tool::Mallet));
    assert_eq!(Tool::of_item(&made("Hammer")), None);
    assert_eq!(
        Tool::of_item(&Item::new(Id::for_test(3), ItemKind::Pan)),
        None
    );
}

#[test]
fn practice_saved_on_woodwork_stays_there() {
    use crate::skill::Skills;
    let saved = r#"[("crafting/woodwork", 27000, 27000, 0, 0)]"#;
    let skills: Skills = ron::from_str(saved).expect("reads");
    let woodwork = SkillId::find(WOODWORK).expect("woodwork");
    assert_eq!(skills.practice(woodwork), 27000);
}

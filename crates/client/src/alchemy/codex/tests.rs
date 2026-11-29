use shared::alchemy::{Formula, FormulaStep};
use shared::recipe::{Craft, Entry, Own};

use super::in_codex;
use super::picture::picture_id;
use super::show::steps_words;

#[test]
fn only_written_formulas_are_in_the_codex() {
    let formula = Formula {
        source: None,
        steps: vec![FormulaStep::Crucible, FormulaStep::Pelican],
    };
    let own = Own::Alchemy {
        formula: formula.clone(),
        name: "Dust".to_owned(),
        favourite: false,
    };
    assert!(in_codex(&Entry::Own(own)));
    let learnt = Entry::Learnt {
        craft: Craft::Cooking,
        dish: "naan".to_owned(),
        scroll: true,
        favourite: false,
    };
    assert!(!in_codex(&learnt));
    assert_eq!(steps_words(&formula.steps), "Crucible, then Pelican");
}

#[test]
fn every_row_has_its_own_stand_in() {
    assert!(picture_id(0).is_stand_in());
    assert_ne!(picture_id(0), picture_id(1));
}

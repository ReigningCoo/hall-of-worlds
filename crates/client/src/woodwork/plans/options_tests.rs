//! Everything the Plans tab's extra dropdowns offer can be made, with every
//! tool, and keeps the option.

use shared::craft::first_roll;
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::Quality;
use shared::item_form::{Field, ItemOrder, try_make_item};
use shared::woodwork;

use super::{Plans, kinds};
use crate::craft_panel::field_tests::{all_offered, drafts, keeps};

const HUMAN: CreatureKind = CreatureKind::Human;

#[test]
fn every_option_plans_offer_can_be_made_of_wood() {
    let plans = Plans::default();
    let drafts = drafts(&plans.writer, &kinds());
    for (draft, field) in &drafts {
        let product = woodwork::Product::of(draft.kind).unwrap();
        let kept = woodwork::request_for(draft, product, &woodwork::Tool::ALL);
        keeps(draft, *field, &kept);
        // A trap's piece Woodwork makes is what `only` keeps to.
        let order = ItemOrder {
            request: kept,
            ..ItemOrder::plain(draft.kind, Quality::Common)
        };
        // What is left open is rolled again if it can't go with the rest, as
        // a run does.
        let made = first_roll(Id::for_test(50), |rolls| {
            try_make_item(&order, HUMAN, rolls, rolls.seed(), None, &mut stand_ins())
        });
        assert!(made.is_ok(), "{draft:?}");
    }
    all_offered(
        &drafts,
        &[Field::Trap, Field::Furniture, Field::FurnitureSize],
    );
}

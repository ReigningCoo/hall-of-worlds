//! The Designs tab's extra dropdowns beyond a garment's: a padded jack's
//! sleeves, each of which can be sewn and is kept.

use shared::craft::first_roll;
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::Quality;
use shared::item_form::{Field, ItemOrder, try_make_item};
use shared::tailoring::{Product, Tool, request_for};

use super::{Designs, kinds};
use crate::craft_panel::field_tests::{all_offered, drafts, keeps};

#[test]
fn every_sleeve_designs_offer_can_be_sewn() {
    let designs = Designs::default();
    let drafts = drafts(&designs.writer, &kinds());
    for (draft, field) in &drafts {
        let product = Product::of(draft.kind, draft.request.construction).unwrap();
        let kept = request_for(draft, &product, &Tool::ALL);
        keeps(draft, *field, &kept);
        let order = ItemOrder {
            request: kept,
            ..ItemOrder::plain(draft.kind, Quality::Common)
        };
        let made = first_roll(Id::for_test(50), |rolls| {
            let new_id = &mut stand_ins();
            try_make_item(
                &order,
                CreatureKind::Human,
                rolls,
                rolls.seed(),
                None,
                new_id,
            )
        });
        assert!(made.is_ok(), "{draft:?}");
    }
    all_offered(&drafts, &[Field::Sleeves]);
}

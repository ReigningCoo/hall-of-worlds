//! A run takes the Dye its bath needs, and no more.

use super::order_tests::{carrying, linen_thread, tunic, wool_cloth};
use super::tests::dye_bottle;
use super::*;
use crate::herb::Rgb;
use crate::id::Id;
use crate::item::Item;
use crate::skill::Skills;

#[test]
fn however_many_bottles_are_named_the_bath_takes_what_it_needs() {
    let mut items = vec![wool_cloth(), linen_thread()];
    items.extend((10..30).map(|id| dye_bottle(id, Rgb(20, 20, 160), true)));
    let carried = carrying(items);
    let dyes: Vec<(Id, u32)> = (carried.items.iter())
        .map(|placed| &placed.item)
        .filter(|item| dye_in(item).is_some())
        .map(|item| (item.id, Item::count(item)))
        .collect();
    let shop = Tailorshop {
        town: true,
        heat: true,
        ..Tailorshop::default()
    };
    let checked = |dyes| carried.check_tailoring(&tunic(dyes), &shop, &Skills::default());
    let Ok(TailorChecked::Make(made)) = checked(dyes.clone()) else {
        panic!("made with {dyes:?}");
    };
    let bottles = made.uses.dye_ml.div_ceil(BOTTLE_ML);
    let taken: u32 = made.dye_stacks.iter().map(|&(_, count)| count).sum();
    assert_eq!((taken, made.dyes.len()), (bottles, bottles as usize));
    assert!(bottles < 20, "some are left: {bottles}");
    // The next run's order may name more than are left by then.
    let more = dyes.iter().map(|&(id, count)| (id, count + 5)).collect();
    assert!(checked(more).is_ok());
}

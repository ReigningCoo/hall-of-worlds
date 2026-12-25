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

#[test]
fn a_stack_of_dye_counts_each_bottle_once() {
    let mut blue = dye_bottle(10, Rgb(0, 0, 200), true);
    blue.count = 6;
    let mut red = dye_bottle(11, Rgb(200, 0, 0), true);
    red.count = 2;
    let carried = carrying(vec![blue, red]);
    let (one, two) = (Id::for_test(10), Id::for_test(11));
    let (bottles, taken) = carried.tailor_bottles(&[(one, 6), (two, 2)]).unwrap();
    assert_eq!(taken, [(one, 6), (two, 2)]);
    let poured: Vec<&Item> = bottles.iter().collect();
    let (mixed, ml) = bath(&poured).unwrap();
    assert_eq!(ml, 8 * BOTTLE_ML);
    // Blended six parts to two.
    let (blue, red) = (dye_in(poured[0]).unwrap().0, dye_in(poured[7]).unwrap().0);
    let expected = blue.blend(6 * BOTTLE_ML, red, 2 * BOTTLE_ML);
    let off = |a: u8, b: u8| a.abs_diff(b);
    let (Rgb(r, g, b), Rgb(er, eg, eb)) = (mixed.colour, expected.colour);
    assert!(
        off(r, er) < 9 && off(g, eg) < 9 && off(b, eb) < 9,
        "{mixed:?} {expected:?}"
    );
}

#[test]
fn a_stack_emptied_by_an_earlier_run_is_passed_over() {
    let carried = carrying(vec![dye_bottle(11, Rgb(200, 0, 0), true)]);
    let (gone, left) = (Id::for_test(10), Id::for_test(11));
    let (bottles, taken) = carried.tailor_bottles(&[(gone, 6), (left, 2)]).unwrap();
    assert_eq!((bottles.len(), taken), (1, vec![(left, 1)]));
    // Never undyed because all of it is gone.
    let none = carried.tailor_bottles(&[(gone, 6)]);
    assert_eq!(none.err(), Some(TailorRefused::NotCarried));
    assert!(carried.tailor_bottles(&[]).is_ok());
}

#[test]
fn what_a_design_leaves_open_is_never_rolled_beyond_what_was_put_in() {
    let shop = Tailorshop {
        town: true,
        heat: true,
        ..Tailorshop::default()
    };
    for id in 100..160 {
        let mut cloth = wool_cloth();
        cloth.id = Id::for_test(id);
        let carried = carrying(vec![cloth, linen_thread()]);
        let mut order = tunic(Vec::new());
        if let TailorJob::Make { cloth, .. } = &mut order.job {
            *cloth = vec![Id::for_test(id)];
        }
        let checked = carried.check_tailoring(&order, &shop, &Skills::default());
        assert!(checked.is_ok(), "{id}: {:?}", checked.err());
    }
}

#[test]
fn a_blend_keeps_the_proportions_named() {
    let (blue, red) = (Id::for_test(10), Id::for_test(11));
    let ml = |bottles: u32| bottles * BOTTLE_ML;
    let of = |named: [u32; 2], held: [u32; 2], bottles| {
        let both = |counts: [u32; 2]| [(blue, counts[0]), (red, counts[1])];
        dye_needed::blended_for(&both(named), &both(held), ml(bottles))
    };
    // A hireling with more blue than red dyes the purple asked for.
    assert_eq!(of([2000, 2000], [5, 2], 4), [(blue, 2), (red, 2)]);
    assert_eq!(of([5, 1], [5, 1], 4), [(blue, 3), (red, 1)]);
    // One short: the other makes it up, never more than there are.
    assert_eq!(of([2000, 2000], [5, 2], 6), [(blue, 4), (red, 2)]);
    assert_eq!(of([2000, 2000], [5, 2], 9), [(blue, 5), (red, 2)]);
    // A single bottle's bath.
    assert_eq!(of([5, 1], [5, 1], 1), [(blue, 1)]);
}

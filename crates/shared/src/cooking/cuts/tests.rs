use super::*;
use crate::butchery::{ButcheredForm, Piece};
use crate::id::Id;
use crate::item::ItemKind;

/// A cut of beef weighing this much.
fn beef(id: u128, grams: u32) -> Item {
    let mut cut = Item::new(Id::for_test(id), ItemKind::Meat);
    cut.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "cattle".to_owned(),
        piece: Piece::Meat,
        name: "Beef".to_owned(),
        grams,
        coat: None,
    }));
    cut
}

fn weights(cuts: Vec<(&Item, u32)>) -> Vec<(Id, u32)> {
    (cuts.into_iter()).map(|(one, g)| (one.id, g)).collect()
}

#[test]
fn grams_come_off_the_top_piece_first() {
    let mut stack = beef(1, 1_000);
    stack.put_on(beef(2, 800));
    let (bottom, top) = (Id::for_test(1), Id::for_test(2));
    assert_eq!(weights(cuts(&stack, 0, 300)), [(top, 300)]);
    let both = [(top, 800), (bottom, 200)];
    assert_eq!(weights(cuts(&stack, 0, 1_000)), both);
    // After some is taken, the rest of the same piece, then the next.
    let after = [(top, 300), (bottom, 100)];
    assert_eq!(weights(cuts(&stack, 500, 400)), after);
    // No more than there is.
    assert_eq!(weights(cuts(&stack, 1_700, 400)), [(bottom, 100)]);
    assert!(cuts(&stack, u64::MAX, 400).is_empty());
}

#[test]
fn a_piece_cut_down_keeps_the_rest() {
    let left = cut_down(&beef(1, 32_500), 200);
    assert_eq!((left.id, left.own_weight()), (Id::for_test(1), 32_300));
    assert_eq!(left.top().butchered().unwrap().name, "Beef");
}

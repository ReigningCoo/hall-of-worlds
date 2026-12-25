use super::*;

const ITEM: Id = Id::NOBODY;

#[test]
fn an_item_is_asked_after_once_until_its_answer_is_old() {
    let mut known = KnownItems::default();
    known.want(ITEM, 0.0);
    assert_eq!(known.take_wanted().len(), 1);
    known.ask(ITEM, 0.0);
    known.want(ITEM, 5.0);
    assert!(known.take_wanted().is_empty(), "being asked");
    known.want(ITEM, 11.0);
    assert_eq!(known.take_wanted().len(), 1, "no answer: asked again");
    known.set(ITEM, KnownItem::Unknown(11.0));
    known.want(ITEM, 60.0);
    assert!(known.take_wanted().is_empty());
    known.want(ITEM, 71.0 + 1.0);
    assert_eq!(known.take_wanted().len(), 1, "a minute on: asked again");
}

#[test]
fn what_is_known_stays_on_show_while_it_is_asked_after_again() {
    let mut known = KnownItems::default();
    known.set(ITEM, KnownItem::Unknown(0.0));
    known.ask(ITEM, 61.0);
    assert_eq!(known.get(ITEM), Some(&KnownItem::Unknown(0.0)));
    known.want(ITEM, 62.0);
    assert!(known.take_wanted().is_empty(), "being asked");
    known.want(ITEM, 72.0);
    assert_eq!(known.take_wanted().len(), 1, "no answer: asked again");
    known.set(ITEM, KnownItem::Unknown(73.0));
    known.want(ITEM, 74.0);
    assert!(known.take_wanted().is_empty());
}

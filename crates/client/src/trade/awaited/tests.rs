use super::*;

fn id(n: u128) -> Id {
    Id::for_test(n)
}

#[test]
fn a_trade_closed_before_its_answer_is_not_wanted() {
    let mut awaited = Awaited::default();
    awaited.ask(id(1));
    awaited.close();
    assert!(awaited.is_called_off(id(1)));
    assert!(!awaited.opened(id(1)));
    assert!(awaited.opened(id(1)), "only the one called off");
}

#[test]
fn one_asked_for_again_or_answered_in_time_is_wanted() {
    let mut awaited = Awaited::default();
    awaited.ask(id(1));
    awaited.close();
    awaited.ask(id(1));
    assert!(awaited.opened(id(1)));
    awaited.close();
    assert_eq!(awaited, Awaited::default(), "nothing awaited to call off");
}

#[test]
fn a_trade_the_other_side_opens_is_wanted() {
    let mut awaited = Awaited::default();
    assert!(awaited.opened(id(2)));
    awaited.ask(id(1));
    awaited.close();
    assert!(awaited.opened(id(2)), "another's than the one called off");
}

#[test]
fn a_refusal_is_told_unless_the_trade_was_called_off() {
    let mut awaited = Awaited::default();
    awaited.ask(id(1));
    assert!(awaited.refused());
    awaited.ask(id(1));
    awaited.close();
    assert!(!awaited.refused());
    assert_eq!(awaited, Awaited::default());
}

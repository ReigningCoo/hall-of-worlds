use super::*;

#[test]
fn orders_fit_up_to_the_most() {
    assert!(order_fits(MOST_ORDER_STEPS, MOST_ORDER_ITEMS));
    assert!(!order_fits(MOST_ORDER_STEPS + 1, 0));
    assert!(!order_fits(0, MOST_ORDER_ITEMS + 1));
}

#[test]
fn things_named_twice_are_found() {
    let [a, b] = [1, 2].map(Id::for_test);
    assert!(!named_twice(&[]));
    assert!(!named_twice(&[a, b]));
    assert!(named_twice(&[a, b, a]));
}

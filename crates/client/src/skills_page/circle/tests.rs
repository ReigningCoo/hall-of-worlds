use super::tenths;

#[test]
fn values_are_shown_to_a_tenth() {
    assert_eq!(tenths(2581), "25.8");
    assert_eq!(tenths(0), "0.0");
    assert_eq!(tenths(10_000), "100.0");
}

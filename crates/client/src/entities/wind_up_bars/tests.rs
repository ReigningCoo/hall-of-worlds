use super::progress;

#[test]
fn only_long_wind_ups_show_and_only_until_they_land() {
    assert_eq!(progress(0.0, 0.5, 0.2), None, "an attack is quick");
    assert_eq!(progress(0.0, 4.0, 1.0), Some(0.25));
    assert_eq!(progress(0.0, 4.0, 4.0), None);
}

use super::*;

#[test]
fn a_chance_is_never_shown_over_certain() {
    assert_eq!(chance_words(CERTAIN), "Chance 100%");
    assert_eq!(chance_words(CERTAIN * 2), "Chance 100%");
    assert_eq!(chance_words(CERTAIN / 8), "Chance 12.5%");
    assert_eq!(chance_words(0), "Chance 0%");
}

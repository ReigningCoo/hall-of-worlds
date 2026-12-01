use super::*;

#[test]
fn places_count_the_same_in_characters_and_utf16_units() {
    // "é" is one unit, the crab two (a surrogate pair).
    let text = "é🦀a";
    assert_eq!(utf16(text, 0), 0);
    assert_eq!(utf16(text, 1), 1);
    assert_eq!(utf16(text, 2), 3);
    assert_eq!(utf16(text, 3), 4);
    for place in 0..=3 {
        assert_eq!(chars_before(text, utf16(text, place) as usize), place);
    }
    // Past the end: every character.
    assert_eq!(chars_before(text, 99), 3);
}

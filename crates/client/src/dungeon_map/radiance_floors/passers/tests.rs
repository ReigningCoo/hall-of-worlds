use super::*;

/// People keep a lamp's light back, rats don't, and nothing in the air does.
#[test]
fn only_the_tall_and_standing_keep_light_back() {
    assert_eq!(keeps_back(0.9, None), 1.0);
    assert_eq!(keeps_back(0.2, None), 0.0);
    let dog = keeps_back(0.5, None);
    assert!(dog > 0.0 && dog < 1.0);
    assert_eq!(keeps_back(0.9, Some(Flight::Landed)), 1.0);
    assert_eq!(keeps_back(0.9, Some(Flight::Low)), 0.0);
    assert_eq!(keeps_back(0.9, Some(Flight::High)), 0.0);
}

/// A shadow comes and goes a step at a time, never past what is wanted.
#[test]
fn shadows_fade() {
    assert_eq!(eased(0.0, 1.0, 0.25), 0.25);
    assert_eq!(eased(0.9, 1.0, 0.25), 1.0);
    assert_eq!(eased(0.5, 0.0, 0.25), 0.25);
    assert_eq!(eased(0.1, 0.0, 0.25), 0.0);
}

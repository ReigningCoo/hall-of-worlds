use super::*;

#[test]
fn it_goes_steadily_and_settles() {
    let ease = Ease::still(1.0).towards(0.0, 10.0, 4.0);
    assert_eq!(ease.at(10.0), 1.0);
    assert_eq!(ease.at(12.0), 0.5);
    assert_eq!(ease.at(20.0), 0.0);
    assert_eq!(ease.settled(12.0), ease);
    assert!(ease.settled(14.0).stays_at(0.0));
}

#[test]
fn turning_on_the_way_never_jumps() {
    let ease = Ease::still(1.0).towards(0.0, 10.0, 4.0);
    let turned = ease.towards(0.8, 12.0, 2.0);
    assert_eq!(turned.at(12.0), ease.at(12.0));
    assert_eq!(turned.at(14.0), 0.8);
}

#[test]
fn it_goes_on_as_the_clock_starts_again() {
    let ease = Ease::still(0.0).towards(1.0, 3598.0, 4.0);
    assert_eq!(ease.at(0.0), 0.5);
    assert!(ease.settled(2.0).stays_at(1.0));
}

use super::*;

#[test]
fn a_blow_off_the_zone_lowers_defence_for_a_while() {
    let mut open = OutOfPosition::default();
    assert!(!open.is_out(0));
    open.after(false, 100);
    assert!(open.is_out(100));
    assert!(open.is_out(100 + OUT_OF_POSITION_TICKS - 1));
    assert!(!open.is_out(100 + OUT_OF_POSITION_TICKS));
    assert_eq!(
        open.guard(Guard::NONE, 120).defence,
        OUT_OF_POSITION_DEFENCE
    );
    assert_eq!(
        open.guard(Guard::NONE, 100 + OUT_OF_POSITION_TICKS),
        Guard::NONE
    );
}

#[test]
fn a_natural_blow_neither_opens_nor_closes_it() {
    let mut open = OutOfPosition::default();
    open.after(true, 100);
    assert!(!open.is_out(100));
    open.after(false, 100);
    open.after(true, 110);
    assert_eq!(open.until, 100 + OUT_OF_POSITION_TICKS);
}

#[test]
fn it_lowers_an_illusions_defence_too_and_nothing_else() {
    let guard = Guard {
        defence: 1200,
        blows_done: 900,
        blows_taken: 800,
        wind_up: 1000,
    };
    let mut open = OutOfPosition::default();
    open.after(false, 0);
    let lowered = open.guard(guard, 1);
    assert_eq!(lowered.defence, 900);
    assert_eq!((lowered.blows_done, lowered.blows_taken), (900, 800));
}

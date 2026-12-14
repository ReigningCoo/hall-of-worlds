use super::*;
use crate::trap::{Device, LINK_CELLS};

fn snare(n: u128, at: (i32, i32)) -> SetTrap {
    let at = TrapAt::Cell { x: at.0, y: at.1 };
    let piece = TrapPiece::Device(Device::Snare);
    SetTrap::own(
        Id::for_test(n),
        piece,
        at,
        Quality::Common,
        Id::for_test(99),
        1_000,
    )
}

#[test]
fn own_traps_catch_no_players_and_expire_after_two_days() {
    let trap = snare(1, (0, 0));
    assert!(!trap.catches_players());
    assert!(!trap.is_expired(1_000 + OWN_TRAP_SECONDS - 1));
    assert!(trap.is_expired(1_000 + OWN_TRAP_SECONDS));
    assert_eq!(trap.setter, Setter::Character(Id::for_test(99)));
}

#[test]
fn site_traps_never_expire() {
    let piece = TrapPiece::Device(Device::Snare);
    let at = TrapAt::Cell { x: 0, y: 0 };
    let trap = SetTrap::new(Id::for_test(1), piece, at, Quality::Common, Setter::Site);
    assert!(!trap.is_expired(u64::MAX));
}

#[test]
fn links_after_one_near_but_not_far_or_in_a_loop() {
    let mut first = snare(1, (0, 0));
    let second = snare(2, (2, 0));
    first.links.next.push(second.id);
    let all = vec![first.clone(), second.clone()];
    assert_eq!(link_after(&first, ((3, 0), Id::for_test(3)), &all), Ok(()));
    let far = i32::try_from(LINK_CELLS).unwrap() + 1;
    assert_eq!(
        link_after(&first, ((far, 0), Id::for_test(3)), &all),
        Err(LinkRefused::TooFar)
    );
    assert_eq!(
        link_after(&second, ((0, 0), first.id), &all),
        Ok(()),
        "second's own sequence doesn't hold first"
    );
    assert_eq!(
        link_after(&first, ((2, 0), second.id), &all),
        Err(LinkRefused::Loop)
    );
}

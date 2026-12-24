use super::*;

#[test]
fn the_first_roll_that_fits_is_kept_and_the_first_reason_told() {
    let start = Id::stand_in(7);
    assert_eq!(first_roll(start, Ok::<_, ()>), Ok((start, start)));
    let odd = |id: Id| match id.seed().value() % 2 {
        0 => Err(id),
        _ => Ok(()),
    };
    let found = first_roll(start, odd).unwrap().0;
    assert_eq!(odd(found), Ok(()));
    // The same however often it is asked.
    assert_eq!(first_roll(start, odd).unwrap().0, found);
    assert_eq!(first_roll(start, Err::<(), Id>), Err(start));
}

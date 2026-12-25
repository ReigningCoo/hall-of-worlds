use super::*;

#[test]
fn each_login_asked_for_opens_one_page() {
    let mut coming = ComingBack::default();
    assert!(!coming.expect("unasked"));
    coming.begin().unwrap();
    assert!(coming.expect("one"));
    assert!(!coming.expect("another"), "the same login's page again");
    // Trying again is another login.
    coming.begin().unwrap();
    assert!(coming.expect("two"));
}

#[test]
fn a_login_given_up_on_opens_nothing_and_the_next_still_does() {
    let mut coming = ComingBack::default();
    coming.begin().unwrap();
    coming.stop();
    assert!(!coming.expect("given up on"));
    coming.begin().unwrap();
    assert!(coming.expect("next"));
}

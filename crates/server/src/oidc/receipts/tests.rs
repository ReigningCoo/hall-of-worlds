use super::*;
use crate::oidc::Proved;

fn finished(state: &str) -> Finished {
    Finished {
        state: state.into(),
        provider: "fake".into(),
        link: None,
        proved: Proved::Email("a@example.com".into()),
    }
}

#[test]
fn a_receipt_is_good_once_for_the_login_it_was_given_for() {
    let mut receipts = Receipts::default();
    let now = Instant::now();
    let receipt = receipts.keep(finished("one"), now).unwrap();
    assert_eq!(receipts.take(&receipt, "one", now).unwrap().state, "one");
    assert!(receipts.take(&receipt, "one", now).is_none());
    // Brought for another login, it is used up.
    let receipt = receipts.keep(finished("one"), now).unwrap();
    assert!(receipts.take(&receipt, "two", now).is_none());
    assert!(receipts.take(&receipt, "one", now).is_none());
    assert!(receipts.take(&LoginReceipt([0; 32]), "one", now).is_none());
}

#[test]
fn a_receipt_runs_out_after_a_minute() {
    let mut receipts = Receipts::default();
    let now = Instant::now();
    let receipt = receipts.keep(finished("one"), now).unwrap();
    let nearly = now + FINISH_WITHIN - Duration::from_secs(1);
    assert!(receipts.take(&receipt, "one", nearly).is_some());
    let receipt = receipts.keep(finished("one"), now).unwrap();
    assert!(
        receipts
            .take(&receipt, "one", now + FINISH_WITHIN)
            .is_none()
    );
    // And isn't kept for nothing.
    receipts.keep(finished("one"), now).unwrap();
    receipts.keep(finished("two"), now + FINISH_WITHIN).unwrap();
    assert_eq!(receipts.0.len(), 1);
}

#[test]
fn a_login_given_up_on_has_no_receipt() {
    let mut receipts = Receipts::default();
    let now = Instant::now();
    let receipt = receipts.keep(finished("one"), now).unwrap();
    receipts.forget("one");
    assert!(receipts.take(&receipt, "one", now).is_none());
}

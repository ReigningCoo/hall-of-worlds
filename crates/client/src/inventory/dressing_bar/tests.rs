use super::DressingWait;
use crate::common::ProgressFill;

#[test]
fn only_waits_of_a_second_or_more_get_a_bar_and_changes_add_on() {
    let mut wait = DressingWait::default();
    wait.add(0.5, 10.0);
    assert_eq!(wait.bar(), None, "a quick change shows nothing");
    wait.add(0.75, 10.2);
    let both = ProgressFill::Timed {
        started: 10.0,
        ends: 11.25,
    };
    assert_eq!(wait.bar(), Some(both), "made while waiting, it adds on");
    wait.add(2.0, 20.0);
    assert_eq!(wait.bar(), Some(ProgressFill::timed(20.0, 2.0)));
}

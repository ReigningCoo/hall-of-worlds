use super::*;

const SPEED: u32 = 210;

/// Work of 20 ticks begun at tick 0.
fn working() -> TimeOwed {
    let mut owed = TimeOwed::default();
    owed.work(0, SPEED, 20 * SPEED);
    owed
}

#[test]
fn work_called_off_gives_back_all_but_the_penalty() {
    let mut owed = working();
    assert_eq!(owed.ready_at(2, SPEED), 20);
    owed.call_off(2, SPEED, 420);
    assert_eq!(owed.at(2, SPEED), -420);
    assert_eq!(owed.ready_at(2, SPEED), 4);
    // Owing less than the penalty already, nothing changes.
    let mut nearly = TimeOwed::default();
    nearly.work(0, SPEED, 500);
    nearly.call_off(2, SPEED, 420);
    assert_eq!(nearly.at(2, SPEED), -80);
}

#[test]
fn calling_off_twice_costs_once() {
    let mut owed = working();
    owed.call_off(2, SPEED, 420);
    let once = owed;
    owed.call_off(2, SPEED, 0);
    assert_eq!(owed, once);
}

#[test]
fn being_held_outlasts_the_work() {
    let mut owed = working();
    // Held for 60 ticks from tick 5, with 15 of the work to go.
    owed.hold(5, SPEED, 60);
    assert_eq!(owed.ready_at(5, SPEED), 80);
    owed.call_off(10, SPEED, 0);
    assert_eq!(owed.ready_at(10, SPEED), 65, "as long as the hold lasts");
}

#[test]
fn what_was_owed_before_the_work_stays_owed() {
    let mut owed = TimeOwed::default();
    owed.spend(0, SPEED, 10 * SPEED);
    owed.work(0, SPEED, 20 * SPEED);
    owed.call_off(0, SPEED, 0);
    assert_eq!(owed.ready_at(0, SPEED), 10);
}

#[test]
fn a_change_of_speed_counts_for_both() {
    let mut owed = working();
    owed.hold(0, SPEED, 40);
    owed.settle(10, SPEED);
    // Half as fast from here: 30 ticks of the hold take 60.
    owed.call_off(10, SPEED / 2, 0);
    assert_eq!(owed.ready_at(10, SPEED / 2), 70);
}

#[test]
fn dying_forgives_everything() {
    let mut owed = working();
    owed.hold(0, SPEED, 100);
    owed.forgive(3, SPEED);
    assert_eq!(owed.ready_at(3, SPEED), 3);
}

#[test]
fn let_go_early_only_the_rest_of_the_hold_comes_back() {
    let mut owed = TimeOwed::default();
    owed.spend(0, SPEED, 10 * SPEED);
    owed.paralyse(0, SPEED, 60);
    assert_eq!(owed.ready_at(20, SPEED), 70);
    owed.let_go(20, SPEED, (40, 40));
    assert_eq!(owed.ready_at(20, SPEED), 30, "what else was owed stays");
    // Never more than was taken for it.
    owed.let_go(20, SPEED, (500, 500));
    assert_eq!(owed.ready_at(20, SPEED), 30);
}

#[test]
fn let_go_during_work_the_work_stays_owed() {
    let mut owed = working();
    owed.paralyse(0, SPEED, 60);
    owed.let_go(0, SPEED, (60, 60));
    assert_eq!(owed.ready_at(0, SPEED), 20);
    owed.call_off(0, SPEED, 0);
    assert_eq!(owed.ready_at(0, SPEED), 0);
}

#[test]
fn let_go_after_a_change_of_speed_what_was_taken_comes_back() {
    for now in [SPEED / 2, SPEED * 2] {
        let mut owed = TimeOwed::default();
        owed.spend(0, SPEED, 100 * SPEED);
        owed.paralyse(0, SPEED, 60);
        owed.settle(20, SPEED);
        owed.let_go(20, now, (40, 40));
        // As had it held them 20 ticks: 100 + 20 owed, 20 gained since.
        assert_eq!(owed.at(20, now), -i64::from(100 * SPEED), "at {now}");
    }
}

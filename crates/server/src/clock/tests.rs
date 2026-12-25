use super::*;

#[test]
fn the_clock_runs() {
    let clock = ServerClock::new(100.0);
    let other = clock.clone();
    thread::sleep(Duration::from_millis(20));
    assert!(other.seconds() > 100.0 && other.seconds() < 110.0);
}

#[test]
fn a_paused_clock_stands_still_and_carries_on_from_there() {
    let clock = ServerClock::new(100.0);
    clock.pause();
    let stopped = clock.seconds();
    thread::sleep(Duration::from_millis(20));
    assert_eq!(clock.seconds(), stopped);
    // Twice makes no difference.
    clock.pause();
    assert_eq!(clock.seconds(), stopped);

    clock.resume();
    assert!(clock.seconds() < stopped + 10.0);
    thread::sleep(Duration::from_millis(20));
    assert!(clock.seconds() > stopped);
}

#[test]
fn it_repeats() {
    let (ran, runs) = mpsc::channel();
    let _repeating = Repeating::start("test", Duration::from_millis(5), move || {
        let _ = ran.send(());
    });
    // Waits for each run, as a busy machine may be slow to start the thread.
    for _ in 0..2 {
        runs.recv_timeout(Duration::from_secs(30))
            .expect("it runs again");
    }
}

#[test]
fn it_runs_once_more_on_stopping() {
    let (ran, runs) = mpsc::channel();
    // Too long to come round during the test, so only stopping can run it.
    let repeating = Repeating::start("test", Duration::from_secs(3600), move || {
        let _ = ran.send(());
    });
    drop(repeating);
    assert_eq!(runs.try_iter().count(), 1);
}

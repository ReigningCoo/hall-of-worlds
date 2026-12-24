//! Checking many cases on several cores at once, for a test that would otherwise still be
//! running long after every other one.

use std::panic::resume_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The most threads one test takes: the others are running beside it.
const MOST_THREADS: usize = 8;

/// What `check` gives for every case, in the cases' order. Each thread takes the next case
/// nobody has yet. One that panics fails the test, as it would without threads.
pub(in crate::item_art) fn side_by_side<T: Sync, R: Send>(
    cases: &[T],
    check: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(4, |count| count.get());
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(case) = cases.get(at) else {
                return done;
            };
            done.push((at, check(case)));
        }
    };
    let mut results = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..cores.min(MOST_THREADS))
            .map(|_| scope.spawn(work))
            .collect();
        (threads.into_iter())
            .flat_map(|thread| thread.join().unwrap_or_else(|panic| resume_unwind(panic)))
            .collect::<Vec<_>>()
    });
    results.sort_by_key(|(at, _)| *at);
    assert_eq!(results.len(), cases.len(), "every case is checked once");
    results.into_iter().map(|(_, result)| result).collect()
}

#[test]
fn every_case_is_checked_once_and_answers_in_order() {
    let cases: Vec<usize> = (0..1000).collect();
    let doubled = side_by_side(&cases, |case| case * 2);
    assert_eq!(doubled, (0..2000).step_by(2).collect::<Vec<_>>());
    assert!(side_by_side(&[], |case: &usize| *case).is_empty());
}

#[test]
#[should_panic(expected = "case 700 is wrong")]
fn one_wrong_case_fails_the_test() {
    let cases: Vec<usize> = (0..1000).collect();
    side_by_side(&cases, |&case| assert!(case != 700, "case {case} is wrong"));
}

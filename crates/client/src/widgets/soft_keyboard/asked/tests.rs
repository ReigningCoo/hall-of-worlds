use super::*;

#[test]
fn what_was_held_before_is_never_what_came_after() {
    let mut asked = Asked::nothing();
    assert!(asked.done("anything"));
    asked.ask("", "sent");
    for _ in 0..FRAMES * 2 {
        assert!(!asked.done("sent"));
    }
    assert!(asked.done(""));
    assert!(asked.done("a"));
}

#[test]
fn typing_before_it_is_seen_is_taken_in_the_end() {
    let mut asked = Asked::nothing();
    asked.ask("a", "");
    let waited = (0..FRAMES).filter(|_| !asked.done("ab")).count();
    assert_eq!(waited, usize::from(FRAMES) - 1);
    assert!(!asked.waiting());
}

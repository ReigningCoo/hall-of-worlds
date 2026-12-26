use super::*;

#[test]
fn starting_lasts_until_the_screen_has_been_drawn() {
    assert_eq!(
        next_step(LoadingStep::Starting, 0, false, 0),
        LoadingStep::Starting
    );
    assert_eq!(
        next_step(LoadingStep::Starting, FRAMES_TO_DRAW, false, 0),
        LoadingStep::Connecting
    );
    // Not while screens are still to be built.
    assert_eq!(
        next_step(LoadingStep::Starting, FRAMES_TO_DRAW, true, 0),
        LoadingStep::Starting
    );
}

#[test]
fn ready_only_once_settled_and_gone_when_the_connection_is() {
    let many = 1000;
    assert_eq!(
        next_step(LoadingStep::Connecting, many, false, FRAMES_TO_SETTLE),
        LoadingStep::Connecting
    );
    assert_eq!(
        next_step(LoadingStep::Connecting, many, false, FRAMES_TO_SETTLE + 1),
        LoadingStep::Ready
    );
    assert_eq!(
        next_step(LoadingStep::Ready, many, false, 0),
        LoadingStep::Connecting
    );
}

#[test]
fn a_refusal_is_said_on_the_bar() {
    let refused = ServerStatus::Refused("too old".into());
    let (words, _) = bar_shows(LoadingStep::Connecting, &refused);
    assert_eq!(words, "too old");
}

#[test]
fn the_screen_is_good_markup() {
    screen::LOADING.assert_good();
}

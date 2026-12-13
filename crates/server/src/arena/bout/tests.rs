use super::super::brain::Brain;
use super::super::outcome::Ended;
use super::super::scenario::named;
use super::*;

/// A short bout of goblins against a rusher: everyone set out on a field,
/// mobs thinking, the bout ending, a frame a tick.
#[test]
fn a_short_bout_runs_to_an_end() {
    let mut scene = named("goblins-and-rusher").unwrap();
    scene.seconds = 4;
    let bout = run_bout(&scene, 7, Brain::Warband.with(None)).unwrap();
    assert_eq!(bout.tested.len(), 3);
    assert!(bout.field.side >= super::super::field::ENOUGH);
    let first = &bout.frames[0];
    assert_eq!(first.mobs.len(), 3);
    assert!(first.bots[0].on.is_some(), "the rusher isn't on the field");
    assert!(bout.frames.len() >= 2);
    assert!(bout.frames.len() <= 4 * 20 + 1);
    if bout.ended == Ended::Timeout {
        assert_eq!(bout.frames.len(), 4 * 20 + 1);
    }
    let ticks: Vec<u64> = bout.frames.iter().map(|frame| frame.tick).collect();
    assert!(
        ticks.windows(2).all(|pair| pair[1] == pair[0] + 1),
        "{ticks:?}"
    );
}

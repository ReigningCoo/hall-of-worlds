use shared::bonus::{Effect, EndsOn};
use shared::sheet::Sheet;

use super::*;

const SPEED: u32 = 210;

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<CharacterSheet>()
        .insert_resource(PlayerSpeed(SPEED))
        .add_message::<FromServer>()
        .add_message::<SpentEnergy>()
        .add_systems(Update, spend_holds);
    app
}

fn gaze(start: u64, end: u64) -> Effect {
    Effect {
        source: Source::Gazed,
        bonuses: Vec::new(),
        start,
        end: Some(end),
        ends_on: EndsOn::NOTHING,
    }
}

/// The ticks spent once the server has said `effects` lie on the player at
/// `tick`.
fn ticks_spent(app: &mut App, effects: Vec<Effect>, tick: u64) -> u32 {
    let mut sheet = Sheet::default();
    sheet.effects.0 = effects;
    app.world_mut().resource_mut::<CharacterSheet>().0 = sheet;
    let clock = ServerMessage::Clock { tick };
    app.world_mut().write_message(FromServer(clock));
    app.update();
    let mut spent = app.world_mut().resource_mut::<Messages<SpentEnergy>>();
    spent.drain().map(|SpentEnergy(cost)| cost / SPEED).sum()
}

#[test]
fn a_gaze_holds_as_long_as_it_lasts_once() {
    let mut app = app();
    assert_eq!(ticks_spent(&mut app, vec![gaze(100, 160)], 100), 60);
    assert_eq!(ticks_spent(&mut app, vec![gaze(100, 160)], 110), 0);
    // Longer than it was: only as much longer.
    assert_eq!(ticks_spent(&mut app, vec![gaze(120, 180)], 120), 20);
    assert_eq!(ticks_spent(&mut app, Vec::new(), 180), 0);
}

#[test]
fn a_welcome_owes_what_is_left() {
    let mut app = app();
    assert_eq!(ticks_spent(&mut app, vec![gaze(100, 160)], 100), 60);
    let welcome = crate::connection::welcome_for_test();
    app.world_mut().write_message(FromServer(welcome));
    assert_eq!(ticks_spent(&mut app, vec![gaze(100, 160)], 150), 10);
}

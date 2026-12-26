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
        .add_message::<WorkEnergy>()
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
    let spent: u32 = spent.drain().map(|SpentEnergy(cost)| cost / SPEED).sum();
    // A paralysis is said apart; what else was is left for `ticks_back`.
    let mut work = app.world_mut().resource_mut::<Messages<WorkEnergy>>();
    let said: Vec<WorkEnergy> = work.drain().collect();
    let mut paralysed = 0;
    for work in said {
        match work {
            WorkEnergy::Paralysed { ticks } => paralysed += ticks as u32,
            other => {
                app.world_mut().write_message(other);
            }
        }
    }
    spent + paralysed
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

/// The ticks given back since last asked.
fn ticks_back(app: &mut App) -> u64 {
    let mut work = app.world_mut().resource_mut::<Messages<WorkEnergy>>();
    work.drain()
        .map(|work| match work {
            WorkEnergy::LetGo { sooner, .. } => sooner,
            _ => 0,
        })
        .sum()
}

#[test]
fn a_paralysis_cut_short_gives_back_the_rest() {
    let mut app = app();
    let paralysis = |end| Effect {
        source: Source::Spell(PARALYSED),
        ..gaze(100, end)
    };
    assert_eq!(ticks_spent(&mut app, vec![paralysis(220)], 100), 120);
    assert_eq!(ticks_back(&mut app), 0);
    // A Void takes 60 off, then a dispel the rest.
    assert_eq!(ticks_spent(&mut app, vec![paralysis(160)], 110), 0);
    assert_eq!(ticks_back(&mut app), 60);
    assert_eq!(ticks_spent(&mut app, Vec::new(), 120), 0);
    assert_eq!(ticks_back(&mut app), 40);
    // One that runs its time gives nothing back.
    assert_eq!(ticks_spent(&mut app, vec![paralysis(160)], 130), 30);
    assert_eq!(ticks_spent(&mut app, Vec::new(), 160), 0);
    assert_eq!(ticks_back(&mut app), 0);
}

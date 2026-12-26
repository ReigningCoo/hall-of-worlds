use super::*;

const SPEED: u32 = 210;

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(PlayerSpeed(SPEED))
        .init_resource::<PlayerEnergy>()
        .init_resource::<TimeFree>()
        .add_message::<FromServer>()
        .add_message::<WorkEnergy>()
        .add_message::<SpentEnergy>()
        .add_systems(Update, keep_energy);
    app
}

/// How many ticks the player still has to wait.
fn waits(app: &mut App) -> u64 {
    app.update();
    let energy = app.world().resource::<PlayerEnergy>();
    energy.energy.ready_at(0, SPEED)
}

#[test]
fn work_called_off_lets_the_player_walk_at_once() {
    let mut app = app();
    app.world_mut()
        .write_message(WorkEnergy::Begun(200 * SPEED));
    assert_eq!(waits(&mut app), 200);
    assert_eq!(app.world().resource::<TimeFree>().0, 10.0);
    let off = WorkEnergy::CalledOff { penalty: SPEED };
    app.world_mut().write_message(off);
    assert_eq!(waits(&mut app), 1);
    assert!(app.world().resource::<TimeFree>().0 < 0.1);
    let stopped = app.world().resource::<PlayerEnergy>().stopped_for;
    assert!(stopped <= 0.05, "a journey too: {stopped}");
}

#[test]
fn a_hold_outlasts_work_called_off() {
    let mut app = app();
    app.world_mut()
        .write_message(WorkEnergy::Begun(200 * SPEED));
    app.world_mut().write_message(SpentEnergy(60 * SPEED));
    assert_eq!(waits(&mut app), 260);
    let off = WorkEnergy::CalledOff { penalty: 0 };
    app.world_mut().write_message(off);
    assert_eq!(waits(&mut app), 60);
}

#[test]
fn a_new_run_begun_as_the_last_is_called_off_is_owed() {
    let mut app = app();
    app.world_mut()
        .write_message(WorkEnergy::Begun(200 * SPEED));
    let off = WorkEnergy::CalledOff { penalty: 0 };
    app.world_mut().write_message(off);
    app.world_mut().write_message(WorkEnergy::Begun(30 * SPEED));
    assert_eq!(waits(&mut app), 30);
}

#[test]
fn dying_forgives_everything_owed() {
    let mut app = app();
    app.world_mut().write_message(SpentEnergy(60 * SPEED));
    app.world_mut()
        .write_message(WorkEnergy::Begun(200 * SPEED));
    assert_eq!(waits(&mut app), 260);
    app.world_mut().write_message(WorkEnergy::Forgiven);
    assert_eq!(waits(&mut app), 0);
}

#[test]
fn the_next_character_owes_nothing_of_the_last_ones() {
    let mut app = app();
    app.world_mut().write_message(SpentEnergy(2000 * SPEED));
    assert_eq!(waits(&mut app), 2000);
    let welcome = crate::connection::welcome_for_test();
    app.world_mut().write_message(FromServer(welcome));
    // What still holds this one is told with it.
    app.world_mut().write_message(SpentEnergy(20 * SPEED));
    assert_eq!(waits(&mut app), 20);
}

#[test]
fn let_go_early_only_the_hold_comes_back() {
    let mut app = app();
    app.world_mut().write_message(WorkEnergy::Begun(20 * SPEED));
    app.world_mut()
        .write_message(WorkEnergy::Paralysed { ticks: 60 });
    assert_eq!(waits(&mut app), 80);
    app.world_mut().write_message(WorkEnergy::LetGo {
        before: 60,
        sooner: 60,
    });
    assert_eq!(waits(&mut app), 20);
}

#[test]
fn let_go_at_another_speed_all_of_the_hold_comes_back() {
    let mut app = app();
    app.world_mut()
        .write_message(WorkEnergy::Paralysed { ticks: 60 });
    assert_eq!(waits(&mut app), 60);
    app.insert_resource(PlayerSpeed(SPEED / 2));
    assert_eq!(waits(&mut app), 60, "as much is owed");
    app.world_mut().write_message(WorkEnergy::LetGo {
        before: 60,
        sooner: 60,
    });
    assert_eq!(waits(&mut app), 0);
}

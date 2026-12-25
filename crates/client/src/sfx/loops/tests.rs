use bevy::ecs::system::RunSystemOnce;

use super::super::bank::BankEntry;
use super::*;

/// The volume and side a fire's loop starts at, `cells` east of the player.
fn started(cells: f32) -> (f32, Vec3) {
    let mut sounds = Sounds::default();
    let file = "fire.ogg".to_owned();
    sounds.files.insert_for_test(&file);
    let entry = BankEntry {
        files: vec![file],
        gain: 0.8,
        ..default()
    };
    sounds.bank.sounds.insert("fire".to_owned(), entry);
    let mut world = World::new();
    world.insert_resource(sounds);
    world.insert_resource(ChannelVolumes {
        effects: 0.5,
        ambience: 0.5,
        interface: 0.5,
    });
    world.init_resource::<ViewTurn>();
    world.init_resource::<Dice>();
    world.init_resource::<SoundLog>();
    world.spawn((Player, SmoothPosition { x: 10.0, y: 10.0 }));
    world.spawn(SoundLoop {
        key: "fire".to_owned(),
        at: Some(Vec3::new(10.0 + cells, 10.0, 0.0)),
        gain: 1.0,
    });
    world.run_system_once(start_loops).expect("it runs");
    let mut voices = world.query_filtered::<(&PlaybackSettings, &Transform), With<LoopVoice>>();
    let (settings, transform) = voices.single(&world).expect("one loop");
    assert!(settings.spatial);
    (settings.volume.to_linear(), transform.translation)
}

#[test]
fn a_loop_starts_as_loud_as_it_is_where_the_player_stands() {
    let (beside, _) = started(0.0);
    assert!((beside - 0.4).abs() < 1e-6, "{beside}");
    let (far, side) = started(15.0);
    let wanted = 0.4 * super::super::place::distance_gain(15.0);
    assert!((far - wanted).abs() < 1e-6, "{far}, not {wanted}");
    assert!((side - Vec3::X).length() < 1e-5, "to the east: {side}");
    let (out_of_reach, _) = started(100.0);
    assert_eq!(out_of_reach, 0.0);
}

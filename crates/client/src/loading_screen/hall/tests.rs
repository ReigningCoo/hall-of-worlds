use bevy::ecs::system::RunSystemOnce;

use super::*;

/// A game with only what bringing the Hall needs, past the first frames.
fn at_front() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .insert_resource(AtFront(true))
        .insert_resource(LoadingStep::Connecting);
    app.world_mut().spawn(LoadingScreen);
    app
}

fn picture_is_held(app: &App) -> bool {
    let assets = app.world().resource::<AssetServer>();
    assets.get_handle::<Image>(PICTURE).is_some()
}

#[test]
fn it_waits_for_the_first_frames() {
    let mut app = at_front();
    app.insert_resource(LoadingStep::Starting);
    app.world_mut().run_system_once(bring_hall).unwrap();
    assert!(!picture_is_held(&app));
}

#[test]
fn its_picture_is_let_go_of_on_play() {
    let mut app = at_front();
    app.world_mut().run_system_once(bring_hall).unwrap();
    assert!(picture_is_held(&app));

    app.insert_resource(AtFront(false));
    app.world_mut().run_system_once(bring_hall).unwrap();
    app.update();
    assert!(!picture_is_held(&app));
}

/// How dark the Hall still is a frame after its picture is there.
fn dark_after_a_frame(reduce_motion: bool) -> f32 {
    let mut app = at_front();
    let mut preferences = Preferences::default();
    preferences.graphics.reduce_motion = reduce_motion;
    app.insert_resource(preferences);
    app.world_mut().run_system_once(bring_hall).unwrap();

    let assets = app.world().resource::<AssetServer>().clone();
    let there = assets.add(Image::default());
    app.update();
    let mut picture = app
        .world_mut()
        .query_filtered::<&mut ImageNode, With<HallPicture>>();
    picture.single_mut(app.world_mut()).unwrap().image = there;
    app.world_mut().run_system_once(light_hall).unwrap();

    let mut dark = app
        .world_mut()
        .query_filtered::<&BackgroundColor, With<Dark>>();
    dark.single(app.world()).unwrap().0.alpha()
}

#[test]
fn it_fades_in_but_not_with_reduce_motion() {
    assert!(dark_after_a_frame(false) > 0.5);
    assert_eq!(dark_after_a_frame(true), 0.0);
}

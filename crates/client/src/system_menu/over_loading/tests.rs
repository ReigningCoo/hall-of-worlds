use bevy::ecs::system::RunSystemOnce;
use bevy::math::Affine2;
use bevy::ui::{ComputedStackIndex, UiGlobalTransform};

use super::*;
use crate::common::{CharacterSelect, LoggingIn, MakingCharacter, Session};
use crate::dom::{Solid, Template, document, test_app, test_find};
use crate::html;
use crate::loading_screen::takes_input;
use crate::system_menu::panel::spawn_main_panel;

/// A game that has lost its connection, with the gear in the corner.
fn reconnecting() -> World {
    let mut world = World::new();
    world.init_resource::<ButtonInput<KeyCode>>();
    world.init_resource::<ButtonInput<MouseButton>>();
    world.init_resource::<UiPointer>();
    world.init_resource::<FullMap>();
    world.init_resource::<TextFocus>();
    world.init_resource::<SystemMenu>();
    world.init_resource::<MakingCharacter>();
    world.init_resource::<CharacterSelect>();
    world.init_resource::<LoggingIn>();
    world.insert_resource(Session::Playing);
    world.insert_resource(LoadingStep::Connecting);
    let size = Vec2::splat(34.0);
    let node = ComputedNode {
        size,
        inverse_scale_factor: 1.0,
        ..default()
    };
    world.spawn((
        GearButton,
        Solid,
        node,
        UiGlobalTransform::from(Affine2::from_translation(size / 2.0)),
        InheritedVisibility::VISIBLE,
        ComputedStackIndex(1),
    ));
    world
}

fn press_at(world: &mut World, at: Vec2) -> SystemMenu {
    world.resource_mut::<UiPointer>().0 = Some(at);
    let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
    mouse.press(MouseButton::Left);
    world.run_system_once(open_over_loading).unwrap();
    *world.resource::<SystemMenu>()
}

fn escape(world: &mut World) -> SystemMenu {
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::Escape);
    world.run_system_once(open_over_loading).unwrap();
    let keys = world.resource::<ButtonInput<KeyCode>>();
    assert!(!keys.just_pressed(KeyCode::Escape), "nothing else gets it");
    *world.resource::<SystemMenu>()
}

#[test]
fn escape_opens_the_menu_which_then_has_the_input() {
    let mut world = reconnecting();
    assert!(world.run_system_once(takes_input).unwrap());
    let box_behind = world.spawn_empty().id();
    world.resource_mut::<TextFocus>().0 = Some(box_behind);
    assert_eq!(escape(&mut world), SystemMenu::Menu);
    assert_eq!(world.resource::<TextFocus>().0, None);
    assert!(!world.run_system_once(takes_input).unwrap());
    // Continue goes back to the screen.
    world.insert_resource(SystemMenu::Closed);
    assert!(world.run_system_once(takes_input).unwrap());
}

#[test]
fn only_a_press_on_the_gear_opens_it() {
    let mut world = reconnecting();
    let elsewhere = Vec2::splat(300.0);
    assert_eq!(press_at(&mut world, elsewhere), SystemMenu::Closed);
    assert_eq!(press_at(&mut world, Vec2::splat(10.0)), SystemMenu::Menu);
}

#[test]
fn the_full_map_behind_the_screen_closes_as_the_menu_opens() {
    let mut world = reconnecting();
    world.resource_mut::<FullMap>().open = true;
    // A press that opens nothing leaves it for coming back to.
    assert_eq!(press_at(&mut world, Vec2::splat(300.0)), SystemMenu::Closed);
    assert!(world.resource::<FullMap>().open);
    assert_eq!(escape(&mut world), SystemMenu::Menu);
    assert!(!world.resource::<FullMap>().open);
}

/// A dialog in play, as far in front as any is.
static ASKING: Template = html!(
    "over_loading.asking",
    r#"<dialog id="asking" form="test" title="In play" depth="1"><p>Well?</p></dialog>"#
);

#[test]
fn a_dialog_in_play_is_behind_the_screen_and_the_menu() {
    let mut app = test_app();
    app.world_mut().spawn(document(&ASKING));
    app.world_mut()
        .run_system_once(|mut commands: Commands| spawn_main_panel(&mut commands))
        .unwrap();
    app.insert_resource(LoadingStep::Connecting);
    let gear = app.world_mut().spawn(gear_strip()).id();
    app.world_mut().run_system_once(raise_gear).unwrap();
    app.update();
    let asking = test_find(&mut app, "test/asking");
    let menu = test_find(&mut app, "menu/layer");
    let z = |entity| app.world().get::<GlobalZIndex>(entity).unwrap().0;
    // The gear is as far in front as the loading screen.
    assert!(z(asking) < z(gear));
    assert!(z(gear) < z(menu));
}

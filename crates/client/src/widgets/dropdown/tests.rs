use bevy::prelude::*;

use super::*;

#[test]
fn typing_narrows_the_options_keeping_their_indexes() {
    let options: Vec<String> = ["Castle", "Fort", "Stone Tower"].map(String::from).into();
    assert_eq!(on_show(&options, ""), [0, 1, 2]);
    assert_eq!(on_show(&options, "T"), [0, 1, 2]);
    assert_eq!(on_show(&options, "tower"), [2]);
    assert!(on_show(&options, "cave").is_empty());
}

#[test]
fn the_rows_drawn_follow_the_highlight_and_stop_at_the_end() {
    assert_eq!(window_start(0, Some(3), 40), 0);
    assert_eq!(window_start(0, Some(ROWS), 40), 1);
    assert_eq!(window_start(10, Some(4), 40), 4);
    assert_eq!(window_start(100, None, 40), 40 - ROWS);
    assert_eq!(window_start(5, None, 3), 0);
}

#[test]
fn a_list_goes_under_its_button_or_above_if_there_is_no_room() {
    let window = Vec2::new(800.0, 600.0);
    let button = Rect::new(10.0, 100.0, 110.0, 130.0);
    assert_eq!(
        list_corner(button, 200.0, 100.0, window),
        Vec2::new(10.0, 130.0 + GAP)
    );
    let low = Rect::new(750.0, 500.0, 790.0, 530.0);
    let corner = list_corner(low, 200.0, 100.0, window);
    assert_eq!(corner, Vec2::new(700.0, 500.0 - GAP - 200.0));
}

/// What the map reads after a press while a list is open.
#[test]
fn a_press_anywhere_while_a_list_is_open_goes_no_further() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::window::PrimaryWindow;

    let mut world = World::new();
    world.init_resource::<ButtonInput<KeyCode>>();
    world.init_resource::<ButtonInput<MouseButton>>();
    world.init_resource::<bevy::input::mouse::AccumulatedMouseScroll>();
    world.init_resource::<crate::common::TouchGesture>();
    world.init_resource::<super::super::TextFocus>();
    world.init_resource::<UiScale>();
    world.init_resource::<Messages<super::super::ButtonPressed>>();
    world.init_resource::<Messages<super::super::TextEdited>>();
    world.init_resource::<Messages<DropdownChosen>>();
    world.spawn((Window::default(), PrimaryWindow));
    let of = Dropdown {
        options: vec!["One".into(), "Two".into()],
        ..default()
    };
    let laid = (
        ComputedNode::default(),
        bevy::ui::UiGlobalTransform::default(),
    );
    let dropdown = world.spawn((of, laid)).id();
    let backing = world.spawn(ListBacking).id();
    world.insert_resource(OpenList(Some(List {
        dropdown,
        backing,
        search: None,
        filter: String::new(),
        highlight: None,
        first: 0,
        dragged: 0.0,
        drawn: None,
    })));
    let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
    mouse.press(MouseButton::Left);
    world.run_system_once(run_dropdowns).unwrap();
    let mouse = world.resource::<ButtonInput<MouseButton>>();
    assert!(!mouse.just_pressed(MouseButton::Left));
    assert!(mouse.pressed(MouseButton::Left), "a drag goes on");
    assert!(world.resource::<OpenList>().0.is_some(), "still open");
}

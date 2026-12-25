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
    assert_eq!(window_start(0, Some(3), 40, ROWS), 0);
    assert_eq!(window_start(0, Some(ROWS), 40, ROWS), 1);
    assert_eq!(window_start(10, Some(4), 40, ROWS), 4);
    assert_eq!(window_start(100, None, 40, ROWS), 40 - ROWS);
    assert_eq!(window_start(100, None, 40, 7), 33);
    assert_eq!(window_start(5, None, 3, ROWS), 0);
}

#[test]
fn a_list_draws_no_more_rows_than_the_window_has_room_for() {
    let search = SEARCH_HEIGHT + GAP;
    assert_eq!(rows_that_fit(40, search, 1080.0).0, ROWS);
    // A phone on its side.
    for (count, search) in [(40, search), (40, 0.0), (ROWS, search)] {
        let (rows, height) = rows_that_fit(count, search, 360.0);
        assert!((1..ROWS).contains(&rows), "{rows} rows of {count}");
        assert!(height <= 360.0, "{height} tall with {rows} rows of {count}");
    }
    // A few need no line saying which are on show.
    let (rows, height) = rows_that_fit(3, 0.0, 360.0);
    assert!(rows >= 3);
    assert_eq!(height, 3.0 * (ROW + GAP) + 2.0 * PANEL_EDGE + GAP);
}

/// An open list of `options`, nothing typed or scrolled.
fn open_list(dropdown: Entity, backing: Entity) -> List {
    List {
        dropdown,
        backing,
        search: None,
        filter: String::new(),
        highlight: None,
        first: 0,
        rows: ROWS,
        dragged: 0.0,
        drawn: None,
    }
}

#[test]
fn a_list_is_drawn_again_when_its_options_change_places() {
    let mut dropdown = Dropdown {
        options: vec!["Ann".into(), "Bob".into()],
        ..default()
    };
    let list = open_list(Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    let before = drawn_now(&dropdown, &list);
    assert_eq!(before, drawn_now(&dropdown, &list));
    dropdown.options.swap(0, 1);
    let after = drawn_now(&dropdown, &list);
    assert_ne!(before, after);
    assert_eq!((after.rows[0].at, after.rows[0].words.as_str()), (0, "Bob"));
    dropdown.greyed = vec![true];
    assert_ne!(after, drawn_now(&dropdown, &list), "greyed since");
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

/// A world with a list of `count` options open.
fn world_with_list(count: usize) -> World {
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
        options: (0..count).map(|at| at.to_string()).collect(),
        ..default()
    };
    let laid = (
        ComputedNode::default(),
        bevy::ui::UiGlobalTransform::default(),
    );
    let dropdown = world.spawn((of, laid)).id();
    let backing = world.spawn(ListBacking).id();
    world.insert_resource(OpenList(Some(open_list(dropdown, backing))));
    world
}

#[test]
fn a_gentle_slide_on_a_trackpad_scrolls_a_row_at_a_time() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};

    let mut world = world_with_list(40);
    let mut scrolled = |unit, y| {
        world.insert_resource(AccumulatedMouseScroll {
            unit,
            delta: Vec2::new(0.0, y),
        });
        world.run_system_once(run_dropdowns).unwrap();
        world.resource::<OpenList>().0.as_ref().unwrap().first
    };
    let quarter = -DRAG_PER_ROW / 4.0;
    for expected in [0, 0, 0, 1] {
        assert_eq!(scrolled(MouseScrollUnit::Pixel, quarter), expected);
    }
    assert_eq!(scrolled(MouseScrollUnit::Line, -1.0), 2, "a notch is a row");
    assert_eq!(scrolled(MouseScrollUnit::Line, 1.0), 1);
}

/// What the map reads after a press while a list is open.
#[test]
fn a_press_anywhere_while_a_list_is_open_goes_no_further() {
    use bevy::ecs::system::RunSystemOnce;

    let mut world = world_with_list(2);
    let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
    mouse.press(MouseButton::Left);
    world.run_system_once(run_dropdowns).unwrap();
    let mouse = world.resource::<ButtonInput<MouseButton>>();
    assert!(!mouse.just_pressed(MouseButton::Left));
    assert!(mouse.pressed(MouseButton::Left), "a drag goes on");
    assert!(world.resource::<OpenList>().0.is_some(), "still open");
}

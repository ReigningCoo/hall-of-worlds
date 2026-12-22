use bevy::ecs::system::RunSystemOnce;
use shared::celestial::{Body, BodyKind, BodyNow, ColourName};

use super::*;

/// A sun right overhead: at the top of the minimap.
fn sun() -> BodyNow {
    BodyNow {
        body: Body {
            kind: BodyKind::Sun,
            colour: [1.0, 0.5, 0.2],
            colour_name: Some(ColourName::Orange),
            size: 1.0,
        },
        direction: [0.0, 1.0, 0.0],
        lit: 1.0,
        waxing: true,
        along: 0.0,
        light: [0.0; 3],
    }
}

/// Whether the sun is named with the pointer on it as it is drawn when the
/// minimap is `moved` from its corner, in this safe area.
fn named(moved: Vec2, area: SafeArea) -> bool {
    let mut world = World::new();
    world.spawn((Window::default(), PrimaryWindow));
    let room = Room::of(&Window::default(), &UiScale::default());
    let half = minimap_picture_size(&room) / 2.0;
    let middle = Vec2::new(room.width() - CORNER_GAP - half, CORNER_GAP + half);
    let circle = minimap_across(&room) / 2.0;
    let icons = super::super::sky::icons(&[sun()], middle, circle, minimap_trim(&room));
    world.insert_resource(Hit {
        at: Some(icons[0].at + moved),
        ..default()
    });
    world.insert_resource(SkyNow {
        bodies: vec![sun()],
        ..default()
    });
    world.insert_resource(State::new(GameView::WorldMap));
    world.insert_resource(area);
    world.init_resource::<FullMap>();
    world.init_resource::<CurrentDungeon>();
    world.init_resource::<UiScale>();
    world.init_resource::<HoveredInSky>();
    world.run_system_once(find_hovered_body).expect("it runs");
    world.resource::<HoveredInSky>().0.is_some()
}

#[test]
fn a_sun_is_named_where_the_safe_area_puts_it() {
    assert!(named(Vec2::ZERO, SafeArea::default()));
    let inset = SafeArea {
        top: 40.0,
        right: 60.0,
        ..default()
    };
    assert!(named(Vec2::new(-60.0, 40.0), inset));
    // Where it would be with no safe area, it is not.
    assert!(!named(Vec2::ZERO, inset));
}

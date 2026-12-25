use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::common::{FabIcon, FabItem, FabOpen, FabTarget, FabThing};
use crate::fab_menu::geometry::{RING, clamp_centre, extent, place};

/// A ring of twelve, so there is an item every way from the centre.
fn items() -> Vec<FabItem> {
    let item = |i: u16| FabItem::new(format!("i{i}"), FabIcon::Icon("x"), "x", i);
    (0..12).map(item).collect()
}

/// Lets go at `at`, for a menu opened by a press held at `point`.
fn let_go(point: Vec2, at: Vec2) -> (Outcome, Mode) {
    let mut using = Using::opened(point, false);
    using.centre = clamp_centre(point, Vec2::new(1000.0, 800.0), extent(false));
    let under = using.under(&items(), at);
    let outcome = let_go_at(&mut using, Some(&under), Some(at));
    (outcome, using.mode)
}

#[test]
fn letting_go_where_it_was_pressed_leaves_it_open_even_on_an_item() {
    // By the window's top the ring is pushed down, so its first item is here.
    let point = Vec2::new(500.0, 20.0);
    assert_eq!(let_go(point, point), (Outcome::Stay, Mode::Clicked));
    let near = point + Vec2::splat(4.0);
    assert_eq!(let_go(point, near), (Outcome::Stay, Mode::Clicked));
}

#[test]
fn sliding_to_an_item_picks_it_and_off_the_ring_closes() {
    let point = Vec2::new(500.0, 400.0);
    let (outcome, _) = let_go(point, place(point, RING, 0.0));
    assert_eq!(outcome, Outcome::Pick("i0".into()));
    let (outcome, _) = let_go(point, point + Vec2::new(400.0, 0.0));
    assert_eq!(outcome, Outcome::Close);
}

/// Holds a finger at `point`, slides it to `to` and lifts it: what is picked,
/// and whether the menu is still open. A finger that slid is nowhere once
/// lifted, as on a phone, which has no other pointer.
fn slide_and_lift(point: Vec2, to: Vec2) -> (Option<String>, bool) {
    let mut world = World::new();
    world.init_resource::<Time>();
    world.init_resource::<ButtonInput<MouseButton>>();
    world.init_resource::<ButtonInput<KeyCode>>();
    world.init_resource::<TouchGesture>();
    world.init_resource::<UiPointer>();
    world.init_resource::<UiScale>();
    world.init_resource::<Messages<FabChosen>>();
    world.insert_resource(Using::opened(point, true));
    let ground = FabTarget::new(FabThing::Ground, "Ground", point);
    world.insert_resource(FabMenu {
        open: Some(FabOpen {
            things: vec![ground],
            chosen: 0,
            fresh: false,
        }),
        items: items(),
    });
    for finger in [Some(point), Some(to), None] {
        world.resource_mut::<TouchGesture>().first_finger = finger;
        world.resource_mut::<UiPointer>().0 = finger;
        world.run_system_once(use_menu).unwrap();
    }
    let mut chosen = world.resource_mut::<Messages<FabChosen>>();
    let picked = chosen.drain().next().map(|chosen| chosen.key);
    (picked, world.resource::<FabMenu>().is_open())
}

#[test]
fn a_finger_slid_to_an_item_picks_it_when_lifted() {
    let point = Vec2::new(500.0, 400.0);
    let on_first = place(point, RING, 0.0);
    assert_eq!(slide_and_lift(point, on_first), (Some("i0".into()), false));
    let off = point + Vec2::new(400.0, 0.0);
    assert_eq!(slide_and_lift(point, off), (None, false));
    assert_eq!(slide_and_lift(point, point), (None, true));
}

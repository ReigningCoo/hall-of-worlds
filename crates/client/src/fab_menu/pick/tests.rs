use super::*;
use crate::common::{FabIcon, FabItem};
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

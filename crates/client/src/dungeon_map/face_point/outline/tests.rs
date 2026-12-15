use super::*;
use crate::common::{FabOpen, FabTarget};

fn menu_on(target: FabTarget) -> FabMenu {
    FabMenu {
        open: Some(FabOpen {
            things: vec![target],
            chosen: 0,
            fresh: false,
        }),
        items: Vec::new(),
    }
}

#[test]
fn places_are_outlined_and_creatures_are_not() {
    let mut door = FabTarget::new(FabThing::Place, "Closed door", Vec2::ZERO);
    door.cell = Some((3, 4));
    assert_eq!(cells_of(&menu_on(door)), vec![(3, 4)]);
    let mut wolf = FabTarget::new(
        FabThing::Creature(shared::id::Id::for_test(1)),
        "Wolf",
        Vec2::ZERO,
    );
    wolf.cell = Some((3, 4));
    assert!(cells_of(&menu_on(wolf)).is_empty());
    assert!(cells_of(&FabMenu::default()).is_empty());
}

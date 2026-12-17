use super::*;

#[test]
fn categories_are_a_set() {
    let mut set = FabCategories::default();
    assert!(set.is_empty());
    set.add(FabCategory::Walkable);
    set.add(FabCategory::Named);
    set.add(FabCategory::Named);
    assert!(set.has(FabCategory::Walkable) && set.has(FabCategory::Named));
    assert!(!set.has(FabCategory::Creature));
}

#[test]
fn states_grey_and_pick() {
    assert!(!FabState::Ready.is_grey());
    let far = FabState::OutOfReach("Too far".into());
    assert!(far.is_grey() && far.can_pick());
    assert_eq!(far.reason(), Some("Too far"));
    let unable = FabState::Unable("Only in the wilderness".into());
    assert!(unable.is_grey() && !unable.can_pick());
}

#[test]
fn the_target_is_the_chosen_thing() {
    let at = Vec2::new(10.0, 20.0);
    let mut menu = FabMenu::default();
    assert!(menu.target().is_none());
    menu.open = Some(FabOpen {
        things: vec![
            FabTarget::new(FabThing::Place, "Oak door", at),
            FabTarget::new(FabThing::Ground, "Floor", at),
        ],
        chosen: 1,
        fresh: true,
    });
    assert_eq!(menu.target().map(|t| t.thing), Some(FabThing::Ground));
    assert!(menu.fresh_mut().is_some());
    menu.open.as_mut().unwrap().fresh = false;
    assert!(menu.fresh_mut().is_none());
}

#[test]
fn categories_are_listed_in_order() {
    let mut set = FabCategories::default();
    set.add(FabCategory::Safety);
    set.add(FabCategory::Named);
    set.add(FabCategory::Way);
    let listed: Vec<_> = set.iter().collect();
    assert_eq!(
        listed,
        vec![FabCategory::Named, FabCategory::Way, FabCategory::Safety]
    );
    assert_eq!(ALL.len(), FabCategory::GroundItem as usize + 1);
}

#[test]
fn every_category_is_in_the_list_once() {
    let mut all = FabCategories::default();
    for category in ALL {
        assert!(!all.has(category), "{category:?} twice");
        all.add(category);
    }
    assert!(all.has(FabCategory::Item) && all.has(FabCategory::GroundItem));
}

#[test]
fn finders_leave_an_item_menu_alone() {
    let at = Vec2::new(4.0, 4.0);
    let mut target = FabTarget::new(FabThing::Item(Id::NOBODY), "Item", at);
    target.item = Some((FabItemPlace::Carried, None));
    let mut menu = FabMenu {
        open: Some(FabOpen {
            things: vec![target],
            chosen: 0,
            fresh: true,
        }),
        items: Vec::new(),
    };
    assert!(menu.fresh_mut().is_none());
    assert!(menu.fresh_item_mut().is_some());
    assert_eq!(
        menu.target().and_then(|t| t.item_place()),
        Some(FabItemPlace::Carried)
    );
    assert!(FabItemPlace::Worn.is_own() && !FabItemPlace::Ground.is_own());
}

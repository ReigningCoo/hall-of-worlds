use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::tell_broken;
use crate::inventory::Carried;
use crate::notices::Notify;

fn told(app: &mut App) -> usize {
    app.update();
    (app.world_mut().resource_mut::<Messages<Notify>>().drain()).count()
}

#[test]
fn a_worn_thing_breaking_is_told_once() {
    let mut app = App::new();
    app.init_resource::<Carried>()
        .init_resource::<crate::character::CharacterSheet>()
        .init_resource::<crate::common::Wording>()
        .add_message::<Notify>()
        .add_systems(Update, tell_broken);
    let sword = Item::new(Id::for_test(1), ItemKind::Sword);
    let mut old = Item::new(Id::for_test(2), ItemKind::Dagger);
    old.condition.now = 0;
    app.world_mut().resource_mut::<Carried>().0.worn = vec![sword, old];
    assert_eq!(told(&mut app), 0, "one put on broken isn't news");
    let carried = &mut app.world_mut().resource_mut::<Carried>().0;
    carried.worn[0].condition.now = 0;
    assert_eq!(told(&mut app), 1);
    app.world_mut().resource_mut::<Carried>().set_changed();
    assert_eq!(told(&mut app), 0);
}

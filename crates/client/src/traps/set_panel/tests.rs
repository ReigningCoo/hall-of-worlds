//! The choices made stay while what is carried and known does.

use bevy::prelude::*;
use shared::id::Id;

use super::{SetPanel, show_panel};
use crate::common::MapPosition;
use crate::dom::DomChange;
use crate::inventory::Carried;
use crate::player::Player;
use crate::traps::known::KnownTraps;

#[test]
fn choices_and_a_link_stay_chosen() {
    let mut app = App::new();
    app.init_resource::<Carried>()
        .init_resource::<KnownTraps>()
        .init_resource::<SetPanel>()
        .add_message::<DomChange>()
        .add_systems(Update, show_panel);
    app.world_mut().spawn((Player, MapPosition { x: 3, y: 4 }));
    let mut panel = app.world_mut().resource_mut::<SetPanel>();
    panel.open = true;
    panel.here = Some((5, 4));
    panel.link = Some(Id::for_test(1));
    app.update();
    let mut panel = app.world_mut().resource_mut::<SetPanel>();
    (panel.chosen, panel.after) = (4, 2);
    app.update();
    app.update();
    let panel = app.world().resource::<SetPanel>();
    assert_eq!((panel.chosen, panel.after), (4, 2));
    assert_eq!(panel.here, Some((5, 4)));
}

#[test]
fn used_from_the_bar_it_forgets_the_place_chosen_before() {
    let mut panel = SetPanel {
        open: true,
        here: Some((5, 4)),
        link: Some(Id::for_test(1)),
        ..default()
    };
    panel.toggle();
    assert!(!panel.open && panel.here.is_none() && panel.link.is_none());
    panel.toggle();
    assert!(panel.open && panel.here.is_none() && panel.link.is_none());
}

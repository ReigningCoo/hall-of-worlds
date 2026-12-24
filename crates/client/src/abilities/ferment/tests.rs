//! The choices made stay while what is carried does.

use bevy::prelude::*;

use super::Fermenting;
use super::show::show_panel;
use crate::dom::DomChange;
use crate::inventory::{Carried, GroundInReach};

#[test]
fn choices_stay_chosen() {
    let mut app = App::new();
    app.init_resource::<Carried>()
        .init_resource::<GroundInReach>()
        .init_resource::<Fermenting>()
        .add_message::<DomChange>()
        .add_systems(Update, show_panel);
    app.world_mut().resource_mut::<Fermenting>().open = true;
    app.update();
    let mut fermenting = app.world_mut().resource_mut::<Fermenting>();
    (fermenting.cask, fermenting.add, fermenting.yeast) = (1, 2, 1);
    app.update();
    app.update();
    let now = app.world().resource::<Fermenting>();
    assert_eq!((now.cask, now.add, now.yeast), (1, 2, 1));
}

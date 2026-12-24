//! The choice made stays while what is carried does.

use bevy::prelude::*;

use super::{JuiceChooser, show_requester};
use crate::dom::DomChange;
use crate::inventory::Carried;

#[test]
fn a_choice_stays_chosen() {
    let mut app = App::new();
    app.init_resource::<Carried>()
        .init_resource::<JuiceChooser>()
        .add_message::<DomChange>()
        .add_systems(Update, show_requester);
    app.world_mut().resource_mut::<JuiceChooser>().open = true;
    app.update();
    app.world_mut().resource_mut::<JuiceChooser>().chosen = 2;
    app.update();
    app.update();
    let chosen = |app: &App| app.world().resource::<JuiceChooser>().chosen;
    assert_eq!(chosen(&app), 2);
    app.world_mut().resource_mut::<JuiceChooser>().open = false;
    app.update();
    app.world_mut().resource_mut::<JuiceChooser>().open = true;
    app.update();
    assert_eq!(chosen(&app), 0, "the first when opened again");
}

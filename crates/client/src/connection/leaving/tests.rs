use super::*;

#[derive(Resource, Default, Debug, PartialEq)]
struct Kept(u32);

#[derive(Resource, Default)]
struct Panel(Option<Entity>, u32);

impl KeepsPanel for Panel {
    fn document(&self) -> Option<Entity> {
        self.0
    }
}

#[test]
fn a_resource_is_forgotten_on_its_own_event_only() {
    let mut app = App::new();
    app.insert_resource(Kept(3))
        .forget_on::<OtherCharacter, Kept>();
    app.world_mut().trigger(ConnectionGone);
    assert_eq!(*app.world().resource::<Kept>(), Kept(3));
    app.world_mut().trigger(OtherCharacter);
    assert_eq!(*app.world().resource::<Kept>(), Kept(0));
}

#[test]
fn a_panel_open_for_the_last_character_closes_as_it_is_forgotten() {
    let mut app = App::new();
    let document = app.world_mut().spawn_empty().id();
    app.insert_resource(Panel(Some(document), 3))
        .forget_panel::<Panel>();
    app.world_mut().trigger(OtherCharacter);
    app.world_mut().flush();
    assert!(app.world().get_entity(document).is_err());
    let panel = app.world().resource::<Panel>();
    assert_eq!((panel.0, panel.1), (None, 0));
}

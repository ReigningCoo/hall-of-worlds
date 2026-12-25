use super::*;
use crate::item_art::HerbLook;

#[test]
fn a_herbs_picture_is_drawn_again_for_another_table_only() {
    let mut app = App::new();
    app.init_resource::<HerbTable>()
        .init_resource::<ItemPictures>()
        .init_resource::<Assets<Image>>()
        .add_systems(Update, follow_herbs);
    app.update();
    let look = Look::Herb(HerbLook {
        herb: "sage".into(),
        variant: 0,
    });
    let first = app
        .world_mut()
        .resource_scope(|world, mut pictures: Mut<ItemPictures>| {
            pictures.picture(look.clone(), 64, &mut world.resource_mut::<Assets<Image>>())
        });
    let node = app
        .world_mut()
        .spawn((
            ItemPicture { look, pixels: 64 },
            ImageNode::new(first.clone()),
        ))
        .id();
    let shown = |app: &App| app.world().get::<ImageNode>(node).unwrap().image.clone();

    // The same herbs told again.
    let same = app.world().resource::<HerbTable>().0.clone();
    app.insert_resource(HerbTable(same));
    app.update();
    assert_eq!(shown(&app), first);

    app.insert_resource(HerbTable(Herbs::default()));
    app.update();
    assert_ne!(shown(&app), first);
}

use super::*;

/// An app with a remembered copy, its outline and one in sight.
fn app() -> (App, [Entity; 3]) {
    let mut app = App::new();
    let materials = Assets::<SurfaceMaterial>::default();
    let handle = || materials.reserve_handle();
    let (memory, outline, other) = (handle(), handle(), handle());
    app.insert_resource(TreeMaterials {
        memory: memory.clone(),
        outline: outline.clone(),
        flash: handle(),
    })
    .init_resource::<Preferences>()
    .add_systems(Update, hide_models);
    let copies = [memory, outline, other].map(|material| {
        let copy = (MeshMaterial3d(material), Visibility::default());
        app.world_mut().spawn(copy).id()
    });
    (app, copies)
}

fn set(app: &mut App, remembered: Remembered) {
    let mut preferences = app.world_mut().resource_mut::<Preferences>();
    preferences.graphics.remembered = remembered;
    app.update();
}

#[test]
fn hide_hides_remembered_models_old_and_new() {
    use Visibility::{Hidden, Inherited};
    let (mut app, copies) = app();
    let shown = |app: &App| copies.map(|copy| *app.world().get::<Visibility>(copy).unwrap());
    set(&mut app, Remembered::Show);
    assert_eq!(shown(&app), [Inherited; 3]);
    set(&mut app, Remembered::Hide);
    assert_eq!(shown(&app), [Hidden, Hidden, Inherited]);

    // One drawn after the setting was chosen.
    let memory = app.world().resource::<TreeMaterials>().memory.clone();
    let copy = (MeshMaterial3d(memory), Visibility::default());
    let new = app.world_mut().spawn(copy).id();
    app.update();
    assert_eq!(app.world().get::<Visibility>(new), Some(&Hidden));

    set(&mut app, Remembered::Dim);
    assert_eq!(shown(&app), [Inherited; 3]);
    assert_eq!(app.world().get::<Visibility>(new), Some(&Inherited));
}

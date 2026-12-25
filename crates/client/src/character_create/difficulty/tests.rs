use super::*;

#[test]
fn the_ironman_question_goes_with_the_screen() {
    let mut app = App::new();
    app.insert_resource(MakingCharacter(true))
        .add_systems(Update, close_requester);
    let requester = app
        .world_mut()
        .spawn((IronmanRequester, Visibility::Inherited))
        .id();
    let shown = |app: &App| *app.world().get::<Visibility>(requester).unwrap();
    app.update();
    assert_eq!(shown(&app), Visibility::Inherited);
    app.insert_resource(MakingCharacter(false));
    app.update();
    assert_eq!(shown(&app), Visibility::Hidden);
}

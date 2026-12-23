use super::*;

/// Made up, as every address in a test is.
const EMAIL: &str = "someone@example.com";

#[test]
fn the_corner_is_good_markup() {
    CORNER.assert_good();
}

/// The corner with an email login kept.
fn corner() -> App {
    let mut app = App::new();
    app.insert_resource(AccountEmail(Some(EMAIL.to_owned())))
        .init_resource::<ChosenServer>()
        .init_resource::<Session>()
        .init_resource::<MakingCharacter>()
        .add_systems(Update, (bind_corner, show_corner).chain());
    app.world_mut()
        .spawn((UiId::new("login", "corner"), Node::default()));
    app.update();
    app
}

fn words(app: &mut App) -> String {
    let mut words = app.world_mut().query_filtered::<&Text, With<CornerWords>>();
    words.single(app.world()).expect("the words").0.clone()
}

#[test]
fn the_email_is_written_only_while_it_is_shown() {
    let mut app = corner();
    assert_eq!(words(&mut app), format!("Logged in as {EMAIL}"));
    app.insert_resource(Session::Playing);
    app.update();
    assert_eq!(words(&mut app), "");
    app.insert_resource(MakingCharacter(true));
    app.update();
    assert!(words(&mut app).contains(EMAIL));
}

#[cfg(feature = "debug-api")]
#[test]
fn no_list_of_widgets_tells_the_email() {
    let mut app = corner();
    // Other words are told, so this would be too were it not private.
    let world = app.world_mut();
    world
        .spawn((UiId::new("login", "other"), Node::default()))
        .with_child(Text::new("Play as Guest"));
    let listed = crate::widgets::listed(world);
    assert!(listed.contains("login/corner") && listed.contains("Play as Guest"));
    assert!(!listed.contains(EMAIL) && !listed.contains("Logged in"));
}

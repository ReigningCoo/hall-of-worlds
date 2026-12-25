use super::*;

/// The page in an app, shown once, with Settings open.
fn app() -> App {
    let mut app = crate::dom::test_app();
    app.init_resource::<Preferences>()
        .init_resource::<GraphicsShown>()
        .init_resource::<GraphicsForm>()
        .init_resource::<Touches>()
        .insert_resource(DisplayInUse(DisplayChoice::default()))
        .insert_resource(SystemMenu::Settings)
        .add_systems(Update, show_graphics_page);
    app.world_mut().spawn((Window::default(), PrimaryWindow));
    app.world_mut().spawn(ResolutionDropdown(vec![None]));
    app.update();
    app
}

/// A choice of Display mode other than the one in use.
fn another() -> DisplayChoice {
    let in_use = DisplayChoice::default();
    let mode = DisplayMode::ALL
        .into_iter()
        .find(|&mode| mode != in_use.mode);
    DisplayChoice {
        mode: mode.unwrap(),
        ..in_use
    }
}

#[test]
fn a_display_mode_not_yet_applied_is_kept_when_other_settings_change() {
    let mut app = app();
    app.world_mut().resource_mut::<GraphicsForm>().0 = another();
    let mut preferences = app.world_mut().resource_mut::<Preferences>();
    preferences.graphics.vsync = !preferences.graphics.vsync;
    app.update();
    assert_eq!(app.world().resource::<GraphicsForm>().0, another());
    // The change was shown.
    let vsync = app.world().resource::<Preferences>().graphics.vsync;
    let shown = app.world().resource::<GraphicsShown>().prefs;
    assert_eq!(shown.map(|prefs| prefs.vsync), Some(vsync));
}

#[test]
fn opening_settings_drops_what_was_not_applied() {
    let mut app = app();
    app.world_mut().resource_mut::<GraphicsForm>().0 = another();
    app.insert_resource(SystemMenu::Closed);
    app.update();
    app.insert_resource(SystemMenu::Settings);
    app.update();
    let form = app.world().resource::<GraphicsForm>().0;
    assert_eq!(form, DisplayChoice::default());
}

use super::*;

/// Everything left on, by someone who may use `tools`.
fn all_on(tools: DebugTools) -> App {
    let mut app = App::new();
    app.insert_resource(tools)
        .insert_resource(GodMode(true))
        .insert_resource(Truesight(true))
        .insert_resource(DetectMonsters(true))
        .insert_resource(FreezeMobs(true))
        .insert_resource(ClickMode::Teleport)
        .add_observer(keep_what_is_allowed)
        .add_observer(all_off_at_start);
    app
}

fn on(app: &App) -> ([bool; 4], ClickMode) {
    let world = app.world();
    (
        [
            world.resource::<GodMode>().0,
            world.resource::<Truesight>().0,
            world.resource::<DetectMonsters>().0,
            world.resource::<FreezeMobs>().0,
        ],
        *world.resource::<ClickMode>(),
    )
}

#[test]
fn joining_turns_off_only_what_isnt_allowed_there() {
    let mut app = all_on(DebugTools::every());
    app.world_mut().trigger(Welcomed);
    assert_eq!(on(&app), ([true; 4], ClickMode::Teleport));

    let mut app = all_on(DebugTools::of([DebugTool::GodMode, DebugTool::DetectMobs]));
    app.world_mut().trigger(Welcomed);
    assert_eq!(on(&app), ([true, false, true, false], ClickMode::Normal));
}

#[test]
fn going_back_to_the_start_turns_everything_off() {
    let mut app = all_on(DebugTools::every());
    app.world_mut().trigger(BackAtStart);
    assert_eq!(on(&app), ([false; 4], ClickMode::Normal));
}

#[test]
fn placing_ones_own_furniture_is_not_a_debug_tool() {
    let mut app = all_on(DebugTools::default());
    app.insert_resource(ClickMode::PlaceOwn);
    app.world_mut().trigger(Welcomed);
    assert_eq!(on(&app).1, ClickMode::PlaceOwn);
}

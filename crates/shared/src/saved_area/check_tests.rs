use super::*;

/// The faults found in a one-level area with these cells and extras (RON).
fn faults(cells: &[&str], extra: &str) -> Vec<AreaError> {
    let rows: Vec<String> = cells.iter().map(|row| format!("{row:?}")).collect();
    let text = format!(
        "(kind: Castle, levels: [(bounds: (0, 0, {}, {}), cells: [{}], {extra})])",
        cells[0].chars().count(),
        cells.len(),
        rows.join(", "),
    );
    SavedArea::from_ron(&text).expect("reads").check()
}

const ROOM: [&str; 4] = ["#####", "#...#", "#,,,#", "##,##"];
const WAY_IN: &str = "entrance: Some((2, 3))";

#[test]
fn a_good_level_has_no_faults() {
    assert_eq!(faults(&ROOM, WAY_IN), Vec::new());
}

#[test]
fn a_short_row_is_found() {
    let found = faults(&["#####", "#..#", "#,,,#", "##,##"], WAY_IN);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].level, found[0].row), (Some(0), Some(2)));
    assert!(
        found[0]
            .to_string()
            .starts_with("level 0, row 2, column 5:"),
        "{}",
        found[0]
    );
}

#[test]
fn an_unknown_letter_is_found_where_it_is() {
    let found = faults(&["#####", "#.?.#", "#,,,#", "##,##"], WAY_IN);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].row, found[0].column), (Some(2), Some(3)));
    assert!(found[0].what.contains("'?'"));
}

#[test]
fn a_legend_adds_letters() {
    let cells = ["#####", "#.?.#", "#,,,#", "##,##"];
    let extra = format!("{WAY_IN}, legend: {{'?': Lava}}");
    assert_eq!(faults(&cells, &extra), Vec::new());
}

#[test]
fn stairs_in_a_wall_are_found() {
    let extra = format!("{WAY_IN}, stairs: [(x: 0, y: 0, direction: Up, to: WorldMap)]");
    let found = faults(&ROOM, &extra);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].row, found[0].column), (Some(1), Some(1)));
    assert!(found[0].what.contains("no one can stand"));
}

#[test]
fn stairs_with_none_back_are_found() {
    let extra = format!("{WAY_IN}, stairs: [(x: 1, y: 1, direction: Down, to: Level(1))]");
    let found = faults(&ROOM, &extra);
    assert_eq!(found.len(), 1);
    assert!(found[0].what.contains("has none back"), "{}", found[0]);
}

#[test]
fn no_way_out_is_found() {
    let found = faults(&ROOM, "");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Some(0));
    assert!(found[0].what.contains("no way out"));
}

#[test]
fn bad_heights_are_found() {
    let extra = format!("{WAY_IN}, heights: Some([\"0 0 0 0 0 0\"])");
    let found = faults(&ROOM, &extra);
    assert_eq!(found.len(), 1);
    assert!(found[0].what.contains("rows of heights"), "{}", found[0]);
}

#[test]
fn unreadable_text_is_refused() {
    let error = SavedArea::from_ron("(kind: Castle, levels: [").unwrap_err();
    assert!(error.what.starts_with("not readable"));
}

#[test]
fn a_bad_name_is_found() {
    let mut area = SavedArea::from_ron(&format!(
        "(name: \"no spaces\", kind: Castle, levels: [(bounds: (0, 0, 5, 4), cells: {:?}, {WAY_IN})])",
        ROOM
    ))
    .unwrap();
    assert_eq!(area.check().len(), 1);
    area.name = "tavern_2".into();
    assert_eq!(area.check(), Vec::new());
}

/// A size far past the rows written, or a place past all counting, is only a
/// fault: no level is made that big.
#[test]
fn bounds_the_rows_dont_fill_are_found() {
    for (bounds, what) in [
        ("(0, 0, 5, 4000000000000)", "4 rows of cells"),
        ("(0, 0, 4000000000000, 4)", "5 cells in the row"),
        ("(9223372036854775807, 0, 5, 4)", "too far out"),
        ("(0, 0, 9223372036854775807, -1)", "its bounds are"),
    ] {
        let text = format!(
            "(kind: Castle, levels: [(bounds: {bounds}, cells: {ROOM:?}, heights: Some([]), {WAY_IN})])"
        );
        let found = SavedArea::from_ron(&text).expect("reads").check();
        assert_eq!(found.len(), 1, "{bounds}");
        assert!(found[0].what.contains(what), "{bounds}: {}", found[0]);
    }
}

#[test]
fn a_rooms_run_off_the_level_is_found_however_long() {
    for run in [
        "(1, 1, 9223372036854775807)",
        "(-9223372036854775808, 1, 9223372036854775807)",
        "(1, 9223372036854775807, 2)",
        "(1, 1, -9223372036854775808)",
    ] {
        let found = faults(&ROOM, &format!("{WAY_IN}, rooms: {{0: [{run}]}}"));
        assert_eq!(found.len(), 1, "{run}");
        assert!(found[0].what.contains("goes off the level"), "{}", found[0]);
    }
}

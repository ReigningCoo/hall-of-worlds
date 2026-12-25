use shared::jewellery::{Row, Tool, split};

use super::bench::{Bench, Kind, Station};
use super::lanes::Cell;
use super::limits::bench_ok;
use crate::craft_panel::Input;

/// A bench with these steps, each at the end of its row in turn.
fn bench_of(steps: &[(Tool, Row)]) -> Bench {
    let mut bench = Bench::default();
    for &(tool, row) in steps {
        let end = bench.drawn_in(row);
        assert!(bench.insert((row, end), tool));
    }
    bench
}

/// What the rules make of the bench's steps.
fn rows_ok(bench: &Bench) -> bool {
    let steps: Vec<_> = (bench.tools().into_iter())
        .map(|(tool, row)| shared::jewellery::JewelStep {
            tool,
            row,
            quality: None,
        })
        .collect();
    split(&steps).is_ok()
}

#[test]
fn steps_keep_the_rules_order() {
    let mut bench = bench_of(&[
        (Tool::Crucible, Row::Top),
        (Tool::Crucible, Row::Bottom),
        (Tool::DrawPlate, Row::Top),
        (Tool::Pliers, Row::Top),
        (Tool::Blowpipe, Row::Top),
        (Tool::Burnisher, Row::Top),
    ]);
    assert!(rows_ok(&bench));
    // The Blowpipe becomes the join: the Burnisher after it.
    let blowpipe = bench
        .steps
        .iter()
        .position(|s| s.tool == Tool::Blowpipe)
        .unwrap();
    assert!(bench.toggle_join(blowpipe));
    let tools = bench.tools();
    let join = tools.iter().position(|&(_, row)| row == Row::Join).unwrap();
    assert_eq!(tools[join].0, Tool::Blowpipe);
    assert_eq!(tools[join + 1], (Tool::Burnisher, Row::Top));
    assert!(tools[..join].contains(&(Tool::Crucible, Row::Bottom)));
    assert!(rows_ok(&bench));
    // Only one join; a Graver never joins.
    let pliers = tools
        .iter()
        .position(|&(tool, _)| tool == Tool::Pliers)
        .unwrap();
    assert!(!bench.toggle_join(pliers));
    let crucible = tools
        .iter()
        .position(|&(tool, _)| tool == Tool::Crucible)
        .unwrap();
    assert!(!bench.toggle_join(crucible));
    // Split again: the Burnisher back after it in the top row.
    assert!(bench.toggle_join(join));
    assert!(rows_ok(&bench));
    assert!(!bench.steps.iter().any(|s| s.row == Row::Join));
}

#[test]
fn the_join_spans_both_rows_after_both() {
    let mut bench = bench_of(&[
        (Tool::Crucible, Row::Top),
        (Tool::Pliers, Row::Top),
        (Tool::Crucible, Row::Bottom),
        (Tool::Hammer, Row::Bottom),
    ]);
    assert!(bench.toggle_join(1));
    let layout = bench.layout();
    let join = bench.steps.iter().position(|s| s.row == Row::Join).unwrap();
    // After both rows' own steps, and a place left for another bottom step.
    let cell = layout.cells[join];
    assert_eq!(
        cell,
        Cell {
            column: 3,
            row: 0,
            height: 2
        }
    );
    assert_eq!(layout.bottom_end, 2);
    assert_eq!(layout.top_end, 4);
    // No bottom step after the join.
    assert!(!bench.insert((Row::Bottom, 3), Tool::Graver));
    // A top step after it goes after it.
    assert!(bench.insert((Row::Top, 2), Tool::Burnisher));
    assert_eq!(bench.tools().last(), Some(&(Tool::Burnisher, Row::Top)));
    assert!(rows_ok(&bench));
}

#[test]
fn moving_and_removing_keep_the_order() {
    let mut bench = bench_of(&[
        (Tool::Crucible, Row::Top),
        (Tool::Hammer, Row::Top),
        (Tool::Blowpipe, Row::Top),
        (Tool::Crucible, Row::Bottom),
    ]);
    assert!(bench.toggle_join(2));
    // The Hammer moved to the bottom row's start.
    assert!(bench.shift(1, (Row::Bottom, 0)));
    assert_eq!(bench.steps[1].tool, Tool::Hammer);
    assert_eq!(bench.steps[1].row, Row::Bottom);
    assert!(rows_ok(&bench));
    // The join taken out: no join left, the rest in order.
    let join = bench.steps.iter().position(|s| s.row == Row::Join).unwrap();
    bench.remove(join);
    assert!(rows_ok(&bench));
    assert_eq!(bench.steps.len(), 3);
    // The last step out takes the design with it.
    bench.draft = Some((
        shared::craft::Draft::new(
            shared::item::ItemKind::Ring,
            None,
            shared::item_form::RollRequest::NONE,
        ),
        "Ring".to_owned(),
    ));
    while !bench.steps.is_empty() {
        bench.remove(0);
    }
    assert!(bench.draft.is_none());
}

#[test]
fn a_piece_a_row_and_none_after_the_join() {
    let id = |n| shared::id::Id::stand_in(n);
    let input = |n, kind| {
        Some(Input {
            id: id(n),
            amount: 1,
            kind,
        })
    };
    let mut steps = vec![
        Station::new(Tool::Crucible, Row::Top),
        Station::new(Tool::Crucible, Row::Bottom),
        Station::new(Tool::Blowpipe, Row::Join),
        Station::new(Tool::Burnisher, Row::Top),
    ];
    steps[0].inputs.set(0, input(1, Kind::Metal));
    steps[1].inputs.set(0, input(2, Kind::Metal));
    steps[3].inputs.set(0, input(3, Kind::Gem));
    steps[3].inputs.set(1, input(4, Kind::Potion));
    assert_eq!(bench_ok(&steps), Ok(()));
    let mut twice = steps.clone();
    twice[0].inputs.set(1, input(5, Kind::Blank));
    assert!(bench_ok(&twice).is_err());
    let mut after = steps.clone();
    after[3].inputs.set(2, input(5, Kind::Metal));
    assert!(bench_ok(&after).is_err());
    let mut abrasive = steps.clone();
    abrasive[3].inputs.set(2, input(5, Kind::Abrasive));
    assert!(bench_ok(&abrasive).is_err());
}

#[test]
fn the_order_takes_each_rows_piece() {
    let id = |n| shared::id::Id::stand_in(n);
    let mut bench = bench_of(&[
        (Tool::Crucible, Row::Top),
        (Tool::Crucible, Row::Bottom),
        (Tool::Blowpipe, Row::Top),
        (Tool::Burnisher, Row::Top),
    ]);
    bench.toggle_join(1);
    let input = |n, kind| {
        Some(Input {
            id: id(n),
            amount: 1,
            kind,
        })
    };
    bench.steps[0].inputs.set(0, input(1, Kind::Metal));
    let bottom = bench
        .steps
        .iter()
        .position(|s| s.row == Row::Bottom)
        .unwrap();
    bench.steps[bottom].inputs.set(0, input(2, Kind::Metal));
    let last = bench.steps.len() - 1;
    bench.steps[last].inputs.set(0, input(3, Kind::Gem));
    let order = bench.order(1, &Default::default()).unwrap();
    assert_eq!(order.top, Some(id(1)));
    assert_eq!(order.bottom, Some(id(2)));
    assert_eq!(order.gems, vec![id(3)]);
    assert_eq!(order.cut, None);
    assert_eq!(order.steps, bench.tools());
}

#[test]
fn a_cord_goes_in_the_join_with_no_steps_of_its_own() {
    let input = |n, kind| {
        Some(Input {
            id: shared::id::Id::stand_in(n),
            amount: 1,
            kind,
        })
    };
    let mut bench = bench_of(&[
        (Tool::Crucible, Row::Bottom),
        (Tool::Pliers, Row::Top),
        (Tool::Burnisher, Row::Top),
    ]);
    let pliers = (bench.steps.iter())
        .position(|s| s.tool == Tool::Pliers)
        .unwrap();
    assert!(bench.toggle_join(pliers));
    let at = |bench: &Bench, row| bench.steps.iter().position(|s| s.row == row).unwrap();
    let (ornament, join) = (at(&bench, Row::Bottom), at(&bench, Row::Join));
    bench.steps[ornament].inputs.set(0, input(1, Kind::Metal));
    bench.steps[join].inputs.set(0, input(2, Kind::Cord));
    assert_eq!(bench_ok(&bench.steps), Ok(()));
    let order = bench.order(1, &Default::default()).unwrap();
    assert_eq!(order.top, Some(shared::id::Id::stand_in(2)));
    assert_eq!(order.bottom, Some(shared::id::Id::stand_in(1)));
    // One strand only, and never in a row's own step.
    let mut two = bench.steps.clone();
    two[join].inputs.set(1, input(3, Kind::Cord));
    assert!(bench_ok(&two).is_err());
    let mut alone = bench.steps.clone();
    alone[ornament].inputs.set(1, input(3, Kind::Cord));
    assert!(bench_ok(&alone).is_err());
}

#[test]
fn the_bottom_rows_end_is_before_the_join() {
    let mut bench = bench_of(&[
        (Tool::Crucible, Row::Top),
        (Tool::Pliers, Row::Top),
        (Tool::Crucible, Row::Bottom),
        (Tool::Hammer, Row::Bottom),
    ]);
    assert!(bench.at_end((Row::Bottom, 2), None));
    assert!(bench.toggle_join(1));
    assert!(bench.at_end((Row::Bottom, 2), None));
    assert!(!bench.at_end((Row::Bottom, 1), None));
    assert!(!bench.at_end((Row::Bottom, 3), None), "past the join");
    // Counted without the step dragged.
    let at = |bench: &Bench, row| bench.steps.iter().position(|s| s.row == row);
    let moving = at(&bench, Row::Bottom);
    assert!(bench.at_end((Row::Bottom, 1), moving));
    assert!(!bench.at_end((Row::Bottom, 2), moving));
    // The top row's is after the join.
    assert!(bench.at_end((Row::Top, 2), None));
    assert!(!bench.at_end((Row::Top, 1), None));
    assert!(bench.at_end((Row::Top, 1), at(&bench, Row::Join)));
}

#[test]
fn a_rough_gem_goes_in_by_the_designs_space_as_by_the_box() {
    use shared::id::{Id, stand_ins};
    use shared::item::{Inventory, Item, ItemKind, StackLimits};

    use super::spaces::{Place, drop_in, in_place};
    let mut carried = Inventory::default();
    let gem = Item::new(Id::stand_in(9), ItemKind::Gem);
    carried
        .give(gem, StackLimits::NONE, &mut stand_ins())
        .expect("room");
    for place in [Place::Draft, Place::Input(0, 0)] {
        let mut bench = bench_of(&[(Tool::Lap, Row::Top)]);
        assert!(drop_in(&mut bench, (&carried, &[]), place, Id::stand_in(9)));
        let kind = in_place(&bench, Place::Input(0, 0)).map(|input| input.kind);
        assert_eq!(kind, Some(Kind::Rough));
        assert!(bench.draft.is_none());
    }
}

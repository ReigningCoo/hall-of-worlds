use bevy::prelude::*;
use shared::alchemy::CERTAIN;
use shared::cooking::Tool;
use shared::id::Id;

use super::bench::{Bench, Kind};
use super::kitchen::KitchenNow;
use super::limits::station_ok;
use super::markup::COOKING;
use super::spaces::{MOST_FACED, MOST_FOODS, MOST_LIQUIDS, Place, places};
use super::words::chance_words;
use crate::craft_panel::Input;

#[test]
fn markup_is_good() {
    COOKING.assert_good();
}

#[test]
fn clear_takes_every_step_and_source_out() {
    let mut bench = Bench::default();
    assert!(bench.add(Tool::Bowl));
    assert!(bench.add(Tool::Pan));
    bench.sources[0] = Some(shared::id::Id::stand_in(3));
    bench.culture = Some(shared::id::Id::stand_in(4));
    bench.clear();
    assert!(bench.steps.is_empty());
    assert_eq!(bench.sources, [None; super::bench::ROWS]);
    assert_eq!(bench.culture, None);
    assert!(bench.add(Tool::Knife));
}

#[test]
fn steps_go_in_move_join_and_come_out() {
    let mut bench = Bench::default();
    assert!(bench.add(Tool::Bowl));
    assert!(bench.add(Tool::Knife));
    let place = |bench: &Bench| {
        (bench.steps.iter())
            .map(|s| (s.tool, s.column, s.row, s.height))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        place(&bench),
        [(Tool::Bowl, 0, 0, 1), (Tool::Knife, 1, 0, 1)]
    );
    // A Pan in the second row, under the Bowl.
    assert!(bench.place(Tool::Pan, 0, 1));
    // Not on top of another.
    assert!(!bench.place(Tool::Oven, 1, 0));
    // The Knife joins both rows, as the place below it is free.
    assert!(bench.toggle_join(1));
    assert_eq!(bench.steps[1].height, 2);
    // Nothing can go under a join now; a click splits it again.
    assert!(!bench.place(Tool::Sieve, 1, 1));
    assert!(bench.toggle_join(1));
    assert_eq!(bench.steps[1].height, 1);
    // The Pan can't join up: the Bowl is above it.
    assert!(!bench.toggle_join(2));
    // Moved along, then taken out.
    assert!(bench.move_to(2, 3, 1));
    assert!(bench.toggle_join(2));
    assert_eq!(place(&bench)[2], (Tool::Pan, 3, 0, 2));
    // Run by column, then row.
    assert_eq!(bench.in_order(), [0, 1, 2]);
    bench.remove(0);
    assert_eq!(bench.steps.len(), 2);
    assert_eq!(bench.columns_shown(), 5);
}

/// `amount` of the stand-in stack `n` counted as `kind`.
fn input(n: u64, amount: u32, kind: Kind) -> Input<Kind> {
    Input {
        id: Id::stand_in(n),
        amount,
        kind,
    }
}

#[test]
fn boxes_grow_as_they_fill() {
    let mut bench = Bench::default();
    bench.add(Tool::Cauldron);
    let kitchen = KitchenNow::default();
    assert_eq!(
        places(0, &bench.steps[0], kitchen.water_faced, 0),
        [Place::Input(0, 0)]
    );
    for n in 0..MOST_FOODS {
        let food = input(n as u64 + 1, 1, Kind::Food);
        bench.steps[0].inputs.set(n, Some(food));
    }
    // Full of foods, still room for a liquid; then full.
    assert_eq!(places(0, &bench.steps[0], false, 0).len(), MOST_FOODS + 1);
    assert!(station_ok(&bench.steps[0]).is_ok());
    let mut more = bench.steps[0].clone();
    more.inputs.set(99, Some(input(50, 1, Kind::Food)));
    assert!(station_ok(&more).unwrap_err().contains("at most 6"));
    for n in 0..MOST_LIQUIDS {
        let liquid = input(n as u64 + 60, 100, Kind::Liquid);
        bench.steps[0].inputs.set(99, Some(liquid));
    }
    let shown = places(0, &bench.steps[0], true, 0);
    assert_eq!(shown.len(), MOST_FOODS + MOST_LIQUIDS + 1);
    assert_eq!(shown.last(), Some(&Place::Faced(0)));
    // Water faced goes up by 100 ml and back to none past the most.
    for _ in 0..MOST_FACED / 100 {
        super::spaces::more_faced(&mut bench, 0);
    }
    assert_eq!(bench.steps[0].faced, MOST_FACED);
    super::spaces::more_faced(&mut bench, 0);
    assert_eq!(bench.steps[0].faced, 0);
}

#[test]
fn the_order_lists_inputs_by_step() {
    let mut bench = Bench::default();
    bench.add(Tool::Knife);
    bench.place(Tool::Cauldron, 0, 1);
    // A liquid in the first box still goes after the foods.
    bench.steps[1]
        .inputs
        .set(0, Some(input(2, 300, Kind::Liquid)));
    bench.steps[0].inputs.set(0, Some(input(1, 2, Kind::Food)));
    bench.steps[1].faced = 200;
    let order = bench.order(3, &KitchenNow::default());
    assert_eq!(order.count, 3);
    assert_eq!(order.rows, 2);
    assert_eq!(order.steps.len(), 2);
    assert_eq!(order.steps[1].inputs.len(), 2);
    let uses = bench.uses();
    assert_eq!(uses, [(Id::stand_in(1), 2, 0), (Id::stand_in(2), 0, 300)]);
}

#[test]
fn chance_in_words() {
    assert_eq!(chance_words(CERTAIN), "Chance 100%");
    assert_eq!(chance_words(CERTAIN / 8), "Chance 12.5%");
}

#[test]
fn a_rows_source_goes_with_its_first_step() {
    let mut bench = Bench::default();
    bench.place(Tool::Pan, 2, 0);
    bench.place(Tool::Bowl, 0, 1);
    bench.place(Tool::Knife, 0, 0);
    // The Knife leads the top row, the Bowl the bottom.
    assert_eq!(bench.first_in_row(0), Some(2));
    assert_eq!(bench.first_in_row(1), Some(1));
    bench.sources = [Some(Id::stand_in(1)), Some(Id::stand_in(2))];
    // A join at the front leads both rows.
    bench.remove(2);
    bench.move_to(0, 1, 0);
    assert!(bench.toggle_join(1));
    assert_eq!(bench.first_in_row(0), Some(1));
    assert_eq!(bench.first_in_row(1), Some(1));
    // A row left without steps forgets its source.
    assert!(bench.toggle_join(1));
    bench.remove(1);
    assert_eq!(bench.sources, [Some(Id::stand_in(1)), None]);
}

#[test]
fn the_side_drops_below_a_wide_grid() {
    use super::fit::grid_width;
    assert!(grid_width(7) <= 520.0);
    assert!(grid_width(8) > 520.0);
}

#[test]
fn tools_are_outlined_by_the_one_used() {
    use shared::item::{Inventory, Quality};
    let kitchen = KitchenNow::default();
    let carried = Inventory::default();
    assert_eq!(kitchen.used_quality(Tool::Pan, &carried), None);
    assert_eq!(kitchen.used_quality(Tool::Oven, &carried), None);
    let town = KitchenNow {
        oven: true,
        tools: vec![shared::item::ItemKind::Pan],
        ..KitchenNow::default()
    };
    assert_eq!(
        town.used_quality(Tool::Pan, &carried),
        Some(Quality::Common)
    );
    assert_eq!(
        town.used_quality(Tool::Oven, &carried),
        Some(Quality::Common)
    );
}

#[test]
fn every_kitchen_tool_says_what_it_does() {
    let lang = shared::lang::Lang::new(shared::lang::Language::English);
    for tool in shared::cooking::Tool::ALL {
        let id = super::boxes::does_id(tool);
        assert!(lang.render(id, &shared::lang::Args::new()).is_ok(), "{id}");
        let tip = super::boxes::top_tip(tool, true, &lang);
        assert!(
            tip.starts_with(tool.name()) && tip.len() > tool.name().len() + 10,
            "{tip}"
        );
    }
}

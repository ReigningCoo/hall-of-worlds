use super::*;
use crate::arena::bot::apart;
use crate::arena::scenario::named;

const FIELD: Field = Field {
    x: 0,
    y: 0,
    side: 16,
};

#[test]
fn a_nest_has_its_queen_on_the_east_edge_and_members_round_her() {
    let scene = named("red-and-rusher").unwrap();
    let cells = mob_cells(&scene, FIELD);
    let all: usize = scene.mobs.iter().map(|group| group.count).sum();
    assert_eq!(cells.len(), all);
    let queen = cells[0];
    assert_eq!(queen, (13, 8));
    assert!(cells[1..].iter().all(|&cell| apart(cell, queen) <= 2));
    let mut unique = cells.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), cells.len());
}

#[test]
fn a_walker_passes_the_worker_out_but_never_near_the_queen() {
    let scene = named("black-and-walker").unwrap();
    let cells = mob_cells(&scene, FIELD);
    let worker = *cells.last().unwrap();
    let queen = cells[0];
    let (start, goal) = bot_cells(&scene, FIELD, 0, 1);
    let goal = goal.unwrap();
    // The road runs north to south, two cells from the worker.
    assert_eq!(start.0, goal.0);
    assert_eq!(start.0 - worker.0, 2);
    assert!((start.1..=goal.1).contains(&worker.1));
    // Never within black ants' defence of the queen (6 cells).
    assert!(start.0 + 6 < queen.0);
}

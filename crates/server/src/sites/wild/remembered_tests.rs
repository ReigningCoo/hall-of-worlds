//! What is remembered is only sent, and only counted as sent, inside the window: a
//! town at its edge can end it part way through a level chunk.

use shared::protocol::{LEVEL_CHUNK_SIZE, level_chunk};
use shared::spot::Spot;
use shared::wilderness::BLOCK_SIZE;

use super::enter_wilderness;
use super::tests::chunk_near_start;
use crate::connections::tests::TestClient;
use crate::sites::keep_within;
use crate::storage::SiteId;
use crate::wilderness::WINDOW_BLOCKS;

#[test]
fn land_past_the_windows_edge_is_not_counted_as_sent() {
    let mut test = TestClient::new();
    // A town whose western edge is part way through a level chunk, wide enough for a
    // block's edge to be in it.
    let plan = chunk_near_start(&test, |cutout| {
        let (min_x, _, columns, _) = cutout.level().bounds();
        cutout.poi().kind.is_town()
            && columns > BLOCK_SIZE
            && min_x.rem_euclid(LEVEL_CHUNK_SIZE) != 0
    });
    let (min_x, min_y, columns, rows) = plan.cutout().unwrap().level().bounds();
    // The window's western edge would be in the town, so it reaches out to the town's.
    let x = min_x + columns / 2 + WINDOW_BLOCKS * BLOCK_SIZE + BLOCK_SIZE / 2;
    let y = min_y + rows / 2;
    // Everything about there is remembered.
    let round = test.world.wilderness.wild.width() / LEVEL_CHUNK_SIZE;
    let ((from_x, from_y), _) = level_chunk(min_x - BLOCK_SIZE, min_y - 4 * BLOCK_SIZE);
    let ((to_x, to_y), _) = level_chunk(x + 4 * BLOCK_SIZE, y + 4 * BLOCK_SIZE);
    let memory = test.client.character.memory.entry(SiteId::Wilderness);
    let memory = memory.or_default().entry(0).or_default();
    for cy in from_y..=to_y {
        for cx in from_x..=to_x {
            memory.insert((cx.rem_euclid(round), cy), u64::MAX);
        }
    }

    let at = Spot::middle_of((x, y));
    assert!(enter_wilderness(&mut test.client, &mut test.world, at));
    let visit = test.client.visit.as_ref().expect("in the wilderness");
    let bounds = visit.level.level.bounds();
    assert_eq!(
        bounds.0.rem_euclid(LEVEL_CHUNK_SIZE),
        min_x.rem_euclid(LEVEL_CHUNK_SIZE),
        "the window ends at the town's edge"
    );
    let mut inside = visit.sent.clone();
    keep_within(&mut inside, bounds);
    assert!(!inside.is_empty());
    assert!(inside == visit.sent, "cells past the edge count as sent");
}

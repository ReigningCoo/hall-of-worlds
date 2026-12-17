use super::*;
use crate::item::Quality;

fn town(kind: PoiKind, seed: u64) -> Poi {
    Poi {
        kind,
        chunk: ChunkPos { x: 3, y: -2 },
        x: 0,
        y: 0,
        seed: Seed::new(seed),
        desert: false,
        roster: Default::default(),
    }
}

#[test]
fn only_inns_and_taverns_have_boards() {
    let town = town(PoiKind::Town, 7);
    assert!(board(&town, 1, BuildingKind::Inn, 0).len() == 4);
    assert!(board(&town, 1, BuildingKind::Tavern, 0).len() == 3);
    assert!(board(&town, 1, BuildingKind::Blacksmith, 0).is_empty());
    assert!(board(&town, 1, BuildingKind::House, 0).is_empty());
}

#[test]
fn larger_towns_have_more() {
    let sizes: Vec<usize> = [
        PoiKind::Hamlet,
        PoiKind::Village,
        PoiKind::Town,
        PoiKind::City,
    ]
    .into_iter()
    .map(|kind| board_size(kind, BuildingKind::Inn))
    .collect();
    assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]), "{sizes:?}");
}

#[test]
fn the_same_all_day_and_new_the_next() {
    let town = town(PoiKind::City, 11);
    let today = board(&town, 4, BuildingKind::Inn, 30);
    assert_eq!(today, board(&town, 4, BuildingKind::Inn, 30));
    assert_ne!(today, board(&town, 4, BuildingKind::Inn, 31));
    assert_ne!(today, board(&town, 5, BuildingKind::Inn, 30));
    let slots: Vec<u8> = today.iter().map(|hireling| hireling.slot).collect();
    assert_eq!(slots, vec![0, 1, 2, 3, 4]);
}

#[test]
fn hirelings_are_playable_peoples_as_their_bodies_roll() {
    for day in 0..40 {
        for hireling in board(&town(PoiKind::City, day + 100), 2, BuildingKind::Inn, day) {
            assert!(hireling.kind.def().playable);
            let body = hireling.spawn();
            assert_eq!(body.gender, hireling.gender);
            assert_eq!(hireling.script, suited_script(&body));
            assert!(
                crate::name::checked(&hireling.given).is_ok(),
                "{}",
                hireling.given
            );
            assert!(hireling.line < LINES);
        }
    }
}

#[test]
fn qualities_spread_with_most_common() {
    let mut counts = std::collections::BTreeMap::new();
    for day in 0..200 {
        for hireling in board(&town(PoiKind::City, day * 7 + 1), 2, BuildingKind::Inn, day) {
            *counts.entry(hireling.quality).or_insert(0) += 1;
        }
    }
    let common = counts.get(&Quality::Common).copied().unwrap_or(0);
    assert!(counts.values().all(|&count| count <= common), "{counts:?}");
    assert!(counts.len() >= 3, "{counts:?}");
}

#[test]
fn a_share_lowers_the_wage() {
    let hireling = board(&town(PoiKind::Town, 5), 0, BuildingKind::Inn, 1).remove(0);
    let wages: Vec<u32> = SHARES
        .iter()
        .map(|&share| hireling.pay(share).wage)
        .collect();
    assert_eq!(wages[0], hireling.wage);
    assert!(wages.windows(2).all(|pair| pair[0] >= pair[1]), "{wages:?}");
    assert!(wages.iter().all(|&wage| wage >= 1));
    assert_eq!(hireling.pay(90).share, crate::companion::MOST_SHARE);
}

#[test]
fn quality_raises_attributes() {
    let rolled = crate::sheet::Attributes::all(100);
    let raised = |quality| with_quality(rolled, quality).get(crate::sheet::Attribute::Will);
    assert_eq!(raised(Quality::Poor), 90);
    assert_eq!(raised(Quality::Common), 100);
    assert_eq!(raised(Quality::Legendary), 120);
}

#[test]
fn better_hirelings_cost_more() {
    let wages: Vec<u32> = Quality::ALL.into_iter().map(wage_of).collect();
    assert!(wages.windows(2).all(|pair| pair[0] <= pair[1]), "{wages:?}");
}

#[test]
fn days_go_by_game_minutes() {
    assert_eq!(world_day(0), 0);
    assert_eq!(world_day(DAY_MINUTES - 1), 0);
    assert_eq!(world_day(DAY_MINUTES), 1);
}

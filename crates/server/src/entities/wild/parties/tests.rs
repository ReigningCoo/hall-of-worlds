use super::*;

fn walker(area: u32, x: i64, y: i64) -> Walker {
    Walker {
        area,
        block: BlockPos { x, y },
        at: (0, 0),
    }
}

/// Which walkers are together, for each party.
fn together(walkers: &[Walker]) -> Vec<Vec<usize>> {
    let mut found: Vec<Vec<usize>> = (parties(walkers).into_iter())
        .map(|mut party| {
            party.members.sort_unstable();
            party.members
        })
        .collect();
    found.sort();
    found
}

#[test]
fn those_near_each_other_are_together_and_part_a_little_further_off() {
    assert_eq!(together(&[walker(0, 0, 0), walker(0, 4, 0)]), [[0, 1]]);
    assert_eq!(together(&[walker(0, 0, 0), walker(0, 5, 0)]).len(), 2);
    assert_eq!(together(&[walker(1, 0, 0), walker(1, 5, 0)]), [[0, 1]]);
    assert_eq!(together(&[walker(1, 0, 0), walker(1, 6, 0)]).len(), 2);
    assert_eq!(together(&[walker(1, 0, 0), walker(2, 5, 0)]).len(), 2);
}

#[test]
fn one_between_two_too_far_apart_joins_the_nearer() {
    let far = [walker(1, 0, 0), walker(2, 5, 0), walker(0, 2, 1)];
    assert_eq!(together(&far), [vec![0, 2], vec![1]]);
    // Two who share one already, as far apart as may be, take them in.
    let shared = [walker(1, 0, 0), walker(1, 5, 0), walker(0, 2, 1)];
    assert_eq!(together(&shared), [[0, 1, 2]]);
}

/// Each walker in the area of their party, numbered as `parties` has them.
fn settled(walkers: &[Walker]) -> Vec<Walker> {
    let mut now = walkers.to_vec();
    for (party, area) in parties(walkers).iter().zip(1..) {
        for &n in &party.members {
            now[n].area = area;
        }
    }
    now
}

/// However three stand, nobody in one area has a block beside them that is
/// also beside someone in another, and nothing changes while they stand still.
#[test]
fn three_players_are_never_cut_from_what_is_round_them() {
    let places = || (-8..=8).flat_map(|x| [-7, -3, 0, 2, 6].map(|y| (x, y)));
    for (bx, by) in places() {
        for (cx, cy) in places() {
            let walkers = [walker(0, 0, 0), walker(0, bx, by), walker(0, cx, cy)];
            let now = settled(&walkers);
            for (n, a) in now.iter().enumerate() {
                for b in now[..n].iter().filter(|b| b.area != a.area) {
                    let apart = Core::at(a.block).apart(Core::at(b.block));
                    assert!(apart >= CLEAR_BLOCKS, "{walkers:?}");
                }
            }
            assert_eq!(together(&now), together(&walkers), "{walkers:?}");
        }
    }
}

/// One of a crowd as wide as may be stepping out of it and back parts from it
/// once, and joins it again only a step further in.
#[test]
fn stepping_to_and_fro_at_the_limit_changes_nothing() {
    let crowd = |areas: [u32; 3], x| {
        [
            walker(areas[0], 0, 0),
            walker(areas[1], 3, 0),
            walker(areas[2], x, 0),
        ]
    };
    assert_eq!(together(&crowd([1; 3], 5)), [[0, 1, 2]]);
    let parted = settled(&crowd([1; 3], 6));
    let areas = [parted[0].area, parted[1].area, parted[2].area];
    let apart = together(&crowd(areas, 6));
    assert_eq!(apart.len(), 2);
    assert_eq!(together(&crowd(areas, 5)), apart);
    assert_eq!(together(&crowd(areas, 4)), [[0, 1, 2]]);
}

#[test]
fn a_crowd_spread_wide_is_in_several_areas_none_too_big() {
    let crowd: Vec<Walker> = (0..60).map(|n| walker(0, n * 2, n)).collect();
    let parties = parties(&crowd);
    let mut members: Vec<usize> = (parties.iter()).flat_map(|p| p.members.clone()).collect();
    members.sort_unstable();
    assert_eq!(members, (0..60).collect::<Vec<_>>(), "each in one");
    assert!(
        parties
            .iter()
            .all(|party| party.core.across() <= MOST_ACROSS)
    );
}

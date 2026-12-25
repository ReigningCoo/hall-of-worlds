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
fn one_between_two_brings_them_together() {
    let far = [walker(1, 0, 0), walker(2, 5, 0), walker(0, 2, 1)];
    assert_eq!(together(&far), [[0, 1, 2]]);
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

use super::Reach;
use crate::rng::{Rng, Seed};

/// A grid of random size, openness and starts (some on walls or off the grid).
fn random_reach(rng: &mut Rng) -> Reach {
    let (width, height) = (rng.range_u64(1, 14) as i64, rng.range_u64(1, 14) as i64);
    let min = (
        rng.range_u64(0, 9) as i64 - 4,
        rng.range_u64(0, 9) as i64 - 4,
    );
    let open_percent = rng.range_u64(40, 101);
    let open = (0..width * height)
        .map(|_| rng.range_u64(0, 100) < open_percent)
        .collect();
    let starts = (0..rng.range_u64(1, 4))
        .map(|_| {
            let x = min.0 - 1 + rng.range_u64(0, width as u64 + 2) as i64;
            (x, min.1 - 1 + rng.range_u64(0, height as u64 + 2) as i64)
        })
        .collect();
    let mut reach = Reach {
        min,
        width,
        height,
        open,
        starts,
        reached: Vec::new(),
    };
    reach.reached = fills(&reach);
    reach
}

fn fills(reach: &Reach) -> Vec<Vec<bool>> {
    (0..reach.starts.len()).map(|i| reach.fill(i)).collect()
}

/// A piece up to 4 × 4, sometimes with cells missing.
fn random_piece(rng: &mut Rng, reach: &Reach) -> Vec<(i64, i64)> {
    let x = reach.min.0 + rng.range_u64(0, reach.width as u64) as i64;
    let y = reach.min.1 + rng.range_u64(0, reach.height as u64) as i64;
    let (long, short) = (rng.range_u64(1, 5) as i64, rng.range_u64(1, 5) as i64);
    let holed = rng.range_u64(0, 4) == 0;
    (y..y + short)
        .flat_map(|y| (x..x + long).map(move |x| (x, y)))
        .filter(|_| !holed || rng.range_u64(0, 3) > 0)
        .collect()
}

/// What `take` should answer, by filling everything again.
fn take_by_filling(reach: &Reach, cells: &[(i64, i64)]) -> Option<Vec<Vec<bool>>> {
    let indices: Option<Vec<_>> = cells.iter().map(|&cell| reach.index(cell)).collect();
    let indices = indices?;
    let mut open = reach.open.clone();
    for &i in &indices {
        if !open[i] {
            return None;
        }
        open[i] = false;
    }
    let after = fills(&Reach {
        open,
        starts: reach.starts.clone(),
        reached: Vec::new(),
        ..*reach
    });
    let kept = (reach.reached.iter().zip(&after)).all(|(before, after)| {
        (0..before.len()).all(|i| !before[i] || after[i] || indices.contains(&i))
    });
    kept.then_some(after)
}

#[test]
fn the_quick_check_answers_as_a_full_fill() {
    let mut rng = Seed::new(1).derive("reach tests").rng();
    let (mut taken, mut refused, mut quick) = (0, 0, 0);
    for grid in 0..20_000 {
        let mut reach = random_reach(&mut rng);
        for _ in 0..8 {
            let cells = random_piece(&mut rng, &reach);
            let expected = take_by_filling(&reach, &cells);
            let (open, reached) = (reach.open.clone(), reach.reached.clone());
            let kept = reach.take(&cells);
            assert_eq!(kept, expected.is_some(), "grid {grid}: {cells:?}");
            if let Some(expected) = expected {
                assert_eq!(reach.reached, expected, "grid {grid}: {cells:?}");
                let indices: Vec<_> = cells.iter().filter_map(|&c| reach.index(c)).collect();
                taken += 1;
                quick += usize::from(reached.iter().any(|r| reach.joined_round(r, &indices)));
            } else {
                assert_eq!((&reach.open, &reach.reached), (&open, &reached));
                refused += 1;
            }
        }
    }
    // Both ways to say yes, and saying no, were each tried often
    assert!(quick > 5_000, "{quick}");
    assert!(taken - quick > 5_000, "{taken} {quick}");
    assert!(refused > 5_000, "{refused}");
}

use shared::facing::Heading;
use shared::spot::Spot;

use super::super::Aimed;
use super::{MOST_HITS, Spread};

fn at(x: i64, heading: u16) -> Aimed {
    Aimed {
        creature: None,
        at: Spot { x, y: 0 },
        height: 0,
        heading: Heading(heading),
    }
}

#[test]
fn hits_differing_in_any_way_are_all_kept_in_order() {
    let mut spread = Spread::new(None);
    spread.extend([at(5, 0), at(1, 0), at(5, 90), at(5, 0)]);
    assert_eq!(spread.done(), [at(5, 0), at(1, 0), at(5, 90)]);
}

#[test]
fn beyond_the_most_the_nearest_to_the_aim_are_kept() {
    let most = MOST_HITS as i64;
    let mut spread = Spread::new(Some(Spot { x: 0, y: 0 }));
    // Furthest first, several times what is kept.
    spread.extend((0..5 * most).rev().map(|x| at(x, 0)));
    let kept = spread.done();
    let wanted: Vec<Aimed> = (0..most).rev().map(|x| at(x, 0)).collect();
    assert_eq!(kept, wanted);
}

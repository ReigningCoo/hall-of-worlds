use shared::creature::Size;
use shared::ranged::{Design, roll_design};
use shared::rng::Seed;

use shared::body::Side;

use super::*;
use crate::item_art::RangedLook;

fn bow() -> Look {
    let mut rng = Seed::new(3).derive("wields").rng();
    let form = roll_design(&mut rng, Design::Longbow, Size::Medium, None).expect("made");
    Look::Ranged {
        ranged: RangedLook {
            form,
            cells: (1, 7),
        },
        quality: None,
    }
}

#[test]
fn a_lone_bow_is_in_the_left_hand_and_nothing_else_is_held() {
    let wields = wields(&[bow()]);
    assert_eq!(
        wields,
        vec![Wield {
            side: Side::Left,
            held: Held::Ranged(shared::ranged::Family::Bow)
        }]
    );
    assert!(super::wields(&[]).is_empty());
}

#[test]
fn a_second_thing_goes_in_the_other_hand_and_a_third_nowhere() {
    let wields = wields(&[bow(), bow(), bow()]);
    let sides: Vec<Side> = wields.iter().map(|wield| wield.side).collect();
    assert_eq!(sides, vec![Side::Left, Side::Right]);
}

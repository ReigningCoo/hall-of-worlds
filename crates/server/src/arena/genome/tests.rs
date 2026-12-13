use shared::rng::Seed;

use super::*;

#[test]
fn a_random_net_fits_and_is_small() {
    let net = random_net(&mut Seed::new(1).rng());
    assert!(net.fits());
    assert!(net.hidden.iter().all(|weight| weight.abs() <= START));
}

#[test]
fn mutating_nudges_a_few_weights_within_bounds() {
    let mut rng = Seed::new(2).rng();
    let net = random_net(&mut rng);
    let child = mutate(&net, &mut rng);
    assert!(child.fits());
    let changed = (net.hidden.iter().zip(&child.hidden))
        .filter(|(a, b)| a != b)
        .count();
    // About one in 20 of 1,472.
    assert!((20..200).contains(&changed), "{changed} changed");
    assert!(child.hidden.iter().all(|weight| weight.abs() <= MOST));
}

#[test]
fn crossing_keeps_each_hidden_unit_whole_from_one_parent() {
    let mut rng = Seed::new(3).rng();
    let (one, other) = (random_net(&mut rng), random_net(&mut rng));
    let child = cross(&one, &other, &mut rng);
    assert!(child.fits());
    let mut from_other = 0;
    for unit in 0..HIDDEN {
        let row = unit * INPUTS..(unit + 1) * INPUTS;
        let from = if child.hidden[row.clone()] == one.hidden[row.clone()] {
            &one
        } else {
            &other
        };
        assert_eq!(child.hidden[row.clone()], from.hidden[row]);
        assert_eq!(child.hidden_bias[unit], from.hidden_bias[unit]);
        from_other += usize::from(std::ptr::eq(from, &other));
    }
    assert!((1..HIDDEN).contains(&from_other));
}

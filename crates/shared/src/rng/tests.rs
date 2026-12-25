use super::*;

// Golden values: if these change, every generated world changes.
#[test]
fn golden_values() {
    let seed = Seed::new(12345);
    let mut rng = seed.rng();
    let values = [
        seed.derive("land").value(),
        seed.at(&[1, -2, 3]),
        rng.next_u64(),
        rng.next_u64(),
    ];
    assert_eq!(values, GOLDEN_VALUES);
}

const GOLDEN_VALUES: [u64; 4] = [
    15857797406316004683,
    8104792498113331671,
    2454886589211414944,
    3778200017661327597,
];

#[test]
fn purposes_are_independent() {
    let seed = Seed::new(1);
    assert_ne!(seed.derive("land"), seed.derive("weather"));
    assert_ne!(seed.at(&[1, 2]), seed.at(&[2, 1]));
}

#[test]
fn ranges_stay_in_bounds() {
    let mut rng = Seed::new(7).rng();
    for _ in 0..1000 {
        let n = rng.range_u64(10, 20);
        assert!((10..20).contains(&n));
        let f = rng.range_f64(-1.0, 1.0);
        assert!((-1.0..1.0).contains(&f));
    }
}

// If this changes, the hidden places of every world with a secret move.
#[test]
fn golden_one_way() {
    let seed = Seed::new(1).one_way(2);
    assert_eq!(seed.value(), GOLDEN_ONE_WAY);
    assert_ne!(seed, Seed::new(2).one_way(1));
    assert_ne!(seed, Seed::new(1).one_way(3));
}

const GOLDEN_ONE_WAY: u64 = 9961708137528805917;

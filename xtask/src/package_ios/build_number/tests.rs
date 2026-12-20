use super::*;

#[test]
fn the_start_of_1970() {
    assert_eq!(at(0), "1970.101.0");
}

#[test]
fn a_known_time() {
    // 2026-12-20 04:05:59 UTC.
    assert_eq!(at(1_797_739_559), "2026.1220.405");
}

#[test]
fn a_leap_day() {
    // 2024-02-29 23:59 UTC.
    assert_eq!(at(1_709_251_140), "2024.229.2359");
}

#[test]
fn later_is_always_higher() {
    let parts = |number: &str| -> Vec<u64> {
        number
            .split('.')
            .map(|part| part.parse().unwrap())
            .collect()
    };
    let mut last = parts(&at(1_700_000_000));
    for step in 1..2_000 {
        let next = parts(&at(1_700_000_000 + step * 3_607));
        assert!(next > last, "{next:?} after {last:?}");
        last = next;
    }
}

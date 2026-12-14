use crate::place_name::place_name;
use crate::poi::PoiKind;
use crate::rng::Seed;

#[test]
fn camps_are_named_for_their_band() {
    for n in 0..200 {
        let name = place_name(PoiKind::BanditCamp, Seed::new(n), 300).unwrap();
        assert!(
            name.starts_with("Camp of the ") || name.ends_with(" Camp"),
            "{name}"
        );
        assert_eq!(
            name.split(' ').count(),
            if name.starts_with("Camp") { 5 } else { 3 }
        );
    }
}

#[test]
fn golden_camp_names() {
    let found: Vec<String> = (1..=4)
        .map(|seed| place_name(PoiKind::BanditCamp, Seed::new(seed), 0).unwrap())
        .collect();
    assert_eq!(
        found,
        [
            "Camp of the Grey Fox",
            "Howling Boot Camp",
            "Grim Blade Camp",
            "Iron Jack Camp",
        ]
    );
}

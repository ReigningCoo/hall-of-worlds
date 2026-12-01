//! Which blunt weapons ensnare, and a whip's chance of wrapping.

use super::*;
use crate::item::Quality;
use crate::rng::Seed;

fn rolled(family: Family) -> impl Iterator<Item = BluntForm> {
    (0..2000).map(move |seed| roll_blunt(&mut Seed::new(seed).rng(), family, Quality::Common))
}

#[test]
fn chains_chain_whips_and_three_section_staves_always_wind() {
    for form in rolled(Family::Chain) {
        assert_eq!(form.snare(), Some(Snare::Winds), "{}", form.name());
    }
    let named = |family, name| rolled(family).find(|form| form.name() == name);
    let whip = named(Family::Whip, "Chain Whip").expect("a chain whip");
    let staff = named(Family::Flail, "Three-section Staff").expect("a three-section staff");
    assert_eq!(whip.snare(), Some(Snare::Winds));
    assert_eq!(staff.snare(), Some(Snare::Winds));
    assert_eq!(Snare::Winds.per_mille(0), 1000);
}

#[test]
fn other_whips_wrap_and_nothing_else_ensnares() {
    let bullwhip = rolled(Family::Whip).find(|form| form.name() == "Bullwhip");
    assert_eq!(bullwhip.expect("a bullwhip").snare(), Some(Snare::Wraps));
    for family in [Family::Club, Family::Mace, Family::Hammer, Family::Staff] {
        assert!(
            rolled(family).all(|form| form.snare().is_none()),
            "{family:?}"
        );
    }
    let nunchaku = rolled(Family::Flail).find(|form| form.name() == "Nunchaku");
    assert_eq!(nunchaku.expect("nunchaku").snare(), None);
}

#[test]
fn a_whip_wraps_more_often_with_skill() {
    assert_eq!(wrap_per_mille(0), WRAP_PER_MILLE.0);
    assert_eq!(wrap_per_mille(100), WRAP_PER_MILLE.1);
    assert_eq!(wrap_per_mille(250), WRAP_PER_MILLE.1);
    assert!(wrap_per_mille(30) < wrap_per_mille(60));
    assert_eq!(Snare::Wraps.per_mille(50), wrap_per_mille(50));
}

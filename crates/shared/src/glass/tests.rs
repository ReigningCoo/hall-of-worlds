use super::*;

#[test]
fn every_colour_reads_back_from_its_key() {
    for colour in GlassColour::ALL {
        assert_eq!(GlassColour::of_key(colour.key()), Some(colour));
    }
    assert_eq!(GlassColour::of_key("mauve"), None);
}

#[test]
fn the_rows_follow_the_list() {
    for (at, colour) in GlassColour::ALL.into_iter().enumerate() {
        assert_eq!(colour as usize, at);
    }
}

#[test]
fn every_colourant_colours_glass_and_is_sold() {
    for colourant in Colourant::ALL {
        assert_ne!(colourant.glass(), GlassColour::Green);
        assert!(colourant.often() > 0 && colourant.per_kg() > 0);
    }
}

#[test]
fn a_colourant_is_rolled_alike_from_one_seed() {
    let seed = crate::rng::Seed::new(7);
    assert_eq!(dev_colourant(seed), dev_colourant(seed));
}

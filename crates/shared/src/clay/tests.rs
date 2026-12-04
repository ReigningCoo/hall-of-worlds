use super::*;
use crate::material::Category;
use crate::rng::Seed;

#[test]
fn every_body_is_a_ceramic() {
    for body in BODIES {
        assert_eq!(body.category(), Category::Ceramic);
    }
}

#[test]
fn celadon_wants_a_body_fired_hot() {
    assert!(!Glaze::Celadon.suits(Material::Earthenware));
    assert!(Glaze::Celadon.suits(Material::Stoneware));
    assert!(Glaze::Lead.suits(Material::Earthenware));
}

#[test]
fn a_glaze_is_rolled_alike_from_one_seed() {
    assert_eq!(dev_glaze(Seed::new(5)), dev_glaze(Seed::new(5)));
}

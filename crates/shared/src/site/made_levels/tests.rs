use super::*;
use crate::poi::PoiKind;
use crate::rng::Seed;

#[test]
fn a_level_is_made_once_as_the_site_makes_it() {
    let site = Site::new(PoiKind::StoneTower, Seed::new(1));
    let levels = MadeLevels::new(&site);
    for index in 0..site.levels() {
        let made = Site::levels_made();
        let first = levels.level(index);
        assert_eq!(Site::levels_made(), made + 1);
        assert_eq!(*first, site.level(index));
        let made = Site::levels_made();
        assert!(std::ptr::eq(first, levels.level(index)));
        assert_eq!(Site::levels_made(), made);
    }
}

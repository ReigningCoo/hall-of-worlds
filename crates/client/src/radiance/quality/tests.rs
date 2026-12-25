use super::*;

#[test]
fn levels_grow_finer() {
    let low = Tuning::of_level(Lighting::Low, true);
    let medium = Tuning::of_level(Lighting::Medium, true);
    let high = Tuning::of_level(Lighting::High, true);
    assert!(!low.field && low.bounce == 0.0 && low.branching == 2);
    assert!(medium.field && medium.per_cell > low.per_cell);
    assert!(high.most > medium.most);
    // Fog dims light at every level, or a lamp's runs far through it in blocky
    // streaks; it scatters it on Medium and High alone.
    assert!(low.fog > 0.0 && medium.fog == low.fog && high.fog == low.fog);
    assert!(low.scatter == 0.0 && medium.scatter > 0.0 && high.scatter == medium.scatter);
    // As do creatures throw shadows from lamps.
    assert!(!low.passers && medium.passers && high.passers);
    for level in Lighting::ALL {
        let tuning = Tuning::of_level(level, true);
        assert!(!tuning.packed);
        assert!(tuning.cascades <= crate::radiance::MAX_CASCADES);
        assert!(tuning.most * crate::radiance::SCENE_PER_PROBE <= crate::radiance::SCENE_PIXELS);
    }
}

#[test]
fn without_float_pictures_every_level_is_low_packed() {
    for level in Lighting::ALL {
        let tuning = Tuning::of_level(level, false);
        assert!(tuning.packed);
        assert_eq!(
            Tuning {
                packed: false,
                ..tuning
            },
            Tuning::of_level(Lighting::Low, true)
        );
    }
}

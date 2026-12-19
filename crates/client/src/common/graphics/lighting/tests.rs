use super::*;

#[test]
fn old_choices_load_as_the_default() {
    for old in ["Cells", "Radiance"] {
        let loaded: Lighting = ron::from_str(old).unwrap();
        assert_eq!(loaded, Lighting::default());
    }
}

#[test]
fn every_level_loads_as_saved() {
    for level in Lighting::ALL {
        let saved = ron::to_string(&level).unwrap();
        assert_eq!(ron::from_str::<Lighting>(&saved).unwrap(), level);
    }
}

use shared::companion::Stance;

use super::{stance_of, stance_options, stance_value};

#[test]
fn every_stance_comes_back_from_its_value() {
    for stance in Stance::ALL {
        assert_eq!(stance_of(&stance_value(stance)), Some(stance));
    }
    assert_eq!(stance_options().len(), Stance::ALL.len());
    assert_eq!(stance_of("9"), None);
    assert_eq!(stance_of("none"), None);
}

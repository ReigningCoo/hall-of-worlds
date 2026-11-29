//! Every effect's tip is worded, as itself and reversed.

use super::*;
use crate::lang::{Args, Lang, Language};

#[test]
fn every_effect_and_its_reversal_has_words() {
    let lang = Lang::new(Language::English);
    for effect in Effect::ALL {
        for part in [Part::plain(effect), Part::reversed(effect)] {
            if effect == Effect::Void {
                continue;
            }
            let id = format!("spell-does-{}", part.key());
            assert!(lang.render(&id, &Args::new()).is_ok(), "{id}");
        }
        let words = effect_about(effect, &lang);
        assert!(!words.contains('{'), "{words}");
    }
}

#[test]
fn fire_reverses_to_cold() {
    let lang = Lang::new(Language::English);
    let words = effect_about(Effect::Fire, &lang);
    assert!(words.starts_with("Fire: harms by fire"), "{words}");
    assert!(
        words.contains("After a Void, Cold: harms by cold."),
        "{words}"
    );
}

//! What a part taken is called: a cut by its quality (`Meat::cut_name`,
//! chosen by hash), the hide's name, organs with the animal's name before
//! them ("Wolf Liver"), fats and other parts as they are.

use super::Piece;
use crate::item::Quality;
use crate::livestock::{Carcass, Parts};

impl Piece {
    /// Its name taken from this animal at this quality, `hash` choosing
    /// between cut names; a meat quality the animal has no name for takes the
    /// best it has below (`meat_quality`).
    pub fn name(&self, animal: &Carcass, young: bool, quality: Quality, hash: u64) -> String {
        let parts = Parts::built_in();
        let found = |name: Option<&String>, key: &str| name.cloned().unwrap_or(key.to_owned());
        let name = match self {
            Self::Meat => animal
                .meat
                .cut_name(meat_quality(animal, quality), hash)
                .unwrap_or(&animal.meat.name)
                .to_owned(),
            Self::Hide => match (animal.hide, young) {
                (Some(hide), true) => hide.young.as_ref().map_or(&hide.name, |y| &y.name).clone(),
                (Some(hide), false) => hide.name.clone(),
                (None, _) => "skin".to_owned(),
            },
            Self::Organ(key) => {
                let organ = parts.organs.iter().find(|organ| organ.key == *key);
                let name = found(organ.map(|organ| &organ.name), key);
                if organ.is_some_and(|organ| organ.stone) {
                    name
                } else {
                    format!("{} {name}", animal.name)
                }
            }
            Self::Fat(key) => found(
                parts.fats.iter().find(|f| f.key == *key).map(|f| &f.name),
                key,
            ),
            Self::Other(key) => found(
                parts.others.iter().find(|p| p.key == *key).map(|p| &p.name),
                key,
            ),
        };
        title(&name)
    }
}

/// The meat quality a cut is named and made at: the best the animal has
/// names for at or below `quality`, else its worst.
pub(super) fn meat_quality(animal: &Carcass, quality: Quality) -> Quality {
    let cuts = &animal.meat.cuts;
    let below = cuts.qualities().filter(|&q| q <= quality).last();
    below.or_else(|| cuts.qualities().next()).unwrap_or(quality)
}

/// Each word with a capital, but "of", "and" and "in".
fn title(name: &str) -> String {
    let word = |word: &str| {
        if matches!(word, "of" | "and" | "in") {
            return word.to_owned();
        }
        let mut chars = word.chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect()
        })
    };
    name.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

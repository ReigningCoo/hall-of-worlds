//! `rules`: how one item wears and decays, from its kind, form, material and
//! quality.

use super::{DecayRule, SOFT, Wears, decay_rule, hardness, toughness, wears};
use crate::item::Item;

/// How an item wears with use, if it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WearRule {
    /// Which family, deciding what wear does and where it comes from.
    pub wears: Wears,
    /// Its main material's hardness (steel 100), for wear when two things meet.
    pub hardness: u16,
    /// Its quality's toughness (Common 100): wear is divided by it.
    pub toughness: u16,
}

/// How an item wears and decays (owner): either, both or neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rules {
    pub wear: Option<WearRule>,
    pub decay: Option<DecayRule>,
}

/// How `item` (a stack's top) wears and decays. Quality slows both: wear by
/// its toughness, decay by a lifetime lengthened as much.
pub fn rules(item: &Item) -> Rules {
    let toughness = toughness(item.quality);
    let wear = wears(item.kind).map(|wears| WearRule {
        wears,
        hardness: crate::value::main_material(item).map_or(SOFT, hardness),
        toughness,
    });
    let decay = decay_rule(item).map(|rule| DecayRule {
        seconds: rule.seconds * toughness as u64 / 100,
        ..rule
    });
    Rules { wear, decay }
}

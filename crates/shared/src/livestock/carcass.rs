//! `Carcass`: what butchering goes by for one animal, kept (`LivestockDef`)
//! or hunted (`Hunted`): its key, class, meat, hide and stages.

use super::{Class, Hide, Hunted, Livestock, LivestockDef, Meat, Stages};
use crate::creature::CreatureKind;

/// An animal as butchering sees it.
#[derive(Clone, Copy, Debug)]
pub struct Carcass<'a> {
    pub key: &'a str,
    /// Its name as an animal ("Cattle", "Wolf").
    pub name: &'a str,
    pub class: Class,
    pub ruminant: bool,
    pub meat: &'a Meat,
    pub hide: Option<&'a Hide>,
    /// Its life stages; none for a hunted animal always grown (a wolf).
    pub stages: Option<&'a Stages>,
}

impl<'a> Carcass<'a> {
    /// A kept animal's.
    pub fn of_def(def: &'a LivestockDef) -> Self {
        Self {
            key: &def.key,
            name: &def.name,
            class: def.class,
            ruminant: def.ruminant,
            meat: &def.meat,
            hide: def.hide.as_ref(),
            stages: Some(&def.stages),
        }
    }

    /// A hunted animal's.
    pub fn of_hunted(hunted: &'a Hunted) -> Self {
        Self {
            key: &hunted.key,
            name: &hunted.name,
            class: hunted.class,
            ruminant: false,
            meat: &hunted.meat,
            hide: hunted.hide.as_ref(),
            stages: hunted.stages.as_ref(),
        }
    }
}

impl Carcass<'static> {
    /// The carcass this creature kind leaves, if it is an animal in either
    /// table; `None` for people.
    pub fn of_kind(kind: CreatureKind) -> Option<Self> {
        let kept = Livestock::built_in().by_kind(kind).map(Self::of_def);
        kept.or_else(|| Hunted::by_kind(kind).map(Self::of_hunted))
    }

    /// The animal with this key, kept or hunted.
    pub fn of_key(key: &str) -> Option<Self> {
        let kept = Livestock::built_in().get(key).map(Self::of_def);
        kept.or_else(|| Hunted::get(key).map(Self::of_hunted))
    }
}

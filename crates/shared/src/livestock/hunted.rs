//! `Hunted`: animals hunted but never kept (wolves, woodland game), with only
//! what their carcasses give, meat and hide in the livestock table's style,
//! and their life stages if their young are met. Built in from `hunted.ron`.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::{Class, Hide, Livestock, Meat, Stages};
use crate::creature::CreatureKind;

/// The hunted animals built into the game, as written.
const BUILT_IN: &str = include_str!("hunted.ron");

static BUILT_IN_HUNTED: LazyLock<Vec<Hunted>> = LazyLock::new(|| {
    Hunted::read(BUILT_IN, Livestock::built_in())
        .unwrap_or_else(|error| panic!("the built-in hunted animals: {error}"))
});

/// One hunted animal. Saves and messages name it by `key`, like kept ones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hunted {
    /// Its id for good, never one a kept animal has.
    pub key: String,
    pub name: String,
    pub class: Class,
    pub kind: CreatureKind,
    /// Its life stages, if its young are ever met (Bestiary plan PR 6: deer,
    /// boar, foxes, hares); `None` for one always grown (wolves).
    #[serde(default)]
    pub stages: Option<Stages>,
    pub meat: Meat,
    #[serde(default)]
    pub hide: Option<Hide>,
}

impl Hunted {
    /// Every hunted animal built in.
    pub fn built_in() -> &'static [Self] {
        &BUILT_IN_HUNTED
    }

    /// The one with this key.
    pub fn get(key: &str) -> Option<&'static Self> {
        Self::built_in().iter().find(|hunted| hunted.key == key)
    }

    /// The one that is this kind.
    pub fn by_kind(kind: CreatureKind) -> Option<&'static Self> {
        Self::built_in().iter().find(|hunted| hunted.kind == kind)
    }

    /// The animals written in a RON file, each checked: keys and kinds
    /// neither twice nor a kept animal's, meat and hides as kept animals'.
    pub fn read(text: &str, kept: &Livestock) -> Result<Vec<Self>, String> {
        let all: Vec<Self> = ron::from_str(text).map_err(|error| error.to_string())?;
        for (at, one) in all.iter().enumerate() {
            let key = &one.key;
            let earlier = &all[..at];
            let taken = kept.get(key).is_some() || kept.by_kind(one.kind).is_some();
            if taken || earlier.iter().any(|e| e.key == *key || e.kind == one.kind) {
                return Err(format!("{key}: its key or kind is another's"));
            }
            if one.name.trim().is_empty() || one.class == Class::Insect {
                return Err(format!("{key}: no name, or an insect"));
            }
            one.meat.check().map_err(|e| format!("{key}: meat: {e}"))?;
            if let Some(stages) = &one.stages {
                stages.check().map_err(|e| format!("{key}: stages: {e}"))?;
            }
            if let Some(hide) = &one.hide {
                hide.check().map_err(|e| format!("{key}: hide: {e}"))?;
            }
        }
        Ok(all)
    }
}

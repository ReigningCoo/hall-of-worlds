//! `Grimoire`: every spell mobs may know on a server, by key. The game's own
//! come from `grimoire.ron`; a server's mods replace them by key or add more.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use super::{GrimoireSpell, Role};

/// The grimoire built into the game, as written.
const BUILT_IN: &str = include_str!("grimoire.ron");

static BUILT_IN_TABLE: LazyLock<Grimoire> = LazyLock::new(|| {
    let spells =
        Grimoire::read(BUILT_IN).unwrap_or_else(|error| panic!("the built-in grimoire: {error}"));
    let mut table = Grimoire::default();
    table.merge(spells);
    table
});

/// Every spell mobs may know, by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grimoire {
    by_key: BTreeMap<String, GrimoireSpell>,
}

impl Grimoire {
    /// The game's own grimoire.
    pub fn built_in() -> Self {
        BUILT_IN_TABLE.clone()
    }

    /// The game's own grimoire, shared, without a server's mods.
    pub fn built_in_ref() -> &'static Self {
        &BUILT_IN_TABLE
    }

    /// The spells written in a RON file (a list of `GrimoireSpell`s), each
    /// checked (`GrimoireSpell::check`): an error for a mod's author if any
    /// is wrong, or if one key is written twice.
    pub fn read(text: &str) -> Result<Vec<GrimoireSpell>, String> {
        let spells: Vec<GrimoireSpell> = ron::from_str(text).map_err(|error| error.to_string())?;
        for (at, spell) in spells.iter().enumerate() {
            spell.check()?;
            if spells[..at].iter().any(|before| before.key == spell.key) {
                return Err(format!("{} is written twice", spell.key));
            }
        }
        Ok(spells)
    }

    /// Adds these, each replacing the spell of its key. How many replaced one.
    pub fn merge(&mut self, spells: Vec<GrimoireSpell>) -> usize {
        spells
            .into_iter()
            .filter_map(|spell| self.by_key.insert(spell.key.clone(), spell))
            .count()
    }

    /// The spell of this key.
    pub fn get(&self, key: &str) -> Option<&GrimoireSpell> {
        self.by_key.get(key)
    }

    /// Every spell, by key.
    pub fn iter(&self) -> impl Iterator<Item = &GrimoireSpell> {
        self.by_key.values()
    }

    /// Every spell with this role, by key.
    pub fn with_role(&self, role: Role) -> impl Iterator<Item = &GrimoireSpell> {
        self.iter().filter(move |spell| spell.has(role))
    }

    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
}

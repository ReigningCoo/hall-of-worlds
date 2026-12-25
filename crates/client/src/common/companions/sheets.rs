//! What the server tells of the player's companions while a panel wants to
//! know (`CompanionAsk::Look` to `Unlook`): a companion's Character panel,
//! and the Repair panel with a hireling as its Worker. Each panel says whose
//! it wants; `companions/sheet` asks the server and hears it.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use shared::companion::{CompanionAsk, CompanionSheet};
use shared::id::Id;

/// Whose sheets are wanted, asked for and heard.
#[derive(Resource, Default)]
pub struct CompanionSheets {
    /// Whose each panel's form wants.
    wanted: BTreeMap<&'static str, Id>,
    asked: BTreeSet<Id>,
    heard: BTreeMap<Id, CompanionSheet>,
}

impl CompanionSheets {
    /// `form`'s panel wants to know of `who`, in place of whoever it did.
    pub fn want(&mut self, form: &'static str, who: Option<Id>) {
        match who {
            Some(who) => self.wanted.insert(form, who),
            None => self.wanted.remove(form),
        };
    }

    /// What the server last told of `who`, while a panel wants it.
    pub fn of(&self, who: Id) -> Option<&CompanionSheet> {
        self.heard.get(&who)
    }

    /// The server told this one.
    pub fn hear(&mut self, sheet: &CompanionSheet) {
        if self.asked.contains(&sheet.who) {
            self.heard.insert(sheet.who, sheet.clone());
        }
    }

    /// What to ask of the server now: those newly wanted that are `owned`
    /// told, and those no longer wanted told no more.
    pub fn asks(&mut self, owned: impl Fn(Id) -> bool) -> Vec<CompanionAsk> {
        let now: BTreeSet<Id> = (self.wanted.values().copied())
            .filter(|&who| owned(who))
            .collect();
        let new = now.difference(&self.asked).copied().map(CompanionAsk::Look);
        let old = self.asked.difference(&now).copied();
        let asks = new.chain(old.map(CompanionAsk::Unlook)).collect();
        self.heard.retain(|who, _| now.contains(who));
        self.asked = now;
        asks
    }

    /// The server has forgotten what was asked (left, or joined anew): asked
    /// again when wanted.
    pub fn forget(&mut self) {
        self.asked.clear();
        self.heard.clear();
    }
}

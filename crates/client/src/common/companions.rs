//! The player's own companions as the server last told them
//! (`CompanionNews::All` and `Changed`; companions plan PR 4): the
//! Companions panel, the Group panel's section and the menu of choices on a
//! companion read it. Stances' words and dropdown lines live here as both
//! panels show them. The companion whose Character panel is open, and the
//! stand-in ids of its grids, are `TheirGear` (`sheet.rs`); what the
//! server tells of one while a panel wants it is `CompanionSheets`.

use bevy::prelude::*;
use shared::companion::{Owned, Stance, Toggles};
use shared::id::Id;

mod sheet;
mod sheets;

pub use sheet::{OpenCompanionSheet, TheirGear};
pub use sheets::CompanionSheets;

#[derive(Resource, Clone, Debug, Default)]
pub struct OwnCompanions {
    /// Every companion the player owns, in the server's order.
    pub owned: Vec<Owned>,
}

impl OwnCompanions {
    /// One of them by its id.
    pub fn get(&self, id: Id) -> Option<&Owned> {
        self.owned.iter().find(|one| one.companion.id == id)
    }

    /// Holds a hireling to these toggles, as asked of the server.
    pub fn set_toggles(&mut self, id: Id, toggles: Toggles) {
        let one = self.owned.iter_mut().find(|one| one.companion.id == id);
        if let Some(one) = one {
            one.companion.toggles = toggles;
        }
    }

    /// Takes in one changed: replaced where it was, else added.
    pub fn change(&mut self, one: Owned) {
        let id = one.companion.id;
        match self.owned.iter_mut().find(|was| was.companion.id == id) {
            Some(was) => *was = one,
            None => self.owned.push(one),
        }
    }
}

/// On something standing for one of the player's own companions (its entry
/// down the left, `group`): what is held let go of on it is given to it to
/// eat, drink, read or learn (companions' home plan PR 7, `inventory`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TakesGiven {
    pub who: Id,
    pub kind: shared::companion::CompanionKind,
    pub creature: shared::creature::CreatureKind,
}

/// Opens (or raises) the Companions panel: the Group panel's Companions
/// button and the menu of choices' Companions.
#[derive(Message, Clone, Copy, Debug)]
pub struct OpenCompanionsPanel;

/// A stance as menus and panels name it.
pub fn stance_name(stance: Stance) -> &'static str {
    match stance {
        Stance::Follow => "Follow",
        Stance::Stay => "Stay here",
        Stance::GuardMe => "Guard me",
        Stance::Assist => "Assist",
        Stance::Free => "Free",
        Stance::Passive => "Passive",
    }
}

/// A stance's icon (`icon:` names), for the menu of choices.
pub fn stance_icon(stance: Stance) -> &'static str {
    match stance {
        Stance::Follow => "lorc/footprint",
        Stance::Stay => "lorc/anchor",
        Stance::GuardMe => "delapouite/roman-shield",
        Stance::Assist => "lorc/crossed-swords",
        Stance::Free => "delapouite/sword-brandish",
        Stance::Passive => "lorc/dove",
    }
}

/// What a stance has it do, for tips.
pub fn stance_tip(stance: Stance) -> &'static str {
    match stance {
        Stance::Follow => "Keeps to you, fighting as it would",
        Stance::Stay => "Stays where it is until told otherwise",
        Stance::GuardMe => "Fights only what attacks you",
        Stance::Assist => "Attacks whoever you attack",
        Stance::Free => "Fights whatever it would by itself",
        Stance::Passive => "Never fights: flees from harm",
    }
}

/// A stance's value in a dropdown (`stance_options`).
pub fn stance_value(stance: Stance) -> String {
    (Stance::ALL.iter().position(|&one| one == stance))
        .unwrap_or_default()
        .to_string()
}

/// Every stance as a dropdown's lines (value, words).
pub fn stance_options() -> Vec<(String, String)> {
    (Stance::ALL.iter())
        .map(|&stance| (stance_value(stance), stance_name(stance).to_owned()))
        .collect()
}

/// The stance a dropdown's value names.
pub fn stance_of(value: &str) -> Option<Stance> {
    let at = value.parse::<usize>().ok()?;
    Stance::ALL.get(at).copied()
}

#[cfg(test)]
mod tests;

//! `Chapter`: one tutorial quest as data: who gives it, its steps in order,
//! what is set out or handed over along the way, and its reward. Rewards are
//! Claude's suggestions for the owner to change (tutorial plan).

use crate::mob::Occupation;
use crate::spell::Spell;

use super::TUTORIAL_DISH;
use super::deed::{Deed, Whose};
use super::gift::Gift;
use super::quest::InnQuest;
use super::spell::given_spell;

/// One quest of the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chapter {
    pub quest: InnQuest,
    /// Who gives it and takes it back: Garrick for every one.
    pub giver: Occupation,
    /// Done one after another, each waiting for the one before.
    pub steps: Vec<TutorialStep>,
    /// Put into the chest in the player's own room when it is taken.
    pub chest: Vec<Gift>,
    /// Handed over by one of the staff when talked to for this quest.
    pub handout: Option<Handout>,
    /// Written into the player's spellbook when it is taken.
    pub spell: Option<Spell>,
    /// Given on handing it in.
    pub reward: Vec<Gift>,
}

/// One step: a deed done this many times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TutorialStep {
    pub deed: Deed,
    pub count: u32,
}

/// What one of the staff hands over when talked to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handout {
    pub by: Occupation,
    pub gifts: Vec<Gift>,
}

fn once(deed: Deed) -> TutorialStep {
    TutorialStep { deed, count: 1 }
}

impl InnQuest {
    /// This quest's data.
    pub fn chapter(self) -> Chapter {
        let dish = || TUTORIAL_DISH.to_string();
        let mut chapter = Chapter {
            quest: self,
            giver: Occupation::Innkeeper,
            steps: Vec::new(),
            chest: Vec::new(),
            handout: None,
            spell: None,
            reward: Vec::new(),
        };
        match self {
            Self::Welcome => {}
            // Nothing to do but ask him, so it is ready from the start.
            Self::BrokenGates => {}
            Self::Room => {
                chapter.chest = vec![
                    Gift::Item(crate::item::ItemKind::Belt),
                    Gift::Item(crate::item::ItemKind::Keyring),
                    Gift::Item(crate::item::ItemKind::Pouch),
                    Gift::Candles(2),
                ];
                // One taking a thing: the candles come out as one stack.
                let count = chapter.chest.len() as u32;
                chapter.steps = vec![TutorialStep {
                    deed: Deed::TookFromChest,
                    count,
                }];
            }
            Self::Cooking => {
                chapter.handout = Some(Handout {
                    by: Occupation::Cook,
                    gifts: vec![Gift::Eggs(4), Gift::Water(5), Gift::Recipe(dish())],
                });
                chapter.steps = vec![
                    once(Deed::TalkedTo(Occupation::Cook)),
                    once(Deed::ReadRecipe(dish())),
                    once(Deed::Cooked(dish())),
                    once(Deed::Ate(dish())),
                ];
                chapter.reward = vec![Gift::KitchenKnife];
            }
            Self::Ale => {
                chapter.steps = vec![
                    once(Deed::TalkedTo(Occupation::Barkeep)),
                    once(Deed::Bought),
                    once(Deed::Drank),
                ];
                // The tankard bought is theirs already.
                chapter.reward = vec![Gift::Waterskin];
            }
            Self::GivenSpell => {
                chapter.spell = Some(given_spell());
                chapter.steps = vec![once(Deed::Cast(Whose::Given))];
                // Owner, 2026-12-06: a Mana potion, as quest 5's.
                chapter.reward = vec![Gift::ManaPotion];
            }
            Self::OwnSpell => {
                chapter.steps = vec![once(Deed::Designed), once(Deed::Cast(Whose::Own))];
                chapter.reward = vec![Gift::ManaPotion];
            }
            Self::Hall => {
                chapter.steps = vec![
                    once(Deed::ReachedHall),
                    once(Deed::ThroughGate),
                    once(Deed::BackIn),
                ];
                chapter.reward = vec![Gift::Item(crate::item::ItemKind::HerbPouch)];
            }
            Self::Wild => {
                chapter.steps = vec![once(Deed::Picked)];
                chapter.reward = vec![Gift::Item(crate::item::ItemKind::MortarAndPestle)];
            }
        }
        chapter
    }
}

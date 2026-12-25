//! What is saved of a character's tutorial (tutorial plan PR 2): how far
//! they are through Garrick's quests (`shared::tutorial::TutorialBook`), the
//! same on every world, and whether its quest under way is followed under the
//! minimap. Missing from older saves, which load it empty.

use serde::{Deserialize, Serialize};
use shared::tutorial::{InnQuest, TutorialBook};

/// A character's tutorial as saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TutorialSave {
    #[serde(default)]
    pub book: TutorialBook,
    /// Its quest under way followed (in place of a town quest).
    #[serde(default)]
    pub tracked: bool,
    /// The room chest has been filled (`Chapter::chest`): only ever once, so
    /// giving up the Room quest and taking it again gives nothing more.
    #[serde(default)]
    pub chest_filled: bool,
    /// The quests whose handout (`Chapter::handout`) has been given: only ever
    /// once each, as the chest.
    #[serde(default)]
    pub handed_out: Vec<InnQuest>,
}

impl TutorialSave {
    /// As a new character's: nothing worth writing.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

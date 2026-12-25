//! Characters' copies of quests' dungeons (`SiteId::Quest`) among the saves:
//! finding and removing those left behind.

use shared::protocol::CharacterId;
use shared::quest::QuestId;

use super::{CharacterSave, SiteId, Storage};
use crate::saves::{LoadError, Save, SaveKey};

impl Storage {
    /// Every character's copies of quests' dungeons saved in this world.
    pub(crate) fn quest_copies(&self) -> Result<Vec<SiteId>, String> {
        match &self.queue {
            Some(queue) => queue.quest_copies(self.world),
            None => Ok(Vec::new()),
        }
    }

    /// Whether `character` has `quest` of this world's taken, or can't be read
    /// so may have.
    pub(crate) fn may_have_quest(&self, character: &CharacterId, quest: &QuestId) -> bool {
        match self.read_character(character) {
            Ok(Some(save)) => (save.worlds.get(&self.world))
                .is_some_and(|known| known.quests.taken.contains_key(quest)),
            Ok(None) => false,
            Err(_) => true,
        }
    }

    /// Deletes the character's copies in every world, by their save.
    pub(super) fn remove_quest_copies(&self, id: &CharacterId) {
        let (Some(queue), Ok(Some(save))) = (&self.queue, self.read_character(id)) else {
            return;
        };
        for (&world, known) in &save.worlds {
            for &quest in known.quests.dungeons.keys() {
                let character = *id;
                queue.remove(SaveKey::Site(world, SiteId::Quest { character, quest }));
            }
        }
    }

    /// A character's save as it is: a broken one is left where it is.
    fn read_character(&self, id: &CharacterId) -> Result<Option<CharacterSave>, LoadError> {
        let Some(queue) = &self.queue else {
            return Ok(None);
        };
        Ok(match queue.read(&SaveKey::Character(*id))? {
            Some(Save::Character(save)) => Some(save),
            _ => None,
        })
    }
}

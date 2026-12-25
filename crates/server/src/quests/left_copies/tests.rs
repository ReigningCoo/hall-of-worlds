use std::collections::BTreeMap;

use shared::id::Id;
use shared::poi::ChunkPos;
use shared::protocol::CharacterId;
use shared::quest::{QuestId, Slot};
use shared::world::WorldSeed;

use super::*;
use crate::storage::tests::TestFolder;
use crate::storage::{CharacterWorldSave, Everywhere, Progress, SiteSave};

const HERE: WorldSeed = WorldSeed::new(1);
const THERE: WorldSeed = WorldSeed::new(2);

fn quest(step: u8) -> QuestId {
    QuestId {
        town: ChunkPos { x: 4, y: -2 },
        slot: Slot::Artifact { step },
    }
}

fn copy(character: CharacterId, step: u8) -> SiteId {
    SiteId::Quest {
        character,
        quest: quest(step),
    }
}

/// What a character knows of a world where they have been in the dungeons of
/// quests 0 and 1, with only 0 still taken.
fn known() -> CharacterWorldSave {
    let mut known = CharacterWorldSave::default();
    let book = &mut known.quests;
    book.taken.insert(quest(0), Progress::default());
    book.dungeons.entry(quest(0)).or_default();
    book.dungeons.entry(quest(1)).or_default();
    known
}

#[test]
fn copies_whose_quest_has_ended_go_as_a_world_opens() {
    let folder = TestFolder::new();
    let storage = Storage::in_folder(&folder.0, HERE.id());
    let [kept, gone] = [1, 2].map(|n| CharacterId(Id::for_test(n)));
    let (known, others) = (known(), BTreeMap::new());
    storage.save_character(&kept, HERE.id(), &known, &others, Everywhere::default());
    let poi = SiteId::Poi(ChunkPos { x: 1, y: 1 });
    for site in [copy(kept, 0), copy(kept, 1), copy(gone, 0), poi] {
        storage.save_site(site, &SiteSave::default());
    }
    clear_left_copies(&storage);
    storage.finish_writing();
    assert_eq!(storage.quest_copies(), Ok(vec![copy(kept, 0)]));
    assert!(storage.load_site(poi).unwrap().is_some());
}

#[test]
fn a_copy_stays_while_its_character_cant_be_read() {
    let folder = TestFolder::new();
    let storage = Storage::in_folder(&folder.0, HERE.id());
    let who = CharacterId(Id::for_test(1));
    storage.save_site(copy(who, 0), &SiteSave::default());
    storage.finish_writing();
    let characters = folder.0.join("characters");
    std::fs::create_dir_all(&characters).unwrap();
    let file = characters.join(format!("{}.ron", who.0));
    std::fs::write(&file, "not a character").unwrap();
    clear_left_copies(&storage);
    assert_eq!(storage.quest_copies(), Ok(vec![copy(who, 0)]));
    assert!(file.exists(), "left where it is");
}

#[test]
fn a_deleted_characters_copies_go_from_every_world() {
    let folder = TestFolder::new();
    let here = Storage::in_folder(&folder.0, HERE.id());
    let there = here.for_world(THERE.id());
    let [who, other] = [1, 2].map(|n| CharacterId(Id::for_test(n)));
    let others = BTreeMap::from([(THERE.id(), known())]);
    here.save_character(&who, HERE.id(), &known(), &others, Everywhere::default());
    for storage in [&here, &there] {
        for site in [copy(who, 0), copy(who, 1), copy(other, 0)] {
            storage.save_site(site, &SiteSave::default());
        }
    }
    here.remove_character(&who);
    here.finish_writing();
    for storage in [&here, &there] {
        assert_eq!(storage.quest_copies(), Ok(vec![copy(other, 0)]));
    }
}

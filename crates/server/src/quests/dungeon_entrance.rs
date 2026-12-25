//! Hidden entrances to quests' own dungeons (owner): near the giver's town,
//! seen only by the quester while the quest is taken, as a poi of its own
//! in a chunk with none (`shared::quest::HIDDEN_KIND`), marked like any
//! quest poi and gone into from the world map as one.

use shared::poi::{ChunkPos, Poi, can_enter_from};
use shared::quest::{DungeonWay, Quest, QuestId};

use crate::connections::Client;

/// The hidden entrances of the quests the character has taken.
fn entrances(client: &Client) -> impl Iterator<Item = (QuestId, Poi)> + '_ {
    let book = &client.character.quests;
    (book.dungeons.iter())
        .filter(move |(id, _)| book.taken.contains_key(id))
        .filter_map(|(&id, stay)| stay.entrance.map(|poi| (id, poi)))
}

/// The hidden entrance in `chunk` of a quest the character has taken, if any.
pub(crate) fn entrance_in(client: &Client, chunk: ChunkPos) -> Option<(QuestId, Poi)> {
    entrances(client).find(|(_, poi)| poi.chunk == chunk)
}

/// Which quest's hidden entrance in `chunk` they are going into: the one they
/// are near, as two towns' quests may each have one there, else the first.
pub(crate) fn entrance_wanted(client: &Client, chunk: ChunkPos, width: i64) -> Option<QuestId> {
    let at = client.world_position();
    let near = |(_, poi): &(QuestId, Poi)| can_enter_from(poi, at, width);
    (entrances(client).filter(|(_, poi)| poi.chunk == chunk))
        .find(near)
        .or_else(|| entrance_in(client, chunk))
        .map(|(id, _)| id)
}

/// A hidden entrance of a quest the character has taken that they are near
/// enough on the world map to go into (`poi::can_enter_from`), if any.
pub(crate) fn entrance_near(client: &Client, width: i64) -> Option<QuestId> {
    let at = client.world_position();
    (entrances(client))
        .find(|(_, poi)| can_enter_from(poi, at, width))
        .map(|(id, _)| id)
}

/// On taking `quest`: a hidden entrance is noted on the character, so their
/// map shows it from now on (sent with its chunk, `world_map::chunk_message`).
pub(super) fn note_entrance(client: &mut Client, quest: &Quest) {
    let Some(dungeon) = quest.dungeon.filter(|d| d.way == DungeonWay::Hidden) else {
        return;
    };
    let stay = client
        .character
        .quests
        .dungeons
        .entry(quest.id)
        .or_default();
    stay.entrance = Some(dungeon.poi);
    client.unsaved = true;
}

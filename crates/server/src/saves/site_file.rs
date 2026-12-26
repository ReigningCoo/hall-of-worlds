//! The name of each site's save file, and finding quests' dungeons by theirs.

use std::path::Path;
use std::str::{FromStr, Split};
use std::{fs, io};

use shared::id::Id;
use shared::poi::ChunkPos;
use shared::protocol::CharacterId;
use shared::quest::{QuestId, Slot};

use crate::storage::SiteId;

pub(super) fn site_file_name(site: SiteId) -> String {
    match site {
        SiteId::Poi(chunk) => format!("poi_{}_{}.ron", chunk.x, chunk.y),
        SiteId::Dev {
            kind,
            seed,
            ruin: 0,
        } => format!("dev_{}_{seed}.ron", kind as usize),
        SiteId::Dev { kind, seed, ruin } => {
            format!("dev_{}_{seed}_ruin{ruin}.ron", kind as usize)
        }
        SiteId::DevArea(area) => format!("dev_area_{:016x}.ron", area.key()),
        // Never saved as a site: its file is the Saved Area's own.
        SiteId::Saved(key) => format!("saved_area_{key:016x}.ron"),
        SiteId::Wilderness => "wilderness.ron".into(),
        SiteId::Inn => "the_way_inn.ron".into(),
        SiteId::InnInstance(n) => format!("the_way_inn_{n}.ron"),
        SiteId::InnLower(n) => format!("the_way_inn_below_{n}.ron"),
        // Never saved as a site: kept with the character.
        SiteId::InnRoom(character) => format!("the_way_inn_room_{}.ron", character.0),
        SiteId::Quest { character, quest } => {
            let slot = match quest.slot {
                Slot::Giver {
                    building,
                    slot,
                    chain,
                } => format!("g{building}_{slot}_{chain}"),
                Slot::Feeder => "f".into(),
                Slot::Daily { building, day } => format!("d{building}_{day}"),
                Slot::Artifact { step } => format!("a{step}"),
                Slot::Bounty { camp } => format!("b{}_{}", camp.x, camp.y),
            };
            let town = quest.town;
            format!("quest_{}_{}_{}_{slot}.ron", character.0, town.x, town.y)
        }
    }
}

/// Every copy of a quest's dungeon saved in `folder`, a world's sites, in
/// order. None if there is no such folder.
pub(super) fn quest_copies_in(folder: &Path) -> Result<Vec<SiteId>, String> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("can't read {}: {error}", folder.display())),
    };
    let mut found = Vec::new();
    for entry in entries {
        let name = entry.map_err(|error| error.to_string())?.file_name();
        found.extend(name.to_str().and_then(quest_copy_named));
    }
    found.sort();
    Ok(found)
}

/// The quest's dungeon copy whose file is `file`, if it is one's.
fn quest_copy_named(file: &str) -> Option<SiteId> {
    let name = file.strip_prefix("quest_")?.strip_suffix(".ron")?;
    let mut parts = name.splitn(4, '_');
    let character = CharacterId(Id(uuid::Uuid::parse_str(parts.next()?).ok()?));
    let town = ChunkPos {
        x: parts.next()?.parse().ok()?,
        y: parts.next()?.parse().ok()?,
    };
    let slot = slot_named(parts.next()?)?;
    let quest = QuestId { town, slot };
    let site = SiteId::Quest { character, quest };
    // Only exactly as it is written.
    (site_file_name(site) == file).then_some(site)
}

/// The slot written as `name` in a file's name.
fn slot_named(name: &str) -> Option<Slot> {
    let (kind, numbers) = name.split_at_checked(1)?;
    let mut numbers = numbers.split('_');
    Some(match kind {
        "g" => Slot::Giver {
            building: next(&mut numbers)?,
            slot: next(&mut numbers)?,
            chain: next(&mut numbers)?,
        },
        "f" => Slot::Feeder,
        "d" => Slot::Daily {
            building: next(&mut numbers)?,
            day: next(&mut numbers)?,
        },
        "a" => Slot::Artifact {
            step: next(&mut numbers)?,
        },
        "b" => Slot::Bounty {
            camp: ChunkPos {
                x: next(&mut numbers)?,
                y: next(&mut numbers)?,
            },
        },
        _ => return None,
    })
}

fn next<T: FromStr>(numbers: &mut Split<'_, char>) -> Option<T> {
    numbers.next()?.parse().ok()
}

#[cfg(test)]
mod tests;

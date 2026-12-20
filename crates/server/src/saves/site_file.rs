//! The name of each site's save file.

use shared::quest::Slot;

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

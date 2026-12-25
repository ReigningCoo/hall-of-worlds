//! Answering a client's `SavedAreaAsk`: saving where they are, going into a
//! Saved Area, or listing them. Only the embedded server's own player may;
//! anyone else's list is empty, as Dev Area's panel asks for it on opening.

use shared::protocol::{SavedAreaAsk, SavedAreaNews, ServerMessage};
use shared::saved_area::SavedArea;

use super::enter::enter_saved;
use super::things::count;
use super::{capture, list, write};
use crate::ServerWorld;
use crate::connections::Client;

/// Answers `ask`; `false` if the client has gone.
pub(crate) fn answer_saved_area(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: SavedAreaAsk,
) -> bool {
    if !client.host {
        if ask == SavedAreaAsk::List {
            return tell(client, SavedAreaNews::List(Vec::new()));
        }
        return refused(client, "Saved Areas are only for single player".into());
    }
    match ask {
        SavedAreaAsk::Save {
            name,
            size,
            overwrite,
        } => match save(client, world, (&name, size), overwrite) {
            Ok(news) => {
                let listed = SavedAreaNews::List(list(&world.saved_areas.folder()));
                tell(client, news) && tell(client, listed)
            }
            Err(why) => refused(client, why),
        },
        SavedAreaAsk::Enter { name, mobs } => match enter_saved(client, world, &name, mobs) {
            Ok(welcome) => welcome,
            Err(why) => refused(client, why),
        },
        SavedAreaAsk::List => {
            let listed = list(&world.saved_areas.folder());
            tell(client, SavedAreaNews::List(listed))
        }
    }
}

/// Saves where the player is as `name`, and what was kept.
fn save(
    client: &Client,
    world: &mut ServerWorld,
    (name, size): (&str, u16),
    overwrite: bool,
) -> Result<SavedAreaNews, String> {
    let area = capture(client, world, name, size)?;
    write(&world.saved_areas.folder(), &area, overwrite)?;
    Ok(saved_news(&area))
}

/// What saving `area` kept.
pub(crate) fn saved_news(area: &SavedArea) -> SavedAreaNews {
    let mobs = area
        .levels
        .iter()
        .map(|level| level.mobs.len() as u32)
        .sum();
    let things = area.levels.iter().map(|level| count(&level.things)).sum();
    SavedAreaNews::Saved {
        name: area.name.clone(),
        levels: area.levels.len() as u32,
        mobs,
        things,
    }
}

fn tell(client: &Client, news: SavedAreaNews) -> bool {
    client.link.send(&ServerMessage::SavedArea(news))
}

fn refused(client: &Client, why: String) -> bool {
    tell(client, SavedAreaNews::Refused(why))
}

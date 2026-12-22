//! Going into a Saved Area: read fresh from its file, checked, made a site
//! (`SiteId::Saved`) whose levels start with the file's things and mobs, and
//! entered on its way in as a Dev Area is.

use std::sync::Arc;

use shared::saved_area::SavedArea;
use shared::site::{DevMobs, Exit, Site};

use super::super::dev_area::out_into_area;
use super::super::enter::dev_poi;
use super::super::{Arrival, enter_site};
use super::mobs::keep_mobs;
use super::read;
use super::things::save_of;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Loads the Saved Area `name` from its file and puts the player on its way
/// in, with its own mobs or `mobs` instead. `Err` with why it can't be (no
/// such file, it doesn't read, `SavedArea::check`'s faults), the player
/// left where they are; else whether the client is still welcome.
pub(crate) fn enter_saved(
    client: &mut Client,
    world: &mut ServerWorld,
    name: &str,
    mobs: DevMobs,
) -> Result<bool, String> {
    let mut area = read(&world.saved_areas.folder(), name)?;
    // What lies in it hasn't aged since it was saved.
    area.move_on_to(crate::quests::unix_now().max(0) as u64);
    let area = Arc::new(area);
    if let Err(faults) = Site::from_saved(area.clone()) {
        let faults: Vec<_> = faults.iter().take(5).map(ToString::to_string).collect();
        return Err(format!("{name} doesn't load: {}", faults.join("; ")));
    }
    let mobs = match mobs {
        DevMobs::Kind { kind, count } => DevMobs::Kind {
            kind,
            count: count.clamp(1, shared::site::MOST_DEV_MOBS),
        },
        mobs => mobs,
    };
    let id = SiteId::Saved(super::key_of(name));
    out_into_area(client, world, id);
    world.saved_areas.keep(area.clone(), mobs);
    if let Err(error) = world.open_site(id) {
        return Ok(client.refuse_for_saves(&error));
    }
    start_levels(world, id, &area, mobs);
    let poi = dev_poi(client, area.kind, area.seed);
    let arrival = Arrival::From(Exit::WorldMap);
    Ok(enter_site(client, world, poi, id, 0, arrival, false))
}

/// Every level's save starts as its file has it: its things, and its mobs
/// unless others were asked for.
fn start_levels(world: &mut ServerWorld, id: SiteId, area: &SavedArea, mobs: DevMobs) {
    let site = world.site_mut(id);
    for (index, level) in area.levels.iter().enumerate() {
        let index = index as u32;
        let mut save = save_of(&level.things);
        if mobs == DevMobs::Default {
            keep_mobs(area, index, &mut save);
        }
        site.levels.insert(index, save);
    }
}

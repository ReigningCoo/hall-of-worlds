//! Capturing the site a player is in as a Saved Area: every level, the one
//! they are on as it is live (changes, furniture put down, doors), the rest
//! with players' changes, each with its things and the mobs on it now.

use shared::mob::Floor;
use shared::poi::Poi;
use shared::relief::LevelGround;
use shared::saved_area::{SavedArea, SavedLevel};
use shared::site::{Site, SiteLevel};

use super::super::{DoorSite, VisitDoors, put_made_benches, set_doors};
use super::capture_wild::capture_wild;
use super::things::things_of;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Where the player is as a Saved Area named `name`: the site they are in,
/// or in the wilderness a square `size` cells across round them (0 for the
/// usual size, `capture_wild`); or why not (on the world map, in the Hall
/// or the inn). A site's levels nobody has used are as generated, with no
/// things; every level's mobs are made if they weren't, to be kept as they
/// stand.
pub(crate) fn capture(
    client: &Client,
    world: &mut ServerWorld,
    name: &str,
    size: u16,
) -> Result<SavedArea, String> {
    if !SavedArea::is_good_name(name) {
        return Err(format!(
            "{name:?} can't name a Saved Area: letters, digits, - and _ only"
        ));
    }
    let Some(visit) = &client.visit else {
        return Err(match client.character.hall {
            Some(_) => "the Hall of Worlds can't be saved".into(),
            None => "the world map can't be saved: go into a site".into(),
        });
    };
    if visit.is_wilderness() {
        let area = capture_wild(world, (visit.position(), visit.wild_area()), name, size)?;
        return checked(area);
    }
    let id = visit.id();
    if id.is_inn() || matches!(id, SiteId::InnRoom(_)) {
        return Err("The Way Inn can't be saved".into());
    }
    let (Some(site), Some(&poi)) = (visit.site(), visit.poi()) else {
        return Err("not in a site".into());
    };
    let site = site.clone();
    let mut area = SavedArea::new(name, site.kind());
    area.source = format!("{:?} {id:?}, seed {}", site.kind(), poi.seed.value());
    area.seed = poi.seed.value();
    area.ruin = site.ruin();
    area.basement = site.has_basement();
    for index in 0..site.levels() {
        let live = (visit.index() == index).then(|| (visit.level.clone(), visit.doors.clone()));
        let saved = capture_level(world, (id, poi, &site), index, live);
        area.levels.push(saved);
    }
    checked(area)
}

/// `area`, saved now, or what is wrong with it if it wouldn't load.
fn checked(mut area: SavedArea) -> Result<SavedArea, String> {
    area.saved_at = Some(crate::quests::unix_now().max(0) as u64);
    let faults = area.check();
    if !faults.is_empty() {
        let faults: Vec<_> = faults.iter().take(5).map(ToString::to_string).collect();
        return Err(format!("it wouldn't load: {}", faults.join("; ")));
    }
    Ok(area)
}

/// Level `index` as a Saved Area's: `live` (the level and doors the player
/// has) or made with players' changes, its heights, things and mobs.
fn capture_level(
    world: &mut ServerWorld,
    (id, poi, site): (SiteId, Poi, &Site),
    index: u32,
    live: Option<(SiteLevel, VisitDoors)>,
) -> SavedLevel {
    let (level, doors) = match live {
        Some(live) => live,
        None => level_with_changes(world, (id, &poi, site), index),
    };
    let ground = LevelGround::of_site(
        &world.wilderness.wild,
        &world.ground,
        (poi, site),
        index,
        &level,
    );
    world.populate((id, poi), Floor::of(site, index), &level, &ground);
    let stairs: Vec<_> = level.stairs.iter().map(|s| (s.x, s.y)).collect();
    let relief = ground.relief(&world.ground, &level.level, &stairs);
    let mut saved = SavedLevel::from_site_level(&level, relief.as_ref());
    if let Some(save) = world.site(id).levels.get(&index) {
        saved.things = things_of(save);
    }
    // Every door as it is now, rolled or left so, so none is rolled on loading.
    saved.things.doors = (doors.values())
        .map(|door| (door.key.at, door.door))
        .collect();
    saved.mobs = world.area_mobs((id, index));
    saved
}

/// Level `index` with players' changes and pieces made by hand, and its
/// doors as they are (their swings set on it).
fn level_with_changes(
    world: &mut ServerWorld,
    (id, poi, site): (SiteId, &Poi, &Site),
    index: u32,
) -> (SiteLevel, VisitDoors) {
    let mut level = site.level(index);
    if let Some(save) = world.site(id).levels.get(&index) {
        for (&(x, y), &cell) in &save.changes {
            level.level.set(x, y, cell);
        }
    }
    put_made_benches(world, id, index, &mut level);
    let door_site = DoorSite { id, index, poi };
    let bounds = level.level.bounds();
    let doors = set_doors(world, &door_site, &mut level.level, bounds, (0, 0));
    (level, doors)
}

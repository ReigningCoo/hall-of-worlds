//! Working out a wilderness chunk: its poi's site as the server has it, the
//! cutout made from it and its stairs as players see them.

use shared::mob::{Floor, Habitat, Lair, Spawn, site_spawns};
use shared::poi::{ChunkPos, Poi};
use shared::protocol::SeenStairs;
use shared::site::{
    BuildingLook, Exit, FieldLook, MadeLevels, Rect, Site, SiteLevel, StairsDirection,
};
use shared::wilderness::{ChunkPlan, Cutout, gates_of};

use super::super::levels::seen_stairs;
use super::arrival::FROM_STAIRS;
use crate::ServerWorld;
use crate::storage::SiteId;
use crate::wilderness::WildChunk;

/// A chunk of the wilderness, worked out again if it was let go of: a road
/// worked out since forgets the chunks near it (`Wilderness::add_road`), and
/// too many kept forgets them all. Anything reading a chunk after the window
/// was made (a later tick) goes through this.
pub(crate) fn wild_chunk(world: &mut ServerWorld, chunk: ChunkPos) -> Option<&WildChunk> {
    ensure_chunk(world, chunk);
    world.wilderness.chunk(chunk)
}

/// Makes sure the server has worked out a chunk of the wilderness.
pub(in crate::sites) fn ensure_chunk(world: &mut ServerWorld, chunk: ChunkPos) {
    if world.wilderness.chunk(chunk).is_some() {
        return;
    }
    let poi = world.pois.in_chunk(chunk);
    let site = poi.and_then(|poi| site_as_saved(world, &poi));
    let maps = &world.wilderness;
    let roads = maps.roads_near(chunk);
    let gates = gates_of(&maps.wild, &world.pois);
    let plan = ChunkPlan::new(&maps.wild, chunk, poi.zip(site.as_ref()), &gates, &roads);
    let (mut stairs, mut buildings, mut fields) = (Vec::new(), Vec::new(), Vec::new());
    let mut walls = Vec::new();
    let (mut entrance, mut town, mut spawns) = (None, Vec::new(), Vec::new());
    let (mut herbs, mut fruit, mut vegetables) = (Vec::new(), Vec::new(), Vec::new());
    let mut fungi = Vec::new();
    let (mut only_level, mut find_spot) = (false, None);
    let border = plan.cutout().map(Cutout::border).unwrap_or_default();
    let flats = plan
        .cutout()
        .map(|c| c.flats(&world.ground))
        .unwrap_or_default();
    if let (Some(cutout), Some(site)) = (plan.cutout(), &site) {
        let levels = MadeLevels::new(site);
        let first = levels.level(0);
        stairs = cutout_stairs(cutout, &levels);
        entrance = entrance_of(cutout, first);
        if let Some(offset) = cutout.offset() {
            (buildings, fields) = looks(first, offset);
            walls = first.walls.iter().map(|wall| wall.moved(offset)).collect();
            town.clone_from(&first.buildings);
            let land = world.habitat_of_poi(cutout.poi());
            spawns = first_level_mobs(cutout.poi(), (first, Floor::of(site, 0)), offset, land);
            only_level = site.levels() == 1;
            if only_level {
                let poi = *cutout.poi();
                let stairs: Vec<_> = first.stairs.iter().map(|s| (s.x, s.y)).collect();
                let on = (&first.level, &stairs[..]);
                find_spot = crate::quests::find_spot(&poi, on);
                let boss = crate::entities::boss_spawn(world, &poi, (0, 1), on);
                spawns.extend(boss.map(|spawn| moved_spawn(spawn, offset)));
            }
            let plants = crate::sites::site_plants(world, (cutout.poi(), site), 0, first);
            let moved = |(x, y): (i64, i64)| (x + offset.0, y + offset.1);
            herbs = (plants.herbs.into_iter())
                .map(|(at, patch)| (moved(at), patch))
                .collect();
            fruit = (plants.fruit.into_iter())
                .map(|(at, plant)| (moved(at), plant))
                .collect();
            vegetables = (plants.vegetables.into_iter())
                .map(|(at, plant)| (moved(at), plant))
                .collect();
            fungi = (plants.fungi.into_iter())
                .map(|(at, patch)| (moved(at), patch))
                .collect();
            if let Some(poi) = &poi {
                crate::sites::stock_set_in_cellar(world, poi, site, first, offset);
                let id = SiteId::Poi(poi.chunk);
                crate::sites::stock_benches(world, (id, poi), 0, first);
                crate::sites::furnishings::stock_furnishings(world, (id, poi), site, 0, first);
            }
        }
    }
    world.wilderness.keep_chunk(WildChunk {
        plan,
        stairs,
        buildings,
        fields,
        walls,
        town,
        spawns,
        border,
        flats,
        entrance,
        herbs,
        fruit,
        vegetables,
        fungi,
        only_level,
        find_spot,
    });
}

/// Where exploring from a cutout's poi arrives: its first level's entrance
/// from the world map, or `FROM_STAIRS` south of the way down into a site
/// entered from above.
fn entrance_of(cutout: &Cutout, first: &SiteLevel) -> Option<(i64, i64)> {
    match cutout.offset() {
        Some((ox, oy)) => first.arrival(Exit::WorldMap).map(|(x, y)| (x + ox, y + oy)),
        None => cutout.stairs().first().map(|s| (s.x, s.y + FROM_STAIRS)),
    }
}

/// Who lives on a site's first level, as its own visit makes them, moved by
/// `offset` into the wilderness.
fn first_level_mobs(
    poi: &Poi,
    (first, floor): (&SiteLevel, Floor),
    offset: (i64, i64),
    land: Habitat,
) -> Vec<Spawn> {
    let stairs: Vec<_> = first.stairs.iter().map(|s| (s.x, s.y)).collect();
    let made = site_spawns(poi.seed, Lair::of(poi, floor), first, &stairs, land);
    made.into_iter()
        .map(|spawn| moved_spawn(spawn, offset))
        .collect()
}

/// A mob of a site's level, moved by `offset` into the wilderness.
fn moved_spawn(spawn: Spawn, (ox, oy): (i64, i64)) -> Spawn {
    Spawn {
        position: (spawn.position.0 + ox, spawn.position.1 + oy),
        ..spawn
    }
}

/// A site's first level's town buildings and farm fields, moved by `offset`.
fn looks(first: &SiteLevel, (ox, oy): (i64, i64)) -> (Vec<BuildingLook>, Vec<FieldLook>) {
    let moved = |rect: Rect| Rect {
        x: rect.x + ox,
        y: rect.y + oy,
        ..rect
    };
    let buildings = first
        .buildings
        .iter()
        .map(|building| BuildingLook {
            rects: building.look.rects.iter().copied().map(moved).collect(),
            door: (building.look.door.0 + ox, building.look.door.1 + oy),
            ..building.look.clone()
        })
        .collect();
    let fields = first
        .fields
        .iter()
        .map(|field| field.moved((ox, oy)))
        .collect();
    (buildings, fields)
}

/// A poi's site made with the generator version saved with it (the current one
/// if nobody has been in), without starting a save for it.
pub(in crate::sites) fn site_as_saved(world: &mut ServerWorld, poi: &Poi) -> Option<Site> {
    let id = SiteId::Poi(poi.chunk);
    let generator = crate::sites::site_generator(world, poi);
    let version = match world.sites.get(&id) {
        Some(save) => save.version,
        None => match world.storage.load_site(id) {
            Ok(Some(save)) => {
                let version = save.version;
                world.sites.insert(id, save);
                version
            }
            _ => generator.version(),
        },
    };
    Site::with_generator(poi.kind, poi.seed, version, generator)
        .or_else(|| Site::with_generator(poi.kind, poi.seed, generator.version(), generator))
}

/// A cutout's stairs as players see them: the site's first level's, moved, or
/// the way down into a site entered from above, built as the stairs it arrives
/// at.
fn cutout_stairs(cutout: &Cutout, levels: &MadeLevels) -> Vec<SeenStairs> {
    let first = levels.level(0);
    match cutout.offset() {
        Some((ox, oy)) => cutout
            .stairs()
            .iter()
            .map(|&stairs| {
                let own = shared::site::Stairs {
                    x: stairs.x - ox,
                    y: stairs.y - oy,
                    ..stairs
                };
                SeenStairs {
                    x: stairs.x,
                    y: stairs.y,
                    ..seen_stairs(levels, 0, &first.level, own)
                }
            })
            .collect(),
        None => {
            let below = first.stairs.iter().find(|s| s.to == Exit::WorldMap);
            let Some(&below) = below else {
                return Vec::new();
            };
            let seen = seen_stairs(levels, 0, &first.level, below);
            cutout
                .stairs()
                .iter()
                .map(|stairs| SeenStairs {
                    x: stairs.x,
                    y: stairs.y,
                    direction: StairsDirection::Down,
                    ..seen
                })
                .collect()
        }
    }
}

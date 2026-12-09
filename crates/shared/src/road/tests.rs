use super::*;
use crate::poi::{Poi, PoiKind};
use crate::rng::Seed;
use crate::surface::Surface;

// The client's fixed world, 26634 points wide.
fn world() -> WorldParams {
    WorldParams::from_seed(Seed::new(12345))
}

fn map() -> PoiMap {
    PoiMap::new(&world(), world().seed.derive("pois"))
}

/// An area of about 12 by 12 chunks, a little more than a player is sent.
const AREA: ((i64, i64), (i64, i64)) = ((0, -400), (800, 400));

#[test]
fn the_smaller_town_decides_the_kind() {
    use PoiKind::*;
    assert_eq!(RoadKind::between(Hamlet, City), Some(RoadKind::Path));
    assert_eq!(RoadKind::between(City, Village), Some(RoadKind::Track));
    assert_eq!(RoadKind::between(Town, City), Some(RoadKind::Road));
    assert_eq!(RoadKind::between(City, City), Some(RoadKind::Highway));
    assert_eq!(RoadKind::between(City, Castle), None);
    assert!(RoadKind::Highway > RoadKind::Path);
}

#[test]
fn an_area_has_some_roads_and_each_joins_two_towns_in_range() {
    let (pois, roads) = (map(), Roads::new(&world()));
    let links = roads.links_in_area(&pois, AREA.0, AREA.1);
    assert!(links.len() >= 3, "{links:?}");
    for (link, kind) in &links {
        let (a, b) = (
            pois.in_chunk(link.a).unwrap(),
            pois.in_chunk(link.b).unwrap(),
        );
        assert!(link.a < link.b);
        let between = RoadKind::between(a.kind, b.kind).or(RoadKind::spur(a.kind, b.kind));
        assert_eq!(between, Some(*kind));
        let east = (b.x - a.x).rem_euclid(pois.width());
        let east = east.min(pois.width() - east);
        assert!(east.pow(2) + (b.y - a.y).pow(2) <= RANGE * RANGE);
    }
}

#[test]
fn links_dont_depend_on_the_area_asked_about() {
    let (pois, roads) = (map(), Roads::new(&world()));
    let whole = roads.links_in_area(&pois, AREA.0, AREA.1);
    // Each half finds only links the whole does, and together all of them.
    let west = roads.links_in_area(&pois, AREA.0, (400, AREA.1.1));
    let east = roads.links_in_area(&pois, (401, AREA.0.1), AREA.1);
    for link in west.iter().chain(&east) {
        assert!(whole.contains(link), "{link:?}");
    }
    for link in &whole {
        assert!(west.contains(link) || east.contains(link), "{link:?}");
    }
    // The same links a planet's width away.
    let width = pois.width();
    let shifted = roads.links_in_area(
        &pois,
        (AREA.0.0 + width, AREA.0.1),
        (AREA.1.0 + width, AREA.1.1),
    );
    assert_eq!(shifted, whole);
}

#[test]
fn roads_are_steps_over_dry_land_from_town_to_town() {
    let world = world();
    let (pois, roads, surface) = (map(), Roads::new(&world), Surface::new(&world));
    let mut made = 0;
    for (link, kind) in roads.links_in_area(&pois, AREA.0, AREA.1) {
        let Some(road) = roads.road(&pois, link) else {
            continue;
        };
        made += 1;
        assert_eq!(road.kind, kind);
        let (a, b) = (
            pois.in_chunk(link.a).unwrap(),
            pois.in_chunk(link.b).unwrap(),
        );
        assert_eq!(road.points[0], (a.x, a.y));
        let last = *road.points.last().unwrap();
        assert_eq!((last.0.rem_euclid(pois.width()), last.1), (b.x, b.y));
        for pair in road.points.windows(2) {
            let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
            assert!(dx.abs() <= 1 && dy.abs() <= 1 && (dx, dy) != (0, 0));
        }
        for &(x, y) in &road.points {
            assert!(surface.sample(x, y).height > world.high_water(), "{x}, {y}");
        }
    }
    assert!(made >= 2, "{made}");
}

// Golden values: if these change, every world's roads move, and
// `ROAD_VERSION` must go up.
#[test]
fn golden_roads() {
    let (pois, roads) = (map(), Roads::new(&world()));
    let found: Vec<_> = roads
        .links_in_area(&pois, AREA.0, AREA.1)
        .into_iter()
        .take(3)
        .map(|(link, kind)| {
            let points = roads.road(&pois, link).map(|road| road.points);
            let summary = points.map(|points| (points.len(), points[points.len() / 2]));
            (link.a.x, link.a.y, link.b.x, link.b.y, kind, summary)
        })
        .collect();
    assert_eq!(format!("{found:?}"), GOLDEN_ROADS);
}

const GOLDEN_ROADS: &str = "[(1, -4, 2, -10, Path, Some((376, (129, -429)))), (1, -4, 2, -5, Path, Some((33, (130, -257)))), (1, -4, 2, -4, Path, Some((44, (123, -219))))]";

#[test]
fn a_step_counts_along_a_road_either_way_and_round_the_planet_but_not_across_it() {
    let link = RoadLink::new(ChunkPos { x: 0, y: 0 }, ChunkPos { x: 1, y: 0 });
    let road = |kind, points: Vec<(i64, i64)>| Road { link, kind, points };
    let mut steps = RoadSteps::new(100);
    steps.add(&road(
        RoadKind::Path,
        vec![(98, 5), (99, 5), (100, 5), (101, 6)],
    ));
    assert_eq!(steps.kind_of((98, 5), (99, 5)), Some(RoadKind::Path));
    assert_eq!(steps.kind_of((99, 5), (98, 5)), Some(RoadKind::Path));
    // Past the planet's edge, on any copy of it.
    assert_eq!(steps.kind_of((99, 5), (0, 5)), Some(RoadKind::Path));
    assert_eq!(steps.kind_of((-1, 5), (0, 5)), Some(RoadKind::Path));
    // Two of its points that aren't one after the other: crossing, not along.
    assert_eq!(steps.kind_of((99, 5), (1, 6)), None);
    assert_eq!(steps.kind_of((98, 5), (98, 6)), None);
    // Where a larger road shares a step, it counts.
    steps.add(&road(RoadKind::Highway, vec![(99, 5), (100, 5)]));
    assert_eq!(steps.kind_of((99, 5), (0, 5)), Some(RoadKind::Highway));
    steps.add(&road(RoadKind::Track, vec![(99, 5), (100, 5)]));
    assert_eq!(steps.kind_of((99, 5), (0, 5)), Some(RoadKind::Highway));
}

#[test]
fn larger_roads_are_faster_up_to_twice_open_land() {
    let speeds = RoadKind::ALL.map(RoadKind::speed_percent);
    assert_eq!(speeds, [125, 150, 175, FASTEST_PERCENT]);
    assert_eq!(FASTEST_PERCENT, 200);
}

/// A town's sides face every town the network joins it to, and only those.
#[test]
fn town_sides_face_the_towns_joined() {
    let (pois, roads) = (map(), Roads::new(&world()));
    // Spurs to clue pois never count: only links between towns.
    let links: Vec<_> = roads
        .links_in_area(&pois, AREA.0, AREA.1)
        .into_iter()
        .filter(|(link, _)| {
            [link.a, link.b]
                .iter()
                .all(|&chunk| pois.in_chunk(chunk).unwrap().kind.is_town())
        })
        .collect();
    let towns: Vec<_> = pois
        .in_area(AREA.0, AREA.1)
        .into_iter()
        .filter(|poi| poi.kind.is_town())
        .collect();
    assert!(towns.len() >= 3);
    let mut with_sides = 0;
    for town in &towns {
        let sides = town_sides(&pois, town);
        let mut expected = [false; 4];
        for (link, _) in &links {
            let other = if link.a == town.chunk {
                link.b
            } else if link.b == town.chunk {
                link.a
            } else {
                continue;
            };
            let other = pois.in_chunk(other).unwrap();
            let (dx, dy) = (other.x - town.x, other.y - town.y);
            let side = if dx.abs() > dy.abs() {
                if dx > 0 { 1 } else { 3 }
            } else if dy > 0 {
                2
            } else {
                0
            };
            expected[side] = true;
        }
        assert_eq!(sides, expected, "{town:?}");
        with_sides += usize::from(sides.contains(&true));
    }
    assert!(with_sides >= 2);
    let not_a_town = pois
        .in_area(AREA.0, AREA.1)
        .into_iter()
        .find(|p| !p.kind.is_town());
    assert_eq!(town_sides(&pois, &not_a_town.unwrap()), [false; 4]);
}

#[test]
fn clue_pois_build_roads_as_towns_of_their_size() {
    use PoiKind::*;
    assert_eq!(RoadKind::of_clue(StonePyramid), Some(RoadKind::Path));
    assert_eq!(RoadKind::of_clue(SandPyramid), Some(RoadKind::Path));
    assert_eq!(RoadKind::of_clue(StoneTower), Some(RoadKind::Track));
    assert_eq!(RoadKind::of_clue(WoodenTower), Some(RoadKind::Track));
    assert_eq!(RoadKind::of_clue(Castle), Some(RoadKind::Road));
    assert_eq!(RoadKind::of_clue(Fort), Some(RoadKind::Road));
    assert_eq!(RoadKind::of_clue(Town), None);
    assert_eq!(RoadKind::of_clue(Crypt), None);
    // The smaller of the two decides, either way round.
    assert_eq!(RoadKind::spur(Castle, City), Some(RoadKind::Road));
    assert_eq!(RoadKind::spur(Hamlet, Fort), Some(RoadKind::Path));
    assert_eq!(RoadKind::spur(StoneTower, Town), Some(RoadKind::Track));
    assert_eq!(RoadKind::spur(Castle, Fort), None);
    assert_eq!(RoadKind::spur(Town, City), None);
}

/// A larger area, for finding every kind of clue poi.
const WIDE: ((i64, i64), (i64, i64)) = ((0, -1600), (3200, 1600));

#[test]
fn each_clue_poi_gets_one_spur_to_its_nearest_town_in_range() {
    let (pois, roads) = (map(), Roads::new(&world()));
    let links = roads.links_in_area(&pois, WIDE.0, WIDE.1);
    let mut kinds = std::collections::BTreeSet::new();
    let mut lonely = 0;
    for clue in pois.in_area(WIDE.0, WIDE.1) {
        let Some(own) = RoadKind::of_clue(clue.kind) else {
            continue;
        };
        let spurs: Vec<_> = links
            .iter()
            .filter(|(link, _)| link.a == clue.chunk || link.b == clue.chunk)
            .collect();
        let near = |p: &Poi| (p.x - clue.x).pow(2) + (p.y - clue.y).pow(2);
        let nearest = pois
            .in_area(
                (clue.x - RANGE, clue.y - RANGE),
                (clue.x + RANGE, clue.y + RANGE),
            )
            .into_iter()
            .filter(|p| p.kind.is_town() && near(p) <= RANGE * RANGE)
            .min_by_key(|p| (near(p), p.chunk));
        let Some(town) = nearest else {
            assert!(spurs.is_empty(), "{clue:?} has no town in range");
            lonely += 1;
            continue;
        };
        assert_eq!(spurs.len(), 1, "{clue:?}: {spurs:?}");
        let (link, kind) = spurs[0];
        assert_eq!(*link, RoadLink::new(clue.chunk, town.chunk));
        assert_eq!(*kind, own.min(RoadKind::of_town(town.kind).unwrap()));
        kinds.insert(own);
        // Routed like any road, ending at the clue poi.
        if let Some(road) = roads.road(&pois, *link) {
            let ends = [road.points[0], *road.points.last().unwrap()];
            assert!(
                ends.iter()
                    .any(|&(x, y)| (x.rem_euclid(pois.width()), y) == (clue.x, clue.y)),
                "{clue:?}"
            );
        }
    }
    // Pyramids, towers and castles or forts all seen with spurs, and some
    // clue poi with no town in range.
    assert_eq!(kinds.len(), 3, "{kinds:?}");
    assert!(lonely > 0);
}

#[test]
fn towns_own_links_are_the_network_alone() {
    let (pois, roads) = (map(), Roads::new(&world()));
    let towns_only: Vec<_> = roads
        .links_in_area(&pois, AREA.0, AREA.1)
        .into_iter()
        .filter(|(link, _)| {
            [link.a, link.b]
                .iter()
                .all(|&chunk| pois.in_chunk(chunk).unwrap().kind.is_town())
        })
        .collect();
    assert_eq!(towns_only, network::links_in_area(&pois, AREA.0, AREA.1));
}

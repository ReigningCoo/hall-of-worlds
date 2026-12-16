//! Exploring from a poi arrives outside it, and the client is told which
//! poi's cutout the player stands in as it changes.

use shared::id::Id;
use shared::map_mark::{MapMark, MarkColour, MarkIcon};
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::site::{Exit, Generator, Site};
use shared::wilderness::{ChunkPlan, Cutout};

use super::arrival::{FROM_STAIRS, arrival};
use crate::connections::tests::TestClient;

/// The first chunk near the start whose cutout `wanted` picks.
fn cutout_near_start(test: &TestClient, wanted: impl Fn(&Cutout) -> bool) -> Cutout {
    let world = &test.world;
    let (x, y) = test.client.world_position();
    let start = world.pois.chunk_at(x, y);
    (0..16)
        .flat_map(|ring| (-ring..=ring).flat_map(move |dy| (-ring..=ring).map(move |dx| (dx, dy))))
        .map(|(dx, dy)| shared::poi::ChunkPos {
            x: start.x + dx,
            y: start.y + dy,
        })
        .map(|chunk| ChunkPlan::with_new_site(&world.wilderness.wild, &world.pois, chunk))
        .find_map(|plan| plan.cutout().filter(|cutout| wanted(cutout)).cloned())
        .expect("such a poi near the start")
}

/// Explores from the cutout's poi: where the player arrives, and what the
/// client is told of the poi they stand in.
fn explore_from(test: &mut TestClient, cutout: &Cutout) -> ((i64, i64), Option<PoiKind>) {
    test.client.character.world_position = (cutout.poi().x, cutout.poi().y);
    let answers = test.send(&[ClientMessage::Down]);
    let told = answers.iter().find_map(|answer| match answer {
        ServerMessage::InPoi { kind, .. } => Some(*kind),
        _ => None,
    });
    let at = test.client.visit.as_ref().expect("exploring").position();
    (at, told.expect("told which poi"))
}

fn is_cave(cutout: &Cutout) -> bool {
    matches!(Generator::for_poi(cutout.poi().kind), Generator::Cave(_))
}

#[test]
fn exploring_from_a_building_arrives_at_its_entrance() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| {
        cutout.offset().is_some()
            && Site::new(cutout.poi().kind, cutout.poi().seed).is_building()
            && Generator::for_site(
                cutout.poi().kind,
                cutout.poi().seed,
                cutout.poi().desert,
                [false; 4],
            )
            .ruin()
                == 0
    });
    let (ox, oy) = cutout.offset().unwrap();
    let site = Site::new(cutout.poi().kind, cutout.poi().seed);
    let (ex, ey) = site.level(0).arrival(Exit::WorldMap).unwrap();
    let (at, told) = explore_from(&mut test, &cutout);
    assert_eq!(at, (ex + ox, ey + oy));
    assert_eq!(told, Some(cutout.poi().kind));
}

#[test]
fn exploring_from_a_way_down_arrives_beside_it_and_walking_off_is_told() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| cutout.offset().is_none());
    let stairs = cutout.stairs()[0];
    let (at, told) = explore_from(&mut test, &cutout);
    assert_eq!(at, (stairs.x, stairs.y + FROM_STAIRS));
    assert_eq!(told, Some(cutout.poi().kind));
    // South, out of the clearing: told once, on the step out.
    let answers = test.steps(&[(0, 1), (0, 1), (0, 1)]);
    let told: Vec<_> = answers
        .iter()
        .filter(|answer| matches!(answer, ServerMessage::InPoi { .. }))
        .collect();
    assert_eq!(
        told,
        [&ServerMessage::InPoi {
            kind: None,
            name: None
        }]
    );
}

#[test]
fn exploring_from_a_cave_mouth_arrives_outside_its_hill() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| cutout.offset().is_some() && is_cave(cutout));
    let (at, told) = explore_from(&mut test, &cutout);
    assert!(!cutout.contains(at.0, at.1), "{at:?} is in the hill");
    assert_eq!(told, None);
    let (min_x, min_y, width, height) = cutout.level().bounds();
    assert!((min_x..min_x + width).contains(&at.0) && (min_y..min_y + height).contains(&at.1));
}

#[test]
fn going_into_a_town_teaches_its_name_for_the_world_map() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| cutout.poi().kind.is_town());
    let poi = *cutout.poi();
    let named = |answers: &[ServerMessage]| {
        answers.iter().find_map(|answer| match answer {
            ServerMessage::WorldChunk(sent) if sent.chunk == poi.chunk => Some(sent.name.clone()),
            _ => None,
        })
    };
    // Seen from the world map first: known of, but not by name.
    let answers = test.send(&[ClientMessage::DevTeleport { x: poi.x, y: poi.y }]);
    assert_eq!(named(&answers).flatten(), None);
    let known = test.client.character.pois.get(&poi.chunk);
    assert!(!known.is_some_and(|known| known.knows_name()));
    let answers = test.send(&[ClientMessage::Down]);
    let told = answers.iter().find_map(|answer| match answer {
        ServerMessage::InPoi { name, .. } => Some(name.clone()),
        _ => None,
    });
    let name = told.flatten().expect("the town named inside");
    assert_eq!(named(&answers), Some(Some(name)));
    assert!(test.client.character.pois[&poi.chunk].named);
}

#[test]
fn going_into_a_castle_or_fort_teaches_its_name_too() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| {
        matches!(cutout.poi().kind, PoiKind::Castle | PoiKind::Fort)
    });
    let poi = *cutout.poi();
    test.send(&[ClientMessage::DevTeleport { x: poi.x, y: poi.y }]);
    let answers = test.send(&[ClientMessage::Down]);
    let sent = answers.iter().find_map(|answer| match answer {
        ServerMessage::WorldChunk(sent) if sent.chunk == poi.chunk => sent.name.clone(),
        _ => None,
    });
    let name = sent.expect("the chunk sent again with its name");
    assert!(
        name.starts_with("Castle ") || name.starts_with("Fort "),
        "{name}"
    );
    assert!(test.client.character.pois[&poi.chunk].named);
}

/// A land point a long way from the cutout's poi but still near enough to go
/// into it, outside its cutout: where the player stands for the marks' tests.
fn beside_poi(test: &TestClient, cutout: &Cutout) -> (i64, i64) {
    let world = &test.world;
    let poi = cutout.poi();
    let offsets = (-10..=10).flat_map(|dy| (-10..=10).map(move |dx| (dx, dy)));
    offsets
        .filter(|&(dx, dy)| (64..=100).contains(&(dx * dx + dy * dy)))
        .map(|(dx, dy)| (poi.x + dx, poi.y + dy))
        .find(|&(x, y)| {
            let (cx, cy) = world.wilderness.wild.centre_of(x, y);
            world.ground.elevation(x, y, world.conditions()).is_some() && !cutout.contains(cx, cy)
        })
        .expect("land beside the poi")
}

fn mark_at(at: (i64, i64)) -> MapMark {
    MapMark {
        id: Id::for_test(1),
        at,
        icon: MarkIcon::Bag,
        colour: MarkColour::White,
        auto: true,
        pile: None,
    }
}

/// Where Down from `point` would arrive with `marks`.
fn arrival_with(test: &mut TestClient, point: (i64, i64), marks: Vec<MapMark>) -> (i64, i64) {
    test.client.character.world_position = point;
    test.client.character.marks = marks;
    arrival(&test.client, &mut test.world)
}

#[test]
fn exploring_near_a_poi_arrives_at_a_nearer_mark() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| cutout.offset().is_some());
    let point = beside_poi(&test, &cutout);
    let mark = test.world.wilderness.wild.centre_of(point.0, point.1);
    assert_eq!(arrival_with(&mut test, point, vec![mark_at(mark)]), mark);
    let answers = test.send(&[ClientMessage::Down]);
    let told = answers.iter().find_map(|answer| match answer {
        ServerMessage::InPoi { kind, .. } => Some(*kind),
        _ => None,
    });
    assert_eq!(told, Some(None));
    let at = test.client.visit.as_ref().expect("exploring").position();
    assert!(!cutout.contains(at.0, at.1), "{at:?} is in the poi");
}

#[test]
fn a_mark_further_than_the_poi_is_passed_by() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| cutout.offset().is_some());
    let point = beside_poi(&test, &cutout);
    let poi = *cutout.poi();
    let without = arrival_with(&mut test, point, vec![]);
    // As far again on the other side of the player.
    let far = (2 * point.0 - poi.x, 2 * point.1 - poi.y);
    let mark = test.world.wilderness.wild.centre_of(far.0, far.1);
    assert_eq!(arrival_with(&mut test, point, vec![mark_at(mark)]), without);
}

#[test]
fn a_mark_as_near_as_the_poi_is_passed_by() {
    let mut test = TestClient::new();
    let cutout = cutout_near_start(&test, |cutout| cutout.offset().is_some());
    let point = beside_poi(&test, &cutout);
    let poi = *cutout.poi();
    let without = arrival_with(&mut test, point, vec![]);
    let mark = test.world.wilderness.wild.centre_of(poi.x, poi.y);
    assert_eq!(arrival_with(&mut test, point, vec![mark_at(mark)]), without);
}

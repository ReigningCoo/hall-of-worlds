//! Worlds' secrets: which worlds have one, that it lasts, and that it is
//! never shown or sent.

use shared::poi::{Poi, PoiMap};
use shared::protocol::ServerMessage;
use shared::world::{WorldParams, WorldSecret, WorldSeed};

use crate::ServerWorld;
use crate::connections::tests::TestClient;
use crate::storage::tests::TestFolder;
use crate::storage::{Storage, WorldSave};

/// Every new saved world's in tests.
pub(super) const SECRET: u64 = 0x5ec7_e75e_c7e7_5ec7;

const SEED: WorldSeed = WorldSeed::new(1);

fn open(folder: &TestFolder) -> Result<ServerWorld, String> {
    ServerWorld::open(SEED, Storage::in_folder(&folder.0, SEED.id()))
}

/// Opens the folder's world, then closes it, with everything written.
fn opened(folder: &TestFolder) -> (Vec<Poi>, WorldSave) {
    let world = open(folder).unwrap();
    world.storage.finish_writing();
    let save = world.storage.load_world().unwrap().unwrap();
    (places(&world.pois), save)
}

fn places(pois: &PoiMap) -> Vec<Poi> {
    pois.in_area((-1500, -1500), (1500, 1500))
}

/// The places the seed alone gives, as before worlds had secrets.
fn places_without() -> Vec<Poi> {
    let params = WorldParams::from_seed(SEED.terrain());
    places(&PoiMap::new(&params, SEED.pois(None)))
}

fn file(folder: &TestFolder) -> std::path::PathBuf {
    folder.0.join(format!("worlds/{}/world.ron", SEED.id().0))
}

/// Rewrites the world's file, which must change.
fn rewrite(folder: &TestFolder, change: impl Fn(&str) -> String) -> String {
    let text = std::fs::read_to_string(file(folder)).unwrap();
    let changed = change(&text);
    assert_ne!(changed, text);
    std::fs::write(file(folder), &changed).unwrap();
    changed
}

fn without_secret(text: &str) -> String {
    let kept = text.lines().filter(|line| !line.contains("secret"));
    let kept = kept.collect::<Vec<_>>().join("\n");
    kept.replace("format: 5", "format: 4")
}

#[test]
fn a_new_world_keeps_its_secret_and_places() {
    let folder = TestFolder::new();
    let (new, save) = opened(&folder);
    assert_eq!(save.secret, Some(WorldSecret::new(SECRET)));
    assert_eq!(save.format, 5, "older servers would lose the secret");
    assert_ne!(new, places_without());
    assert_eq!(opened(&folder), (new, save));
}

#[test]
fn a_world_saved_before_secrets_keeps_its_places_and_gets_none() {
    let folder = TestFolder::new();
    opened(&folder);
    let old = rewrite(&folder, without_secret);
    assert!(
        !old.contains("secret") && old.contains("format: 4"),
        "{old}"
    );
    for _ in 0..2 {
        let mut world = open(&folder).unwrap();
        assert_eq!(places(&world.pois), places_without());
        assert_eq!(world.pois_seed(), SEED.pois(None));
        // Saved again, it still has none, and older servers can still read it.
        world.save_soon = true;
        world.save_world();
        world.storage.finish_writing();
        let save = world.storage.load_world().unwrap().unwrap();
        assert_eq!((save.secret, save.format), (None, 4));
    }
}

#[test]
fn another_secret_moves_the_places_but_not_the_land() {
    let (one, other) = (TestFolder::new(), TestFolder::new());
    let (places_of_one, _) = opened(&one);
    opened(&other);
    rewrite(&other, |text| text.replace(&SECRET.to_string(), "42"));
    let (one, other) = (open(&one).unwrap(), open(&other).unwrap());
    assert_eq!(places(&one.pois), places_of_one);
    let moved = places(&other.pois);
    let same = places_of_one.iter().filter(|poi| moved.contains(poi));
    assert!(same.count() * 20 < places_of_one.len());
    assert_eq!(one.seed.id(), other.seed.id());
    assert_eq!(one.info(), other.info());
    for entrance in 0..8 {
        assert_eq!(one.gate_position(entrance), other.gate_position(entrance));
    }
}

#[test]
fn a_world_that_is_never_saved_has_no_secret() {
    let world = ServerWorld::new(SEED);
    assert_eq!(places(&world.pois), places_without());
}

#[test]
fn a_damaged_secret_stops_the_world_without_showing_it() {
    let folder = TestFolder::new();
    opened(&folder);
    let shown = SECRET.to_string();
    let damaged = rewrite(&folder, |text| {
        text.replace(&shown, &format!("\"{shown}\""))
    });
    let error = open(&folder).err().expect("refused");
    assert!(!error.contains(&shown), "{error}");
    // Left for its host to put right, rather than given another.
    let left = std::fs::read_to_string(file(&folder)).unwrap();
    assert_eq!(left, damaged);
}

#[test]
fn secrets_are_random_and_never_shown() {
    let random = crate::dark_gates::random_seed;
    assert_ne!(random(), random());
    let folder = TestFolder::new();
    let (_, save) = opened(&folder);
    let shown = format!("{save:?} {:?}", crate::saves::Save::World(save.clone()));
    assert!(!shown.contains(&SECRET.to_string()), "{shown}");
}

#[test]
fn nothing_sent_to_a_client_has_the_secret_or_a_poi_seed() {
    let folder = TestFolder::new();
    let mut test = TestClient::of(open(&folder).unwrap());
    let mut sent: Vec<ServerMessage> = std::mem::take(&mut test.welcome);
    test.enter_a_castle();
    sent.extend(test.send(&[]));
    let pois = places(&test.world.pois);
    let mut never = vec![SECRET.to_string()];
    never.extend(pois.iter().map(|poi| poi.seed.value().to_string()));
    // A short number could be there by chance.
    never.retain(|number| number.len() > 15);
    assert!(sent.len() > 5 && never.len() > 50);
    for message in &sent {
        let text = ron::to_string(message).unwrap();
        let found = never.iter().any(|number| text.contains(number));
        assert!(!found, "in {message:?}");
    }
}

#[test]
fn what_clients_see_of_a_poi_is_cut_off_from_its_seed() {
    let folder = TestFolder::new();
    let world = open(&folder).unwrap();
    let poi = places(&world.pois)[0];
    let made = poi.seed.derive("shop");
    assert_ne!(world.pois.apart(made), made);
    // Not in a world with no secret, whose shops stay as they were.
    assert_eq!(ServerWorld::new(SEED).pois.apart(made), made);
}

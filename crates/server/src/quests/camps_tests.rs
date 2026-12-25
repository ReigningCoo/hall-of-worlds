//! Bandit camps' bounties on the server: the camp's band counted, the camp
//! cleared for good on its last, offered no more, others' bounties on it
//! failed, its ambushes stopped and the clearing kept in the world's save.

use shared::creature::CreatureKind;
use shared::mob::{camp_band, camp_bandits, raid_near};
use shared::poi::{CHUNK_SIZE, ChunkPos, Poi, PoiKind};
use shared::protocol::OfferState;
use shared::quest::{Quest, Slot, bounty_towns};
use shared::world::WorldSeed;

use super::tests::NOW;
use super::{accept::accept, cache, camps, follow, offers};
use crate::ServerWorld;
use crate::connections::tests::TestClient;
use crate::entities::Kill;
use crate::storage::{SiteId, Storage};

/// The nearest bandit camp to the start with a town offering its bounty,
/// and that bounty.
fn a_bounty(test: &mut TestClient) -> (Poi, Quest) {
    let (x, y) = test.client.world_position();
    let reach = 60 * CHUNK_SIZE;
    let mut camps: Vec<Poi> = (test.world.pois)
        .in_area((x - reach, y - reach), (x + reach, y + reach))
        .into_iter()
        .filter(|poi| poi.kind == PoiKind::BanditCamp)
        .collect();
    camps.sort_by_key(|poi| (poi.chunk.y, poi.chunk.x));
    for camp in camps {
        for town in bounty_towns(&test.world.pois, &camp) {
            let found = cache::town(&mut test.world, town.chunk).expect("a town");
            let slot = Slot::Bounty { camp: camp.chunk };
            if let Some(quest) = found.quests.iter().find(|quest| quest.id.slot == slot) {
                return (camp, quest.clone());
            }
        }
    }
    panic!("no bandit camp with a bounty near the start");
}

/// One of `camp`'s people slain, kept with `home`, of `band`.
fn kill(home: SiteId, band: shared::behaviour::Band) -> Kill {
    Kill {
        place: (SiteId::Wilderness, 0),
        kind: CreatureKind::Human,
        by: Default::default(),
        alignment: None,
        provoked: Vec::new(),
        boss: false,
        hostile: true,
        escort: None,
        home,
        band,
        guard: false,
    }
}

/// Every one of the camp's own bandits marked dead in its save.
fn all_dead(world: &mut ServerWorld, camp: &Poi) {
    let dead = &mut world
        .site(SiteId::Poi(camp.chunk))
        .levels
        .entry(0)
        .or_default()
        .dead;
    dead.extend(camp_bandits(camp.seed));
}

fn offered(test: &mut TestClient, quest: &Quest) -> bool {
    let offers = offers::giver_offers(
        &test.client,
        &mut test.world,
        quest.id.town,
        quest.building,
        NOW,
    );
    (offers.iter()).any(|offer| offer.quest.id == quest.id)
}

#[test]
fn the_camps_band_counts_and_its_last_clears_the_camp() {
    let mut test = TestClient::new();
    let (camp, quest) = a_bounty(&mut test);
    let id = quest.id;
    assert!(accept(&mut test.client, &mut test.world, id, NOW, false));
    let count = |test: &TestClient| test.client.character.quests.taken[&id].counts[0];
    let home = SiteId::Poi(camp.chunk);
    let band = camp_band(camp.seed);

    follow::killed(&mut test.client, &mut test.world, &kill(home, band));
    assert_eq!(count(&test), 1, "one of the camp's band");
    // Ambushers on the roads are of its band too, but kept with the wilds.
    follow::killed(
        &mut test.client,
        &mut test.world,
        &kill(SiteId::Wilderness, band),
    );
    // Someone of another band at the camp (a hedge mage).
    let mage = shared::behaviour::Band::placed(camp.seed, "hedge_mages");
    follow::killed(&mut test.client, &mut test.world, &kill(home, mage));
    assert_eq!(count(&test), 1, "neither counts");
    assert!(!camps::is_cleared(&test.world, camp.chunk));

    // The last of them: done, whoever slew the rest.
    all_dead(&mut test.world, &camp);
    follow::killed(&mut test.client, &mut test.world, &kill(home, band));
    assert_eq!(count(&test), quest.steps[0].count.unwrap());
    assert!(test.client.character.quests.taken[&id].ready);
    assert!(camps::is_cleared(&test.world, camp.chunk));
    // Still theirs to hand in.
    let offers = offers::giver_offers(&test.client, &mut test.world, id.town, quest.building, NOW);
    let state = offers
        .iter()
        .find(|offer| offer.quest.id == id)
        .map(|o| &o.state);
    assert!(matches!(state, Some(OfferState::Ready)));
}

#[test]
fn a_cleared_camp_is_offered_no_more_and_others_bounties_fail() {
    let mut test = TestClient::new();
    let (camp, quest) = a_bounty(&mut test);
    assert!(offered(&mut test, &quest), "offered until cleared");
    assert!(accept(
        &mut test.client,
        &mut test.world,
        quest.id,
        NOW,
        false
    ));
    camps::clear(&mut test.world, camp.chunk);
    // Theirs fails, as someone else cleared it.
    camps::fail_cleared(&mut test.client, &mut test.world, NOW);
    let book = &test.client.character.quests;
    assert!(!book.taken.contains_key(&quest.id));
    assert!(book.ended.get(&quest.id).is_some_and(|ended| ended.failed));
    // Nor is it offered again, in any town.
    assert!(!offered(&mut test, &quest));
    for town in bounty_towns(&test.world.pois, &camp) {
        let found = cache::town(&mut test.world, town.chunk).unwrap();
        for bounty in found.quests.iter().filter(|q| q.id.slot == quest.id.slot) {
            assert!(!offered(&mut test, bounty));
        }
    }
}

#[test]
fn a_cleared_camp_raids_no_more() {
    let mut test = TestClient::new();
    let (camp, _) = a_bounty(&mut test);
    let beside = ChunkPos {
        x: camp.chunk.x + 1,
        y: camp.chunk.y,
    };
    let raid = |world: &ServerWorld| {
        raid_near(&world.pois, beside, |at| {
            world.quests.cleared_camps.contains(&at)
        })
        .is_some_and(|raid| raid.camp == camp.seed)
    };
    assert!(raid(&test.world), "raided before");
    camps::clear(&mut test.world, camp.chunk);
    assert!(!raid(&test.world), "not after");
}

#[test]
fn the_clearing_is_kept_with_the_world() {
    let folder = std::env::temp_dir().join(format!("how-camps-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let seed = WorldSeed::new(1);
    let chunk = ChunkPos { x: 3, y: -4 };
    let mut world = ServerWorld::open(seed, Storage::in_folder(&folder, seed.id())).unwrap();
    assert!(!camps::is_cleared(&world, chunk));
    camps::clear(&mut world, chunk);
    assert!(world.save_soon, "whoever cleared it is saved too");
    drop(world);
    let world = ServerWorld::open(seed, Storage::in_folder(&folder, seed.id())).unwrap();
    assert!(camps::is_cleared(&world, chunk));
    drop(world);
    let _ = std::fs::remove_dir_all(&folder);
}

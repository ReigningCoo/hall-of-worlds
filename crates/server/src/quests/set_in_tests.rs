//! Quests at sites set into the wilderness, walked into from it as players
//! do: a place of one level can be finished there (its boss, its item,
//! someone to see home), and kills on a site's first level count.

use shared::poi::{CHUNK_SIZE, ChunkPos, Poi};
use shared::protocol::ClientMessage;
use shared::quest::{Hook, Quest, Target};
use shared::spot::Spot;

use super::tests::NOW;
use super::{cache, escort_tests, find_here, follow};
use crate::connections::tests::TestClient;
use crate::entities::{keep_wild_areas, killed_by};
use crate::storage::{EscortAt, Progress, SiteId};

/// A quest near the start with a step open from the first that `wants` its
/// hook, at a poi whose only level (if `only`) is set into the wilderness.
fn a_quest(test: &mut TestClient, only: bool, wants: fn(Hook) -> bool) -> (Quest, usize, Poi) {
    let (x, y) = test.client.world_position();
    let reach = 16 * CHUNK_SIZE;
    let mut towns: Vec<ChunkPos> = (test.world.pois)
        .in_area((x - reach, y - reach), (x + reach, y + reach))
        .into_iter()
        .filter(|poi| poi.kind.is_town())
        .map(|poi| poi.chunk)
        .collect();
    towns.sort_unstable();
    for town in towns {
        let town = cache::town(&mut test.world, town).expect("a town");
        for quest in town.quests.iter() {
            for (i, step) in quest.steps.iter().enumerate() {
                let Target::Poi { chunk, hook } = step.target else {
                    continue;
                };
                if !step.after.is_empty() || !wants(hook) {
                    continue;
                }
                let site = crate::sites::wild_chunk(&mut test.world, chunk).expect("worked out");
                let set_in = site.plan.cutout().is_some_and(|c| c.offset().is_some());
                if set_in && (site.only_level || !only) {
                    let poi = test.world.pois.in_chunk(chunk).expect("its poi");
                    return (quest.clone(), i, poi);
                }
            }
        }
    }
    panic!("no such quest near the start");
}

/// Takes the quest and goes into its poi from the wilderness.
fn walk_in(test: &mut TestClient, quest: &Quest, poi: &Poi) {
    let progress = Progress {
        at: NOW,
        counts: vec![0; quest.steps.len()],
        ..Default::default()
    };
    let book = &mut test.client.character.quests;
    book.taken.insert(quest.id, progress);
    test.client.character.world_position = (poi.x, poi.y);
    test.send(&[ClientMessage::Down]);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    let visit = test.client.visit.as_ref().expect("in the wilderness");
    assert!(visit.is_wilderness());
    assert_eq!(visit.quest_place().map(|at| at.poi.chunk), Some(poi.chunk));
    tick(test);
}

fn tick(test: &mut TestClient) {
    follow(std::slice::from_mut(&mut test.client), &mut test.world, 6);
}

fn done(test: &TestClient, quest: &Quest, step: usize) -> u32 {
    test.client.character.quests.taken[&quest.id].counts[step]
}

#[test]
fn a_boss_at_a_place_of_one_level_is_met_and_slain_in_the_wilderness() {
    let mut test = TestClient::new();
    let (quest, step, poi) = a_quest(&mut test, true, |hook| hook == Hook::Boss);
    walk_in(&mut test, &quest, &poi);
    let home = SiteId::Poi(poi.chunk);
    let boss = |test: &TestClient| {
        let place = test.client.visit.as_ref().unwrap().population();
        let mut mobs = test.world.populations.0[&place].mobs.iter();
        let boss = mobs.find(|mob| mob.is_quest_boss() && mob.kept_with(place.0) == home);
        boss.map(|mob| mob.id)
    };
    let id = boss(&test).expect("its boss is about");
    killed_by(&mut test.client, &mut test.world, id);
    assert_eq!(done(&test, &quest, step), 1);
    assert_eq!(boss(&test), None);

    // For someone else still on the step, it is back when they come.
    let book = &mut test.client.character.quests;
    book.taken.get_mut(&quest.id).unwrap().counts[step] = 0;
    book.slain.clear();
    super::arrivals::quest_mobs(&mut test.client, &mut test.world);
    let again = boss(&test).expect("back again");
    assert_ne!(again, id);
}

#[test]
fn an_item_at_a_place_of_one_level_lies_in_the_wilderness() {
    let mut test = TestClient::new();
    let (quest, step, poi) = a_quest(&mut test, true, |hook| hook == Hook::Item);
    walk_in(&mut test, &quest, &poi);
    let find = find_here(&test.client, &mut test.world).expect("their item");
    assert_eq!(find.quest.id, quest.id);
    // Where the site's own level has it.
    let visit = test.client.visit.as_ref().unwrap();
    let ((home, level), at) = visit.site_spot(find.at);
    assert_eq!((home, level), (SiteId::Poi(poi.chunk), 0));
    assert!(crate::sites::test_enter_poi(
        &mut test.client,
        &mut test.world,
        poi,
        0
    ));
    let inside = find_here(&test.client, &mut test.world).expect("there too");
    assert_eq!(inside.at, at);
    assert!(super::picked_up(
        &mut test.client,
        &mut test.world,
        find.quest
    ));
    assert_eq!(done(&test, &quest, step), 1);
}

#[test]
fn someone_at_a_place_of_one_level_waits_in_the_wilderness_and_joins() {
    let mut test = TestClient::new();
    let (quest, _, poi) = a_quest(&mut test, true, |hook| hook == Hook::Escortee);
    walk_in(&mut test, &quest, &poi);
    let Some(EscortAt::Waiting { site, level, spot }) = escort_tests::state(&test, &quest) else {
        panic!("nobody waits");
    };
    assert_eq!((site, level), (SiteId::Poi(poi.chunk), 0));
    let id = super::escortee::escortee_id(&test.client, quest.id);
    let (_, here) = test.world.escortee_at(id).expect("they wait here");
    let visit = test.client.visit.as_ref().unwrap();
    assert_eq!(visit.spot_here((site, level), spot), Some(here));

    // Away and back, in another area of the wilderness: still there.
    test.send(&[ClientMessage::Up]);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    tick(&mut test);
    assert!(test.world.take_escortee(id).is_none(), "gone with the area");
    walk_in_again(&mut test, &poi);
    let (_, back) = test.world.escortee_at(id).expect("waiting again");
    let visit = test.client.visit.as_ref().unwrap();
    assert_eq!(visit.site_spot(back), ((site, level), spot));
    escort_tests::meet(&mut test, &quest);
}

fn walk_in_again(test: &mut TestClient, poi: &Poi) {
    test.client.character.world_position = (poi.x, poi.y);
    test.send(&[ClientMessage::Down]);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    tick(test);
}

#[test]
fn kills_on_a_first_level_in_the_wilderness_count_with_extras_enough() {
    let mut test = TestClient::new();
    let kills = |hook| matches!(hook, Hook::Kills(_));
    let (quest, step, poi) = a_quest(&mut test, false, kills);
    let Target::Poi {
        hook: Hook::Kills(kind),
        ..
    } = quest.steps[step].target
    else {
        unreachable!()
    };
    walk_in(&mut test, &quest, &poi);
    let place = test.client.visit.as_ref().unwrap().population();
    let home = SiteId::Poi(poi.chunk);
    let theirs: Vec<_> = test.world.populations.0[&place]
        .mobs
        .iter()
        .filter(|mob| mob.kind == kind && mob.kept_with(place.0) == home)
        .map(|mob| (mob.id, mob.spot))
        .collect();
    let needed = quest.steps[step].count.unwrap_or(1).min(8);
    assert!(theirs.len() as u32 >= needed, "enough to slay");
    let visit = test.client.visit.as_ref().unwrap();
    let inside = |&(_, at): &(_, Spot)| visit.site_spot(at).0.0 == home;
    assert!(theirs.iter().all(inside), "at the site");
    killed_by(&mut test.client, &mut test.world, theirs[0].0);
    assert_eq!(done(&test, &quest, step), 1);
}

//! Bandit camps' bounties: offered by every town in reach, paid from all
//! their purses, well above a slay quest.

use super::super::test_world::{TestWorld, buildings};
use super::*;
use crate::poi::ChunkPos;
use crate::quest::town_quests;
use crate::story::RewardPart;

/// Every bandit camp in the test world's first chunks with a town in reach.
fn camps(world: &TestWorld) -> Vec<Poi> {
    (0..96)
        .flat_map(|y| (0..96).map(move |x| ChunkPos { x, y }))
        .filter_map(|chunk| world.pois.in_chunk(chunk))
        .filter(|poi| poi.kind == PoiKind::BanditCamp)
        .filter(|camp| !bounty_towns(&world.pois, camp).is_empty())
        .take(6)
        .collect()
}

fn coins(quest: &Quest) -> u64 {
    (quest.reward.iter())
        .map(|part| match part {
            RewardPart::Coins(copper) => *copper,
            _ => 0,
        })
        .sum()
}

#[test]
fn every_town_in_reach_offers_the_pooled_bounty() {
    let world = TestWorld::new();
    let camps = camps(&world);
    assert!(!camps.is_empty(), "no bandit camp near a town");
    for camp in camps {
        let bandits = camp_bandits(camp.seed);
        assert!(bandits.len() >= 3, "{} bandits", bandits.len());
        let towns = bounty_towns(&world.pois, &camp);
        let pay = bounty_pay(&world.pois, &camp);
        let pooled = BOUNTY_A_BANDIT * bandits.len() as u64 * towns.len() as u64;
        assert_eq!(
            pay,
            pooled.div_ceil(5) * 5,
            "a share a bandit from each town"
        );
        for town in &towns {
            let quests = town_quests(&world.view(), town, &buildings(town));
            let bounties: Vec<&Quest> = (quests.iter())
                .filter(|quest| quest.id.slot == Slot::Bounty { camp: camp.chunk })
                .collect();
            assert_eq!(bounties.len(), 1, "one bounty a town");
            let bounty = bounties[0];
            assert_eq!(bounty.id.town, town.chunk);
            assert!(bounty.requirements.is_empty());
            assert_eq!(coins(bounty), pay);
            assert_eq!(bounty.reward, vec![RewardPart::Coins(pay)]);
            let step = &bounty.steps[..];
            assert_eq!(step.len(), 1);
            assert_eq!(
                step[0].target,
                Target::Poi {
                    chunk: camp.chunk,
                    hook: Hook::Band
                }
            );
            assert_eq!(step[0].count, Some(bandits.len() as u32));
            // Well above any ordinary slay quest the town has of its own (a
            // chain's first, not in a dungeon).
            let slay = (quests.iter())
                .filter(|quest| matches!(quest.id.slot, Slot::Giver { chain: 0, .. }))
                .filter(|quest| quest.dungeon.is_none())
                .filter(|quest| {
                    quest
                        .steps
                        .iter()
                        .any(|step| step.goal == crate::story::Goal::Slay)
                })
                .map(coins)
                .max()
                .unwrap_or(0);
            assert!(pay > slay, "bounty {pay} against a slay quest's {slay}");
        }
    }
}

#[test]
fn the_pay_grows_with_the_towns_offering_it() {
    assert_eq!(pooled(7, 1), 1_750);
    assert_eq!(pooled(7, 3), 5_250);
    assert!(pooled(5, 2) > pooled(5, 1));
}

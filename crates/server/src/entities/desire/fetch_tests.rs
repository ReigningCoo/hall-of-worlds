//! Companions and the ground (`fetch.rs`): a pet set to Fetch coins goes for
//! coins lying in sight and takes only them; one doing nothing else leaves
//! bags alone.

use shared::companion::{CompanionKind, Stance, Trick};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::spot::Spot;

use super::super::companion::Tie;
use super::super::tests::{beside_a_mob, player, run, the_mob};
use crate::connections::tests::TestClient;

/// A wolf of the player's 4 cells east, with a stone and a gold coin lying
/// between them.
fn wolf_and_bag(trick: Option<Trick>) -> (TestClient, Spot) {
    let mut test = beside_a_mob(CreatureKind::Wolf, 4);
    test.client.god_mode = true;
    let owner = test.client.entity_id();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let wolf = &mut population.mobs[0];
    let mut tie = Tie::new(owner, CompanionKind::Pet, "Rex".into(), Stance::Follow);
    tie.trick = trick;
    wolf.companion = Some(tie);
    let (x, y) = player(&test);
    let (site, index) = *test.world.populations.0.keys().next().unwrap();
    let at = Spot::middle_of((x + 2, y));
    let level = test.world.site_mut(site).levels.entry(index).or_default();
    let items = [
        Item::new(Id::for_test(8), ItemKind::Stone),
        Item::new(Id::for_test(7), ItemKind::GoldCoin),
    ];
    level.ground.entry(at).or_default().extend(items);
    (test, at)
}

fn lying(test: &mut TestClient, at: Spot) -> Vec<ItemKind> {
    let (site, index) = *test.world.populations.0.keys().next().unwrap();
    let level = test.world.site(site).levels.get(&index);
    let pile = level.and_then(|level| level.ground.get(&at));
    pile.map_or_else(Vec::new, |pile| pile.iter().map(|item| item.kind).collect())
}

fn fetched(test: &TestClient) -> Vec<Id> {
    let wolf = the_mob(test);
    let tie = wolf.companion().expect("a companion");
    tie.tricks.fetched.iter().map(|item| item.id).collect()
}

#[test]
fn fetching_it_takes_the_coins_and_leaves_the_rest() {
    let (mut test, at) = wolf_and_bag(Some(Trick::FetchCoins));
    run(&mut test, 200);
    assert_eq!(lying(&mut test, at), [ItemKind::Stone]);
    assert_eq!(fetched(&test), [Id::for_test(7)]);
}

#[test]
fn otherwise_it_leaves_bags_alone() {
    let (mut test, at) = wolf_and_bag(None);
    run(&mut test, 200);
    assert_eq!(lying(&mut test, at), [ItemKind::Stone, ItemKind::GoldCoin]);
    assert!(fetched(&test).is_empty());
}

use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::inn::{self, RoomRefusal, RoomTiers, room_price, spots};
use shared::item::{Item, ItemKind};
use shared::mob::Occupation;
use shared::protocol::{ClientMessage, InnAsk, InnNews, QuestAsk, QuestNews, ServerMessage};
use shared::rng::Seed;

use crate::connections::tests::TestClient;

/// Downstairs at The Way Inn, its folk about, beside a barkeep, carrying
/// `copper` in coins.
fn beside_a_barkeep(copper: u64) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    for _ in 0..10 {
        test.world.action_clock.advance(1);
        crate::entities::run_mobs(std::slice::from_mut(&mut test.client), &mut test.world);
    }
    let visit = test.client.visit.as_ref().unwrap();
    let population = &test.world.populations.0[&visit.population()];
    let barkeep = (population.mobs.iter())
        .filter(|mob| mob.seen_by.is_none())
        .find(|mob| (mob.title.as_ref()).is_some_and(|t| t.occupation == Occupation::Barkeep))
        .expect("a barkeep about");
    let (x, y) = barkeep.position;
    test.send(&[ClientMessage::DevTeleport { x: x + 1, y }]);
    let had = test.client.inventory.coins_carried();
    let limits = test.world.stacks;
    let mut inventory = test.client.inventory.clone();
    if had > 0 {
        inventory
            .pay_coins(had, limits, None, &mut crate::ids::new_id)
            .unwrap();
    }
    if copper > 0 {
        inventory
            .receive_coins(copper, limits, None, &mut crate::ids::new_id)
            .unwrap();
    }
    test.client.inventory = inventory;
    test
}

fn buy(test: &mut TestClient, tier: u8) -> Vec<InnNews> {
    let ask = ClientMessage::Quest(QuestAsk::Inn(InnAsk::BuyRoom(tier)));
    let answers = test.send(&[ask]);
    let news = answers.into_iter().filter_map(|answer| match answer {
        ServerMessage::Quest(QuestNews::Inn(news)) => Some(news),
        _ => None,
    });
    news.collect()
}

fn refused(news: &[InnNews]) -> Option<RoomRefusal> {
    news.iter().find_map(|news| match news {
        InnNews::RoomRefused { why, .. } => Some(*why),
        _ => None,
    })
}

#[test]
fn a_room_is_bought_at_the_bar_for_its_price() {
    let price = room_price(2).unwrap();
    let mut test = beside_a_barkeep(price + 7);
    let news = buy(&mut test, 2);
    let tiers = RoomTiers::default().with(2);
    assert!(news.contains(&InnNews::Rooms(tiers)), "{news:?}");
    assert_eq!(test.client.inn.tiers, tiers);
    assert_eq!(test.client.inventory.coins_carried(), 7);
    assert!(test.client.unsaved);

    // Not twice.
    assert_eq!(refused(&buy(&mut test, 2)), Some(RoomRefusal::Had));
}

#[test]
fn too_dear_and_not_for_sale_change_nothing() {
    let price = room_price(3).unwrap();
    let mut test = beside_a_barkeep(price - 1);
    assert_eq!(refused(&buy(&mut test, 3)), Some(RoomRefusal::TooDear));
    assert_eq!(test.client.inventory.coins_carried(), price - 1);
    assert_eq!(refused(&buy(&mut test, 1)), Some(RoomRefusal::NotForSale));
    assert_eq!(refused(&buy(&mut test, 9)), Some(RoomRefusal::NotForSale));
    assert_eq!(test.client.inn.tiers, RoomTiers::default());
}

#[test]
fn nobody_sells_a_room_out_of_reach() {
    let mut test = beside_a_barkeep(room_price(4).unwrap());
    let (x, y) = shared::inn::spots::ARRIVAL;
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    assert_eq!(refused(&buy(&mut test, 4)), Some(RoomRefusal::NobodyHere));
}

#[test]
fn the_rooms_had_go_with_the_book() {
    let mut test = beside_a_barkeep(0);
    test.client.inn.tiers = RoomTiers::default().with(4);
    let ask = ClientMessage::Quest(QuestAsk::Inn(InnAsk::Book));
    let answers = test.send(&[ask]);
    assert!(answers.iter().any(|answer| matches!(
        answer,
        ServerMessage::Quest(QuestNews::Inn(InnNews::Rooms(tiers))) if tiers.has(4)
    )));
}

#[test]
fn a_smaller_room_is_never_bought() {
    let mut test = beside_a_barkeep(room_price(4).unwrap());
    test.client.inn.tiers = RoomTiers::default().with(3);
    assert_eq!(refused(&buy(&mut test, 2)), Some(RoomRefusal::Smaller));
    assert_eq!(test.client.inn.tiers.current(), 3);
}

#[test]
fn not_while_standing_in_an_own_room() {
    let mut test = beside_a_barkeep(room_price(2).unwrap());
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }, ClientMessage::Up]);
    let room = inn::own_rooms()[0];
    let inside = (room.rect.x + 1, room.rect.y + 1);
    test.send(&[ClientMessage::DevTeleport {
        x: inside.0,
        y: inside.1,
    }]);
    assert_eq!(test.client.visit.as_ref().unwrap().position(), inside);
    assert_eq!(
        refused(&buy(&mut test, 2)),
        Some(RoomRefusal::StandingInRoom)
    );
    assert_eq!(test.client.inn.tiers, RoomTiers::default());
}

#[test]
fn not_when_companions_kept_here_would_have_no_bed() {
    let mut test = beside_a_barkeep(room_price(2).unwrap());
    // Four kept here, and a Comfortable Room has three beds.
    for kind in [CompanionKind::Hireling; 4] {
        let rolled = crate::companions::Rolled::new(CreatureKind::Human, Seed::new(7));
        let given = (rolled, kind, "Tom".into());
        crate::companions::give(&mut test.client, &test.world, given, None).unwrap();
    }
    for kept in &mut test.client.companions.kept {
        kept.save.at_inn = true;
    }
    assert_eq!(refused(&buy(&mut test, 2)), Some(RoomRefusal::NoBedFor));
    assert_eq!(test.client.inn.tiers, RoomTiers::default());
}

#[test]
fn buying_moves_the_old_rooms_things_into_the_new() {
    let mut test = beside_a_barkeep(room_price(2).unwrap());
    let chest = crate::quests::tutorial::own_chest(RoomTiers::default()).unwrap();
    let id = shared::id::Id::for_test(77);
    let character = test.client.character_id.unwrap();
    let saved = (test
        .world
        .site_mut(crate::storage::SiteId::InnRoom(character))
        .levels)
        .entry(inn::UPSTAIRS)
        .or_default();
    let mut stored =
        shared::chest::Stored::new(shared::chest::Storage::Chest(shared::chest::Chest::Small));
    stored.put(Item::new(id, ItemKind::Ring)).unwrap();
    saved.stores.insert(chest, stored);
    buy(&mut test, 2);
    assert_eq!(test.client.inn.tiers.current(), 2);
    let new = crate::quests::tutorial::own_chest(test.client.inn.tiers).unwrap();
    assert_ne!(new, chest);
    let room = &test.client.inn.room;
    assert!(!room.stores.contains_key(&chest));
    assert!(room.stores[&new].items().any(|item| item.id == id));
}

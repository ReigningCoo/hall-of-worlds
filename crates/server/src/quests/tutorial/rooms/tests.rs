use shared::inn::{RoomRefusal, RoomTiers, room_price};
use shared::mob::Occupation;
use shared::protocol::{ClientMessage, InnAsk, InnNews, QuestAsk, QuestNews, ServerMessage};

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

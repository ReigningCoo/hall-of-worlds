//! Pets bought in a shop (companions plan PR 7): companions, never items,
//! and refused with no room for them.

use shared::companion::CompanionKind;
use shared::id::Id;
use shared::item::Item;
use shared::livestock::Livestock;
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, ServerMessage, TradeAsk, TradeEnd, TradeNews};
use shared::trade::Refusal;

use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// A village shop with a rabbit for sale, a player before its door with
/// coins, and the rabbit.
fn at_a_shop_with_a_rabbit() -> (TestClient, Id, Item) {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::Village,
        seed: 4,
        level: 0,
        ruin: 0,
    }]);
    let visit = test.client.visit.as_mut().unwrap();
    let (keeper, front) = visit.first_shop_for_test(&mut test.world);
    visit.move_for_test(front);
    test.client.inventory.items.clear();
    let limits = test.world.stacks;
    (test.client.inventory)
        .receive_coins(1_000_000, limits, None, &mut new_id)
        .unwrap();
    // Opened once, so the keeper has its stock, then the rabbit added.
    test.send(&[ClientMessage::OpenTrade { with: keeper }]);
    test.send(&[ClientMessage::Trade(TradeAsk::Close)]);
    let rabbit = Livestock::built_in().get("rabbit").unwrap();
    let pet = shared::pet::new_pet(rabbit, new_id(), None).unwrap();
    let visit = test.client.visit.as_ref().unwrap();
    visit.stock_for_test(&mut test.world, keeper, pet.clone());
    (test, keeper, pet)
}

/// Opens the trade, buys `item` and completes: what was answered.
fn buy_and_complete(test: &mut TestClient, with: Id, item: Id) -> Vec<ServerMessage> {
    test.send(&[ClientMessage::OpenTrade { with }]);
    test.send(&[ClientMessage::Trade(TradeAsk::Buy { item, at: None })]);
    test.send(&[ClientMessage::Trade(TradeAsk::Complete)])
}

fn news(answers: &[ServerMessage]) -> impl Iterator<Item = &TradeNews> {
    answers.iter().filter_map(|answer| match answer {
        ServerMessage::Trade(news) => Some(news),
        _ => None,
    })
}

#[test]
fn a_pet_bought_becomes_a_companion_and_is_never_carried() {
    let (mut test, with, pet) = at_a_shop_with_a_rabbit();
    let coins = test.client.inventory.coins_carried();
    let answers = buy_and_complete(&mut test, with, pet.id);
    let completed = news(&answers).any(|news| {
        matches!(
            news,
            TradeNews::Ended {
                why: TradeEnd::Completed { .. },
                ..
            }
        )
    });
    assert!(completed, "{answers:?}");
    assert!(test.client.inventory.find(pet.id).is_none());
    assert!(test.client.inventory.coins_carried() < coins);
    let kept = &test.client.companions.kept;
    assert_eq!(kept.len(), 1);
    let save = &kept[0].save;
    assert_eq!(save.companion.kind, CompanionKind::Pet);
    assert_eq!(save.companion.name, pet.pet().unwrap().name);
    assert_eq!(save.creature, pet.pet().unwrap().creature);
    assert_eq!(save.seed, pet.pet().unwrap().seed);
    assert!(!save.at_inn, "with them: room for one pet");
}

#[test]
fn with_no_room_for_another_pet_the_trade_is_refused_and_nothing_moves() {
    let (mut test, with, pet) = at_a_shop_with_a_rabbit();
    let first = buy_and_complete(&mut test, with, pet.id);
    assert!(news(&first).all(|news| !matches!(news, TradeNews::Refused(_))));
    let rabbit = Livestock::built_in().get("rabbit").unwrap();
    let second = shared::pet::new_pet(rabbit, new_id(), None).unwrap();
    let visit = test.client.visit.as_ref().unwrap();
    visit.stock_for_test(&mut test.world, with, second.clone());
    let coins = test.client.inventory.coins_carried();
    let answers = buy_and_complete(&mut test, with, second.id);
    let refused = news(&answers).any(|news| news == &TradeNews::Refused(Refusal::NoRoomForPet));
    assert!(refused, "{answers:?}");
    assert_eq!(test.client.inventory.coins_carried(), coins);
    assert_eq!(test.client.companions.kept.len(), 1);
}

use shared::id::Id;
use shared::item::ItemKind;
use shared::mob::Occupation;
use shared::protocol::{ClientMessage, ServerMessage, TradeAsk, TradeEnd, TradeNews};
use shared::trade::{BAR_SHOP, Refusal};
use shared::tutorial::{InnQuest, TutorialBook};

use crate::connections::tests::TestClient;

/// Downstairs at The Way Inn, its folk about, beside a barkeep: their id.
fn beside_a_barkeep() -> (TestClient, Id) {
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
    let (id, (x, y)) = (barkeep.id, barkeep.position);
    test.send(&[ClientMessage::DevTeleport { x: x + 1, y }]);
    let limits = test.world.stacks;
    (test.client.inventory)
        .receive_coins(10_000, limits, None, &mut crate::ids::new_id)
        .unwrap();
    (test, id)
}

fn news(answers: &[ServerMessage]) -> Vec<TradeNews> {
    let news = answers.iter().filter_map(|answer| match answer {
        ServerMessage::Trade(news) => Some(news.clone()),
        _ => None,
    });
    news.collect()
}

fn menu(answers: &[ServerMessage]) -> Vec<shared::item::Item> {
    (answers.iter())
        .find_map(|answer| match answer {
            ServerMessage::TradeStock { items, .. } => Some(items.clone()),
            _ => None,
        })
        .expect("the bar's menu")
}

fn vessels(test: &TestClient) -> usize {
    (test.client.inventory.items.iter())
        .filter(|placed| placed.item.kind == ItemKind::Vessel)
        .count()
}

#[test]
fn a_barkeep_sells_a_tankard_of_ale_as_a_shop_and_it_counts_as_bought() {
    let (mut test, barkeep) = beside_a_barkeep();
    let mut book = TutorialBook {
        done: vec![InnQuest::Welcome],
        ..TutorialBook::default()
    };
    while book.offered() != Some(InnQuest::Ale) {
        let next = book.offered().unwrap();
        book.done.push(next);
    }
    assert!(book.take(InnQuest::Ale));
    book.counts[0] = 1;
    test.client.inn.tutorial.saved.book = book;

    let answers = test.send(&[ClientMessage::OpenTrade { with: barkeep }]);
    let first = menu(&answers);
    assert_eq!(first.len(), 3);
    assert!(news(&answers).iter().any(|news| matches!(
        news,
        TradeNews::Opened { with, shop, .. } if *with == barkeep && *shop == BAR_SHOP
    )));
    let had = vessels(&test);
    let tankard = first[0].id;
    test.send(&[ClientMessage::Trade(TradeAsk::Buy {
        item: tankard,
        at: None,
    })]);
    let answers = test.send(&[ClientMessage::Trade(TradeAsk::Complete)]);
    assert!(news(&answers).iter().any(|news| matches!(
        news,
        TradeNews::Ended {
            why: TradeEnd::Completed { .. },
            ..
        }
    )));
    assert!(test.client.inventory.find(tankard).is_some());
    assert_eq!(vessels(&test), had + 1);
    assert_eq!(test.client.inn.tutorial.saved.book.counts[..2], [1, 1]);

    // The menu never runs out: opened again, there is another tankard.
    let answers = test.send(&[ClientMessage::OpenTrade { with: barkeep }]);
    let again = menu(&answers);
    assert_eq!(again.len(), 3);
    assert!(again.iter().all(|item| item.id != tankard));
}

#[test]
fn a_barkeep_buys_nothing() {
    let (mut test, barkeep) = beside_a_barkeep();
    test.send(&[ClientMessage::OpenTrade { with: barkeep }]);
    let sword = shared::item::Item::new(crate::ids::new_id(), ItemKind::Sword);
    let item = sword.id;
    let limits = test.world.stacks;
    (test.client.inventory)
        .give(sword, limits, &mut crate::ids::new_id)
        .unwrap();
    let answers = test.send(&[ClientMessage::Trade(TradeAsk::Sell { item, count: 1 })]);
    assert!(news(&answers).contains(&TradeNews::Refused(Refusal::NotForSale)));
}

#[test]
fn walking_away_from_the_barkeep_ends_the_trade() {
    let (mut test, barkeep) = beside_a_barkeep();
    test.send(&[ClientMessage::OpenTrade { with: barkeep }]);
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    let answers = test.send(&[ClientMessage::DevTeleport { x: x + 12, y }]);
    let answers = if news(&answers).is_empty() {
        test.send(&[ClientMessage::Trade(TradeAsk::Close)])
    } else {
        answers
    };
    assert!(news(&answers).iter().any(|news| matches!(
        news,
        TradeNews::Ended {
            why: TradeEnd::OutOfReach,
            ..
        }
    )));
}

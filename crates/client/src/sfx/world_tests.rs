use shared::door::{Side, Swing};
use shared::dungeon::Cell;
use shared::id::Id;
use shared::protocol::{Busy, ClientMessage, PickNews, ServerMessage, TradeEnd, TradeNews};
use shared::trade::Payment;

use super::ambience::{fires_near, weather_gains};
use super::busy::busy_key;
use super::doors::door_key;
use super::ground::ground_key;
use super::items::item_key;
use super::news::{Made, news_sound};
use super::thunder::{thunder_cue, thunder_delay};

#[test]
fn steps_sound_of_the_ground_under_them_and_snow_over_all() {
    assert_eq!(ground_key(Cell::Grass, false, false), "step.grass");
    assert_eq!(ground_key(Cell::Cobblestone, false, false), "step.stone");
    assert_eq!(ground_key(Cell::Bridge, false, false), "step.wood");
    assert_eq!(ground_key(Cell::Shallows, false, false), "step.water");
    assert_eq!(ground_key(Cell::Mud, false, false), "step.mud");
    assert_eq!(ground_key(Cell::Ground, false, false), "step.dirt");
    assert_eq!(ground_key(Cell::Floor, false, false), "step.floor");
    assert_eq!(ground_key(Cell::Floor, true, false), "step.stone.rough");
    assert_eq!(ground_key(Cell::Grass, false, true), "step.snow");
}

#[test]
fn doors_open_close_and_break_only_when_they_change() {
    let open = Swing::Open(Side::North);
    assert_eq!(door_key(Swing::Closed, open), Some("door.open"));
    assert_eq!(door_key(open, Swing::Closed), Some("door.close"));
    assert_eq!(
        door_key(Swing::Closed, Swing::Broken(Side::South)),
        Some("door.break")
    );
    assert_eq!(door_key(open, open), None);
}

#[test]
fn handling_things_sounds_by_what_is_asked() {
    let item = Id::stand_in(7);
    let worn = |id: Id| id == item;
    let none = |_: Id| false;
    assert_eq!(
        item_key(&ClientMessage::DropItem { item }, &none),
        Some("item.drop")
    );
    let moved = ClientMessage::MoveItem {
        item,
        to: shared::item::Holder::Inventory,
        x: 0,
        y: 0,
        rotation: Default::default(),
    };
    assert_eq!(item_key(&moved, &worn), Some("item.take_off"));
    assert_eq!(item_key(&moved, &none), Some("item.move"));
    let part = ClientMessage::PartOfStack {
        stack: item,
        count: 2,
        then: shared::protocol::PartMove::BinItem { item },
    };
    assert_eq!(item_key(&part, &none), Some("item.bin"));
    assert_eq!(item_key(&ClientMessage::Extinguish, &none), None);
}

#[test]
fn news_sounds_where_it_happened() {
    let refused = ServerMessage::DoorRefused {
        x: 3,
        y: 4,
        locked: true,
    };
    assert_eq!(
        news_sound(&refused),
        Some(("door.locked", Made::Cell(3, 4)))
    );
    let chopped = ServerMessage::TreeChopped {
        x: 1,
        y: 2,
        done: 400,
    };
    assert_eq!(news_sound(&chopped), Some(("tree.chop", Made::Cell(1, 2))));
    let felled = ServerMessage::TreeChopped {
        x: 1,
        y: 2,
        done: 1000,
    };
    assert_eq!(news_sound(&felled).map(|(key, _)| key), Some("tree.fall"));
    let picked = ServerMessage::Pick(PickNews::PickedFruit {
        x: 5,
        y: 6,
        fruit: "apple".into(),
        count: 2,
    });
    assert_eq!(news_sound(&picked), Some(("pick.fruit", Made::Cell(5, 6))));
    let refused = ServerMessage::Pick(PickNews::Refused { x: 5, y: 6 });
    assert_eq!(news_sound(&refused), None);
    let paid = ServerMessage::Trade(TradeNews::Ended {
        with: Id::stand_in(1),
        why: TradeEnd::Completed {
            paid: 12,
            payment: Payment::Exact,
        },
    });
    assert_eq!(news_sound(&paid), Some(("trade.coins", Made::Nowhere)));
}

#[test]
fn being_busy_loops_but_a_pick_up_is_one_sound() {
    assert_eq!(busy_key(Busy::Eat), ("busy.eat", true));
    assert_eq!(busy_key(Busy::PickUp), ("item.pick_up", false));
}

#[test]
fn thunder_comes_later_and_quieter_the_further_the_bolt() {
    assert_eq!(thunder_delay(0.0), 0.0);
    // 180 cells is about 342 m: a second.
    assert!((thunder_delay(180.0) - 0.997).abs() < 0.01);
    assert_eq!(thunder_delay(1.0e6), 12.0);
    assert_eq!(thunder_cue(50.0).key, "weather.thunder.near");
    assert_eq!(thunder_cue(500.0).key, "weather.thunder");
    assert!(thunder_cue(1500.0).gain < thunder_cue(500.0).gain);
    assert!((thunder_cue(1.0e6).gain - 0.3).abs() < 1e-6);
}

#[test]
fn rain_falls_and_wind_blows_on_planets_quieter_under_a_roof() {
    assert_eq!(weather_gains(false, true, true), [None, None]);
    assert_eq!(weather_gains(true, true, false), [None, Some(0.5)]);
    assert_eq!(weather_gains(true, true, true), [Some(1.0), Some(1.0)]);
    let [rain, wind] = weather_gains(true, false, true);
    assert!(rain.unwrap() < 1.0 && wind.unwrap() < 1.0);
}

#[test]
fn only_lit_fires_near_the_player_crackle() {
    let campfires = [((0, 0), 3), ((1, 0), 0), ((40, 0), 2)];
    let fires = fires_near(campfires.into_iter(), [(2, 2), (2, 30)].into_iter(), (0, 0));
    assert_eq!(fires.len(), 2);
    assert_eq!(fires[&(0, 0)], "fire.campfire");
    assert_eq!(fires[&(2, 2)], "fire.hearth");
}

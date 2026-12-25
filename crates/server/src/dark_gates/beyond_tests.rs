//! Trying the key to what lies beyond the Hall. Tests' servers all have the
//! same secret seed, 0, so they can work the key out.

use shared::astrolabe::AstrolabeAsk;
use shared::hall::{self, GatePlace};
use shared::inn::spots;
use shared::protocol::{BeyondNews, ClientMessage, DevGates, GateNews, ServerMessage};
use shared::rng::Seed;
use shared::rune::{BeyondKey, TRIES, TRY_EVERY, TriedKey};

use crate::connections::tests::TestClient;

/// At the Astrolabe, knowing every rune.
fn at_it() -> TestClient {
    let mut test = TestClient::new();
    test.client.set_astrolabe(some_gate());
    let (x, y) = spots::ARRIVAL;
    test.send(&[
        ClientMessage::DevToInn,
        ClientMessage::DevGates(DevGates::Runes(true)),
        ClientMessage::DevTeleport { x, y },
    ]);
    test
}

fn some_gate() -> GatePlace {
    GatePlace::from_number(1_234_567)
}

fn key() -> [u8; 8] {
    BeyondKey::new(Seed::new(0)).0
}

/// The key but for two of its runes, the other way round.
fn nearly() -> [u8; 8] {
    let mut runes = key();
    runes.swap(3, 4);
    runes
}

fn dial(test: &mut TestClient, runes: [u8; 8]) -> Vec<GateNews> {
    let ask = AstrolabeAsk::Beyond(TriedKey(runes));
    let told = test.send(&[ClientMessage::Astrolabe(ask)]);
    let news = told.into_iter().filter_map(|message| match message {
        ServerMessage::Gates(news) => Some(news),
        _ => None,
    });
    news.collect()
}

fn beyond(news: BeyondNews) -> Vec<GateNews> {
    vec![GateNews::Beyond(news)]
}

#[test]
fn the_key_is_answered_and_they_leave_the_inn_as_ever() {
    let mut test = at_it();
    assert_eq!(dial(&mut test, nearly()), beyond(BeyondNews::Silent));
    assert_eq!(dial(&mut test, key()), beyond(BeyondNews::Answers));
    assert!(test.client.unsaved, "their tries are saved");
    assert_eq!(test.client.astrolabe(), some_gate());
    assert!(crate::sites::leave_inn(&mut test.client));
    test.send(&[]);
    let hall = test.client.character.hall.expect("out in the Hall");
    assert_eq!(hall.cell(), hall::inn_exit(some_gate()));
}

#[test]
fn a_try_that_cannot_be_made_is_refused_the_same_for_the_key_and_uses_none() {
    let mut test = at_it();
    let missing = key()[5];
    let mut known = shared::rune::KnownRunes::default();
    (0..32)
        .filter(|&rune| rune != missing)
        .for_each(|rune| known.learn(rune));
    test.client.endgame.saved.runes = known;
    assert_eq!(dial(&mut test, key()), [GateNews::Unmoved], "one not known");
    assert_eq!(dial(&mut test, nearly()), [GateNews::Unmoved]);
    known.learn(missing);
    test.client.endgame.saved.runes = known;
    let (x, y) = spots::START;
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    assert_eq!(dial(&mut test, key()), [GateNews::Unmoved], "not at it");
    assert_eq!(test.client.endgame.saved.tries_whole, 0);
}

#[test]
fn it_cannot_be_searched_and_waiting_says_nothing_of_the_key() {
    let mut test = at_it();
    for _ in 0..TRIES {
        assert_eq!(dial(&mut test, nearly()), beyond(BeyondNews::Silent));
    }
    let resting = |test: &mut TestClient, runes| match dial(test, runes)[..] {
        [GateNews::Beyond(BeyondNews::Resting { ticks })] => ticks,
        ref news => panic!("{news:?}"),
    };
    let wait = resting(&mut test, key());
    assert!(u64::from(wait) <= TRY_EVERY && wait > 0);
    assert_eq!(resting(&mut test, nearly()), wait);
}

#[test]
fn the_debug_tool_has_it_answer_without_telling_the_key() {
    let mut test = at_it();
    let ask = ClientMessage::DevGates(DevGates::DialKey);
    let told = test.send(&[ask]);
    let answers = ServerMessage::Gates(GateNews::Beyond(BeyondNews::Answers));
    assert!(told.contains(&answers));
}

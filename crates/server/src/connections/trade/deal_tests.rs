//! Trades between players and with NPCs, through the real tick (both sides
//! are only reached once every client's messages are read).

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Item, ItemKind, Rotation, StackLimits};
use shared::poi::PoiKind;
use shared::protocol::{
    ClientLink, ClientMessage, ServerMessage, TradeAsk, TradeEnd, TradeNews, local_pair,
};
use shared::spot::Spot;
use shared::trade::{Offer, Refusal, TradingSetting};
use shared::world::WorldSeed;

use crate::CharacterId;
use crate::ServerWorld;
use crate::connections::tests::{HELLO, tick_both};
use crate::connections::{Client, Connections};

const CASTLE: ClientMessage = ClientMessage::DevEnterSite {
    kind: PoiKind::Castle,
    seed: 7,
    level: 0,
    ruin: 0,
};

/// Two players side by side in a castle, two cells apart, each carrying a
/// dagger (ids 11 and 12).
pub(super) struct Two {
    pub(super) connections: Connections,
    world: ServerWorld,
    pub(super) ends: [ClientLink; 2],
    at: (i64, i64),
}

impl Two {
    pub(super) fn new() -> Self {
        let mut connections = Connections::default();
        let ends = [1, 2].map(|n| {
            let (end, link) = local_pair();
            connections.add_playing(link, CharacterId(Id::for_test(n)));
            end.send(&HELLO);
            end
        });
        let mut two = Self {
            connections,
            world: ServerWorld::new(WorldSeed::new(1)),
            ends,
            at: (0, 0),
        };
        two.tick();
        for end in &two.ends {
            end.send(&CASTLE);
        }
        two.tick();
        let visit = two.connections.clients[0].visit.as_ref().unwrap();
        two.at = visit.room_to_walk_east(8);
        for n in 0..2 {
            two.teleport(n, (two.at.0 + 2 * n as i64, two.at.1));
            let client = &mut two.connections.clients[n];
            client.inventory.items.clear();
            let dagger = Item::new(Id::for_test(11 + n as u128), ItemKind::Dagger);
            (client
                .inventory
                .give(dagger, StackLimits::NONE, &mut crate::ids::new_id))
            .unwrap();
        }
        two.tick();
        two
    }

    fn teleport(&mut self, n: usize, cell: (i64, i64)) {
        let Spot { x, y } = Spot::middle_of(cell);
        self.ends[n].send(&ClientMessage::DevTeleport { x, y });
    }

    pub(super) fn client(&self, n: usize) -> &Client {
        &self.connections.clients[n]
    }

    fn id(n: usize) -> Id {
        Id::for_test(n as u128 + 1)
    }

    pub(super) fn send(&mut self, n: usize, ask: TradeAsk) {
        self.ends[n].send(&ClientMessage::Trade(ask));
    }

    /// Player `n` locks in to the trade as it stands.
    pub(super) fn lock(&mut self, n: usize) {
        let version = self.client(n).trade.dealing.as_ref().unwrap().version;
        self.send(n, TradeAsk::Lock { version });
    }

    /// One tick, and the trade news each was told.
    pub(super) fn tick(&mut self) -> [Vec<TradeNews>; 2] {
        tick_both(&mut self.connections, &mut self.world);
        [0, 1].map(|n| {
            let answers = std::iter::from_fn(|| self.ends[n].receive().ok().flatten());
            let news = answers.filter_map(|answer| match answer {
                ServerMessage::Trade(news) => Some(news),
                _ => None,
            });
            news.collect()
        })
    }

    /// Player 0 opens a trade with player 1, who allows it.
    pub(super) fn opened(&mut self) {
        self.ends[0].send(&ClientMessage::OpenTrade { with: Self::id(1) });
        let [first, second] = self.tick();
        assert!(first.contains(&TradeNews::Asking { with: Self::id(1) }));
        assert!(matches!(&second[..], [TradeNews::Asked { by, .. }] if *by == Self::id(0)));
        let allow = TradeAsk::Answer {
            by: Self::id(0),
            allow: true,
        };
        self.send(1, allow);
        let [first, second] = self.tick();
        assert!(
            first
                .iter()
                .any(|news| matches!(news, TradeNews::Between(_)))
        );
        assert!(
            second
                .iter()
                .any(|news| matches!(news, TradeNews::Between(_)))
        );
    }
}

pub(super) fn offer(item: u128) -> TradeAsk {
    TradeAsk::Offer(offer_of(item))
}

fn offer_of(item: u128) -> Offer {
    Offer {
        item: Id::for_test(item),
        count: 1,
        x: 0,
        y: 0,
        rotation: Rotation::None,
    }
}

pub(super) fn locks(news: &[TradeNews]) -> Option<(bool, bool)> {
    news.iter().rev().find_map(|news| match news {
        TradeNews::Between(between) => Some((between.mine.locked, between.theirs.locked)),
        _ => None,
    })
}

pub(super) fn ended(news: &[TradeNews]) -> Option<TradeEnd> {
    news.iter().find_map(|news| match news {
        TradeNews::Ended { why, .. } => Some(*why),
        _ => None,
    })
}

pub(super) fn refused(news: &[TradeNews]) -> Option<Refusal> {
    news.iter().find_map(|news| match news {
        TradeNews::Refused(why) => Some(*why),
        _ => None,
    })
}

#[test]
fn both_locked_in_swaps_into_the_receive_boxes() {
    let mut two = Two::new();
    two.opened();
    two.send(0, offer(11));
    two.tick();
    two.lock(0);
    let [_, second] = two.tick();
    assert_eq!(
        locks(&second),
        Some((false, true)),
        "the other sees it locked"
    );
    // A change to a side unlocks both.
    two.send(
        0,
        TradeAsk::Unsell {
            item: Id::for_test(11),
        },
    );
    two.send(0, offer(11));
    let [first, _] = two.tick();
    assert_eq!(locks(&first), Some((false, false)));
    assert!(
        two.client(0).inventory.find(Id::for_test(11)).is_some(),
        "nothing moved"
    );
    two.send(1, offer(12));
    two.tick();
    two.lock(0);
    two.lock(1);
    two.world.save_soon = false;
    let [first, second] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::Exchanged));
    assert_eq!(ended(&second), Some(TradeEnd::Exchanged));
    assert!(two.world.save_soon, "both saved together");
    for (n, gave, got) in [(0, 11, 12), (1, 12, 11)] {
        let client = two.client(n);
        assert!(client.inventory.find(Id::for_test(gave)).is_none());
        assert!(
            client.inventory.find(Id::for_test(got)).is_none(),
            "in the box"
        );
        let received = &client.trade.received().items;
        assert_eq!(
            received.iter().map(|item| item.id).collect::<Vec<_>>(),
            [Id::for_test(got)]
        );
        assert_eq!(client.trade.to_save().received.items.len(), 1, "saved");
    }
    // No trade starts while the box isn't empty, a shop's neither.
    two.ends[0].send(&ClientMessage::OpenTrade { with: Two::id(1) });
    let [first, _] = two.tick();
    assert_eq!(refused(&first), Some(Refusal::Unclaimed));
    two.send(0, TradeAsk::TakeAll);
    let [first, _] = two.tick();
    assert!(first.contains(&TradeNews::Received(Default::default())));
    assert!(two.client(0).inventory.find(Id::for_test(12)).is_some());
}

#[test]
fn the_setting_decides_how_a_trade_opens() {
    let mut two = Two::new();
    two.ends[1].send(&ClientMessage::SetTrading(TradingSetting::Never));
    let [_, second] = two.tick();
    assert!(second.contains(&TradeNews::Setting(TradingSetting::Never)));
    assert!(two.client(1).never_trades());
    two.ends[0].send(&ClientMessage::OpenTrade { with: Two::id(1) });
    let [first, _] = two.tick();
    assert_eq!(refused(&first), Some(Refusal::Never));

    two.ends[1].send(&ClientMessage::SetTrading(TradingSetting::Allow));
    two.ends[0].send(&ClientMessage::OpenTrade { with: Two::id(1) });
    let [first, second] = two.tick();
    assert!(
        first
            .iter()
            .any(|news| matches!(news, TradeNews::Between(_)))
    );
    assert!(
        second
            .iter()
            .any(|news| matches!(news, TradeNews::Between(_)))
    );
}

#[test]
fn being_denied_closing_or_walking_away_moves_nothing() {
    let mut two = Two::new();
    two.ends[0].send(&ClientMessage::OpenTrade { with: Two::id(1) });
    two.tick();
    two.send(
        1,
        TradeAsk::Answer {
            by: Two::id(0),
            allow: false,
        },
    );
    let [first, _] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::Denied));

    two.opened();
    two.send(1, TradeAsk::Close);
    let [first, _] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::Closed));

    two.opened();
    two.send(0, offer(11));
    two.tick();
    two.teleport(1, (two.at.0 + 8, two.at.1));
    let [first, second] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::OutOfReach));
    assert_eq!(ended(&second), Some(TradeEnd::OutOfReach));
    assert!(two.client(0).inventory.find(Id::for_test(11)).is_some());
    assert!(two.client(0).trade.received().is_empty());
}

#[test]
fn an_npc_takes_what_is_offered() {
    let mut two = Two::new();
    let cell = (two.at.0 + 1, two.at.1);
    let population = two.world.populations.0.values_mut().next().unwrap();
    let npc = population.remake_for_test(0, CreatureKind::Human, cell).id;
    two.ends[0].send(&ClientMessage::OpenTrade { with: npc });
    let [first, _] = two.tick();
    let theirs = first.iter().find_map(|news| match news {
        TradeNews::Between(between) => Some(between.theirs.clone()),
        _ => None,
    });
    assert!(
        theirs.expect("it opens").locked,
        "an NPC is always locked in"
    );
    two.lock(0);
    let [first, _] = two.tick();
    assert_eq!(refused(&first), Some(Refusal::Nothing));
    two.send(0, offer(11));
    two.lock(0);
    let [first, _] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::Exchanged));
    assert!(two.client(0).inventory.find(Id::for_test(11)).is_none());
    assert!(
        two.client(0).trade.received().is_empty(),
        "nothing comes back"
    );
}

/// Player 0's own hireling beside them, paid 40 a day, owning nothing; and
/// a made sword (14) carried beside the bare dagger (11).
fn with_bare_hireling(two: &mut Two) -> (Id, (crate::storage::SiteId, u32)) {
    use crate::companions::{Rolled, give};
    use shared::companion::{CompanionKind, Pay};
    use shared::item::Quality;
    use shared::item_form::{ItemOrder, make_item};
    use shared::rng::Seed;
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    let client = &mut two.connections.clients[0];
    let hireling = give(client, &two.world, given, None).expect("given");
    client.companions.kept[0].save.companion.pay = Pay::new(40, 0);
    crate::companions::keep(&mut two.connections.clients, &mut two.world);
    let (place, _) = two.world.escortee_at(hireling).expect("beside them");
    for item in hireling_gear(two, hireling, place).spilled() {
        two.world.take_from_companion(place, hireling, item.id);
    }
    // The test's bare dagger (11) is no weapon worth having; a made sword is.
    let order = ItemOrder::plain(ItemKind::Sword, Quality::Common);
    let new_id = &mut crate::ids::new_id;
    let sword = make_item(
        &order,
        CreatureKind::Human,
        Id::for_test(14),
        Seed::new(5),
        None,
        new_id,
    );
    let client = &mut two.connections.clients[0];
    (client.inventory.give(sword, StackLimits::NONE, new_id)).unwrap();
    (hireling, place)
}

fn hireling_gear(
    two: &Two,
    hireling: Id,
    place: (crate::storage::SiteId, u32),
) -> shared::item::Inventory {
    let mobs = &two.world.populations.0[&place].mobs;
    let mob = mobs.iter().find(|mob| mob.id == hireling).unwrap();
    mob.companion().unwrap().gear.clone().unwrap()
}

fn morale(two: &Two) -> u8 {
    two.client(0).companions.kept[0]
        .save
        .companion
        .morale
        .value()
}

/// Asks for `item` of the hireling, at the top left of its side.
fn ask(item: u128) -> TradeAsk {
    let at = shared::trade::BoxPlace {
        x: 0,
        y: 0,
        rotation: Rotation::None,
    };
    TradeAsk::Buy {
        item: Id::for_test(item),
        at: Some(at),
    }
}

#[test]
fn ones_own_hireling_carries_anything_and_locks_on_what_it_changes_into() {
    let mut two = Two::new();
    let (hireling, place) = with_bare_hireling(&mut two);
    two.ends[0].send(&ClientMessage::OpenTrade { with: hireling });
    two.tick();
    two.send(0, offer(11));
    let [first, _] = two.tick();
    assert_eq!(refused(&first), None);
    two.send(
        0,
        TradeAsk::Offer(Offer {
            x: 4,
            ..offer_of(14)
        }),
    );
    two.lock(0);
    let [first, _] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::Exchanged));
    assert!(two.client(0).inventory.find(Id::for_test(14)).is_none());
    assert!(two.client(0).trade.received().is_empty());
    let gear = hireling_gear(&two, hireling, place);
    let sword = gear.worn.iter().find(|item| item.id == Id::for_test(14));
    assert!(sword.expect("it changed into it").locked);
    let dagger = gear.find(Id::for_test(11)).expect("it carries it");
    assert!(!dagger.locked);
}

#[test]
fn anything_it_holds_can_be_asked_for_at_a_cost_to_morale() {
    let mut two = Two::new();
    let (hireling, place) = with_bare_hireling(&mut two);
    two.ends[0].send(&ClientMessage::OpenTrade { with: hireling });
    two.tick();
    two.send(0, offer(14));
    two.lock(0);
    two.tick();
    let before = morale(&two);
    two.ends[0].send(&ClientMessage::OpenTrade { with: hireling });
    let [first, _] = two.tick();
    let told = first.iter().rev().find_map(|news| match news {
        TradeNews::Between(between) => Some(between.clone()),
        _ => None,
    });
    assert!(told.expect("opened").hireling);
    // Locked on it, the sword can still be asked for.
    two.send(0, ask(14));
    let [first, _] = two.tick();
    assert_eq!(refused(&first), None);
    two.lock(0);
    let [first, _] = two.tick();
    assert_eq!(ended(&first), Some(TradeEnd::Exchanged));
    assert!(
        hireling_gear(&two, hireling, place)
            .find(Id::for_test(14))
            .is_none()
    );
    let received = &two.client(0).trade.received().items;
    assert!(
        received
            .iter()
            .any(|item| item.id == Id::for_test(14) && !item.locked)
    );
    assert!(morale(&two) < before);
}

#[test]
fn a_taking_that_would_leave_morale_under_the_floor_is_refused() {
    use shared::companion::Morale;
    use shared::companion::morale_rules::TAKING_FLOOR;
    let mut two = Two::new();
    let (hireling, _) = with_bare_hireling(&mut two);
    two.ends[0].send(&ClientMessage::OpenTrade { with: hireling });
    two.tick();
    two.send(0, offer(14));
    two.lock(0);
    two.tick();
    let save = &mut two.connections.clients[0].companions.kept[0].save;
    save.companion.morale = Morale::new(TAKING_FLOOR);
    two.ends[0].send(&ClientMessage::OpenTrade { with: hireling });
    two.tick();
    two.send(0, ask(14));
    let [first, _] = two.tick();
    assert_eq!(refused(&first), Some(Refusal::TooUnhappy));
}

#[test]
fn cancel_doesnt_answer_being_asked() {
    let mut two = Two::new();
    two.ends[0].send(&ClientMessage::OpenTrade { with: Two::id(1) });
    two.tick();
    two.send(1, TradeAsk::Clear);
    let [_, second] = two.tick();
    assert_eq!(refused(&second), Some(Refusal::NotHere));
    assert!(two.client(1).trade.dealing.is_some(), "still asked");
}

/// Only what a hireling has room for counts as given to it.
#[test]
fn a_hireling_keeps_only_what_fits() {
    let mut two = Two::new();
    let (hireling, place) = with_bare_hireling(&mut two);
    let stones = (0..3_000).map(|n| Item::new(Id::for_test(1_000 + n), ItemKind::Stone));
    let stones: Vec<Item> = stones.collect();
    let few = stones[..2].to_vec();
    assert_eq!(two.world.would_keep(place, hireling, few.clone()), few);
    let kept = two.world.would_keep(place, hireling, stones.clone());
    assert!(kept.len() < stones.len(), "{}", kept.len());
    let gear = hireling_gear(&two, hireling, place);
    assert!(gear.items.is_empty(), "only tried, not given");
}

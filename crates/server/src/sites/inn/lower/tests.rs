use shared::id::Id;
use shared::inn::{self, spots};
use shared::item::{Item, ItemKind};
use shared::protocol::{CharacterId, ClientLink, ClientMessage, ServerMessage};
use shared::spot::Spot;
use shared::world::WorldSeed;

use super::{copy_of, keep_groups_apart};
use crate::connections::Client;
use crate::connections::tests::TestClient;
use crate::sites::inn::{InnMove, close_empty_inns, move_inn};
use crate::storage::SiteId;
use crate::{ServerWorld, ServerWorlds};

/// Characters 1 to `n` in instance 1 of the inn, in no group, the worlds, and
/// the players' ends of their connections, open for as long as they are kept.
fn at_the_inn(n: u128) -> (Vec<Client>, ServerWorlds, Vec<ClientLink>) {
    let (clients, ends) = (1..=n)
        .map(|n| {
            let mut test = TestClient::new();
            test.send(&[ClientMessage::DevToInn]);
            let mut client = test.client;
            client.character_id = Some(CharacterId(Id::for_test(n)));
            (client, test.end)
        })
        .unzip();
    let world = ServerWorld::new(WorldSeed::new(1));
    (clients, ServerWorlds::with_home(world), ends)
}

/// Puts these characters in a group together, and in no other.
fn group(clients: &mut [Client], of: &[u128]) {
    for &n in of {
        let mates = of.iter().filter(|&&m| m != n).map(|&m| Id::for_test(m));
        clients[n as usize - 1].set_mates_for_test(mates.collect());
    }
}

fn go(clients: &mut [Client], worlds: &mut ServerWorlds, i: usize, going: InnMove) {
    clients[i].inn.moving = Some(going);
    assert!(move_inn(clients, i, worlds));
}

/// Which copy each is on.
fn copies(clients: &[Client]) -> Vec<Option<u32>> {
    clients.iter().map(copy_of).collect()
}

/// Where someone is: the site, the floor and the cell.
fn place(client: &Client) -> (SiteId, u32, (i64, i64)) {
    let visit = client.visit.as_ref().expect("in the inn");
    (visit.id(), visit.index(), visit.position())
}

const TOP: (SiteId, u32, (i64, i64)) = (SiteId::InnInstance(1), inn::GROUND, spots::STAIR_DOWN);

#[test]
fn the_kitchens_stairs_go_down_and_back_up() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    let visit = test.client.visit.as_mut().expect("in the inn");
    visit.move_for_test(spots::STAIR_DOWN);
    let answers = test.send(&[ClientMessage::Down]);
    let info = answers.iter().find_map(|message| match message {
        ServerMessage::EnterLevel(info) => Some(info.clone()),
        _ => None,
    });
    let info = info.expect("onto another level");
    assert_eq!((info.index, info.storey(info.index)), (inn::LOWER, -1));
    let below = (SiteId::InnLower(1), inn::LOWER, spots::STAIR_DOWN);
    assert_eq!(place(&test.client), below);
    assert!(crate::sites::in_inn(&test.client), "as peaceful as the inn");
    test.send(&[ClientMessage::Up]);
    assert_eq!(place(&test.client), TOP);
}

#[test]
fn each_group_has_its_own_copy() {
    let (mut clients, mut worlds, _ends) = at_the_inn(5);
    group(&mut clients, &[1, 3]);
    group(&mut clients, &[2, 4]);
    for i in 0..5 {
        go(&mut clients, &mut worlds, i, InnMove::Down);
    }
    let apart = [Some(1), Some(2), Some(1), Some(2), Some(3)];
    assert_eq!(copies(&clients), apart);
    // Nothing moves anyone while the groups stay as they are.
    keep_groups_apart(&mut clients, &mut worlds);
    assert_eq!(copies(&clients), apart);
}

#[test]
fn leaving_the_group_puts_one_at_the_top_of_the_stairs() {
    let (mut clients, mut worlds, _ends) = at_the_inn(3);
    group(&mut clients, &[1, 2, 3]);
    for i in 0..3 {
        go(&mut clients, &mut worlds, i, InnMove::Down);
    }
    clients[0].leave_group_for_test();
    group(&mut clients, &[2, 3]);
    keep_groups_apart(&mut clients, &mut worlds);
    assert_eq!(place(&clients[0]), TOP);
    assert_eq!(copies(&clients), [None, Some(1), Some(1)]);
    // Of the last two, the one who leaves goes, not the one left.
    clients[1].leave_group_for_test();
    clients[2].set_mates_for_test(Vec::new());
    keep_groups_apart(&mut clients, &mut worlds);
    assert_eq!(place(&clients[1]), TOP);
    assert_eq!(copies(&clients), [None, None, Some(1)]);
}

#[test]
fn strangers_are_never_left_on_one_copy() {
    let (mut clients, mut worlds, _ends) = at_the_inn(2);
    group(&mut clients, &[1, 2]);
    for i in 0..2 {
        go(&mut clients, &mut worlds, i, InnMove::Down);
    }
    // However the group came to an end.
    clients[0].set_mates_for_test(Vec::new());
    clients[1].set_mates_for_test(Vec::new());
    keep_groups_apart(&mut clients, &mut worlds);
    assert_eq!(copies(&clients), [Some(1), None]);
}

fn ground(worlds: &mut ServerWorlds, copy: u32) -> Vec<Id> {
    let world = worlds.home_mut();
    let level = world.site(SiteId::InnLower(copy)).levels.get(&inn::LOWER);
    let bags = level.expect("the floor").ground.0.values();
    bags.flatten().map(|item| item.id).collect()
}

fn drop_at(worlds: &mut ServerWorlds, copy: u32, id: Id, at: (i64, i64)) {
    let site = worlds.home_mut().site_mut(SiteId::InnLower(copy));
    let level = site.levels.get_mut(&inn::LOWER).expect("the floor");
    let bag = level.ground.entry(Spot::middle_of(at)).or_default();
    bag.push(Item::new(id, ItemKind::Dagger));
}

#[test]
fn joining_a_group_brings_two_copies_together() {
    let (mut clients, mut worlds, _ends) = at_the_inn(2);
    for i in 0..2 {
        go(&mut clients, &mut worlds, i, InnMove::Down);
    }
    assert_eq!(copies(&clients), [Some(1), Some(2)]);
    let at = (20, 7);
    clients[1].visit.as_mut().expect("below").move_for_test(at);
    drop_at(&mut worlds, 1, Id::for_test(50), at);
    drop_at(&mut worlds, 2, Id::for_test(51), at);
    group(&mut clients, &[1, 2]);
    keep_groups_apart(&mut clients, &mut worlds);
    assert_eq!(copies(&clients), [Some(1), Some(1)]);
    assert_eq!(place(&clients[1]).2, at, "where they stood");
    let lying = [Id::for_test(50), Id::for_test(51)];
    assert_eq!(ground(&mut worlds, 1), lying);
}

#[test]
fn what_is_left_goes_with_the_last_to_leave() {
    let (mut clients, mut worlds, _ends) = at_the_inn(2);
    group(&mut clients, &[1, 2]);
    for i in 0..2 {
        go(&mut clients, &mut worlds, i, InnMove::Down);
    }
    drop_at(&mut worlds, 1, Id::for_test(50), (20, 7));
    go(&mut clients, &mut worlds, 0, InnMove::Up);
    close_empty_inns(&clients, &mut worlds);
    assert_eq!(ground(&mut worlds, 1), [Id::for_test(50)]);
    go(&mut clients, &mut worlds, 1, InnMove::Up);
    close_empty_inns(&clients, &mut worlds);
    assert!(worlds.home_mut().open_lowers().is_empty());
    assert_eq!(place(&clients[1]), TOP);
    go(&mut clients, &mut worlds, 1, InnMove::Down);
    assert!(ground(&mut worlds, 1).is_empty());
}

/// The instance above stays open, and their place in it kept.
#[test]
fn someone_below_keeps_their_instance() {
    let (mut clients, mut worlds, _ends) = at_the_inn(1);
    go(&mut clients, &mut worlds, 0, InnMove::Down);
    assert_eq!(super::instance_of(&clients[0]), Some(1));
    go(&mut clients, &mut worlds, 0, InnMove::Up);
    go(&mut clients, &mut worlds, 0, InnMove::Down);
    close_empty_inns(&clients, &mut worlds);
    assert_eq!(worlds.home_mut().open_inns(), [1]);
}

/// Logging back in below: onto a copy of the floor, where they were.
#[test]
fn coming_back_to_a_save_below() {
    let (mut clients, mut worlds, _ends) = at_the_inn(1);
    let at = Spot::middle_of((20, 30));
    clients[0].visit = None;
    clients[0].inn.from = None;
    let into = InnMove::In {
        at: Some((inn::LOWER, at)),
    };
    go(&mut clients, &mut worlds, 0, into);
    assert_eq!(
        place(&clients[0]),
        (SiteId::InnLower(1), inn::LOWER, (20, 30))
    );
    go(&mut clients, &mut worlds, 0, InnMove::Up);
    assert_eq!(place(&clients[0]), TOP);
}

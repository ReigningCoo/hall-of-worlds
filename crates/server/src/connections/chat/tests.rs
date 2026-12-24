//! Chat through `ask_chat` and `deliver_chat`, with clients made by hand.

use shared::chat::{ChatAsk, ChatKind, ChatLine, MAX_CHAT, SystemLine, Where};
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_text::{item_token, items_in};
use shared::protocol::{CharacterId, ClientLink, GuestToken, ServerMessage, local_pair};
use shared::role::{MODERATED, OWNER, RoleId};
use shared::spot::Spot;
use shared::world::{WorldId, WorldSeed};

use super::{ChatItems, ask_chat, deliver_chat};
use crate::ServerWorld;
use crate::accounts::{Accounts, LoginKey};
use crate::connections::tests::answers;
use crate::connections::{Client, Phase};
use crate::roles::{Actor, Change};

const NAMES: [&str; 3] = ["Brin", "Mara Tull", "Odo"];

/// Three players on the same planet, playing, and their ends.
struct Room {
    clients: Vec<Client>,
    ends: Vec<ClientLink>,
    world: ServerWorld,
    accounts: Accounts,
    items: ChatItems,
}

impl Room {
    fn new() -> Self {
        let world = ServerWorld::new(WorldSeed::new(1));
        let (mut clients, mut ends) = (Vec::new(), Vec::new());
        for (n, name) in NAMES.iter().enumerate() {
            let (end, link) = local_pair();
            let mut client = Client::new(link, Some(CharacterId(Id::for_test(n as u128 + 1))));
            client.phase = Phase::Playing;
            client.name = (*name).into();
            client.world = Some(WorldId(uuid::Uuid::from_u128(1)));
            clients.push(client);
            ends.push(end);
        }
        Self {
            clients,
            ends,
            world,
            accounts: Accounts::default(),
            items: ChatItems::default(),
        }
    }

    /// Client `n` sends this, and everything is delivered.
    fn ask(&mut self, n: usize, ask: ChatAsk) {
        let client = &mut self.clients[n];
        assert!(ask_chat(client, ask, &self.world, &mut self.accounts));
        let groups = crate::connections::group::Groups::default();
        deliver_chat(&mut self.clients, &mut self.items, &groups);
    }

    /// The chat lines client `n` has been told since last asked.
    fn heard(&self, n: usize) -> Vec<ChatLine> {
        let told = answers(&self.ends[n]).into_iter();
        told.filter_map(|told| match told {
            ServerMessage::Chat(line) => Some(line),
            _ => None,
        })
        .collect()
    }

    fn say(&mut self, n: usize, text: &str) {
        self.ask(n, ChatAsk::Say(text.into()));
    }
}

fn system(line: SystemLine) -> Vec<ChatLine> {
    vec![ChatLine::system(line)]
}

#[test]
fn said_lines_reach_everyone_coloured_by_where_the_speaker_is() {
    let mut room = Room::new();
    // Brin in the Hall; Odo on another planet.
    room.clients[0].character.hall = Some(Spot { x: 0, y: 0 });
    room.clients[2].world = Some(WorldId(uuid::Uuid::from_u128(2)));
    room.say(1, " hello\nall ");
    let to_brin = room.heard(0);
    assert_eq!(to_brin.len(), 1);
    assert_eq!(to_brin[0].kind, ChatKind::Say);
    assert_eq!(to_brin[0].name, "Mara Tull");
    assert_eq!(to_brin[0].text, "hello all");
    assert_eq!(to_brin[0].place, Where::Same);
    assert_eq!(room.heard(1)[0].place, Where::Same);
    assert_eq!(room.heard(2)[0].place, Where::Elsewhere);
    room.ask(0, ChatAsk::Me("waves".into()));
    let to_odo = room.heard(2);
    assert_eq!(
        (to_odo[0].kind, to_odo[0].place),
        (ChatKind::Me, Where::HallOrInn)
    );
    // Nothing said, nothing sent.
    room.heard(1);
    room.say(0, "   ");
    assert!(room.heard(1).is_empty());
}

#[test]
fn tells_reach_only_the_one_named_and_come_back_to_the_teller() {
    let mut room = Room::new();
    room.ask(
        0,
        ChatAsk::Tell {
            to: "mara  tull".into(),
            text: "psst".into(),
        },
    );
    let to_mara = room.heard(1);
    assert_eq!(to_mara.len(), 1);
    assert_eq!(
        (to_mara[0].kind, to_mara[0].name.as_str()),
        (ChatKind::TellFrom, "Brin")
    );
    let to_brin = room.heard(0);
    assert_eq!(to_brin.len(), 1);
    assert_eq!(
        (to_brin[0].kind, to_brin[0].name.as_str()),
        (ChatKind::TellTo, "Mara Tull")
    );
    assert!(room.heard(2).is_empty());

    room.ask(
        0,
        ChatAsk::Tell {
            to: "Nobody".into(),
            text: "hi".into(),
        },
    );
    let name = "Nobody".into();
    assert_eq!(room.heard(0), system(SystemLine::NotOnline { name }));
    assert!(room.heard(1).is_empty());
}

#[test]
fn lines_too_long_too_fast_or_from_the_moderated_are_refused() {
    let mut room = Room::new();
    room.say(0, &"x".repeat(MAX_CHAT + 1));
    assert_eq!(room.heard(0), system(SystemLine::TooLong));
    assert!(room.heard(1).is_empty());
    // The refused line counted too.
    for _ in 1..shared::chat::RATE_LINES {
        room.say(0, "hi");
    }
    assert_eq!(room.heard(1).len(), shared::chat::RATE_LINES as usize - 1);
    room.say(0, "hi");
    assert!(room.heard(1).is_empty());
    assert_eq!(
        room.heard(0).last(),
        Some(&ChatLine::system(SystemLine::TooFast))
    );

    let account = room.accounts.log_in(&LoginKey::Test("loud")).unwrap();
    let moderated = RoleId::new(MODERATED);
    let change = Change {
        to: &moderated,
        until: None,
        reason: "",
    };
    let roles = &mut room.accounts.roles;
    roles
        .set_role(Actor::Server, account, false, change, 0)
        .unwrap();
    let held = roles.held(account, false, 0);
    room.clients[2].take_role(held, &room.accounts.roles);
    room.heard(2);
    room.say(2, "hi");
    assert_eq!(room.heard(2), system(SystemLine::NotAllowed));
    assert!(room.heard(1).is_empty());
}

#[test]
fn items_shown_must_be_carried_and_are_kept_as_they_were() {
    let mut room = Room::new();
    let dagger = Item::new(Id::for_test(50), ItemKind::Dagger);
    let inventory = &mut room.clients[0].inventory;
    (inventory.give(dagger, StackLimits::NONE, &mut crate::ids::new_id)).unwrap();
    room.say(0, &format!("look: {}", item_token(Id::for_test(50))));
    let heard = room.heard(1);
    let shown = items_in(&heard[0].text);
    assert_eq!(shown.len(), 1);
    assert_ne!(shown[0], Id::for_test(50));
    let kept = room.items.find(shown[0]).expect("a snapshot");
    assert_eq!(kept.kind, ItemKind::Dagger);
    // Gone from the pack, the snapshot stays.
    room.clients[0].inventory.items.clear();
    assert!(room.items.find(shown[0]).is_some());
    room.heard(0);

    room.say(0, &format!("and {}", item_token(Id::for_test(50))));
    assert_eq!(room.heard(0), system(SystemLine::NotCarried));
    assert!(room.heard(1).is_empty());
}

#[test]
fn the_claim_code_makes_the_owner_and_anything_else_is_unknown() {
    let mut room = Room::new();
    let code = room.accounts.roles.start_claim().unwrap().unwrap();
    // No account (a test's own player): unknown.
    room.ask(1, ChatAsk::Claim(code.clone()));
    assert_eq!(room.heard(1), system(SystemLine::UnknownCommand));

    let guest = LoginKey::Guest(GuestToken([3; 32]));
    room.clients[2].account = Some(room.accounts.log_in(&guest).unwrap());
    room.ask(2, ChatAsk::Claim(code.clone()));
    assert_eq!(room.heard(2), system(SystemLine::ClaimGuest));

    let account = room.accounts.log_in(&LoginKey::Test("good")).unwrap();
    room.clients[0].account = Some(account);
    room.ask(0, ChatAsk::Claim("wrong".into()));
    assert_eq!(room.heard(0), system(SystemLine::UnknownCommand));
    room.ask(0, ChatAsk::Claim(code.clone()));
    assert_eq!(room.heard(0), system(SystemLine::Claimed));
    let held = room.accounts.roles.held(account, false, 0);
    assert!(held.badge.id.is(OWNER));
    // Once only.
    room.ask(0, ChatAsk::Claim(code));
    assert_eq!(room.heard(0), system(SystemLine::UnknownCommand));
    // Nobody else heard any of it.
    assert!(room.heard(1).is_empty());
}

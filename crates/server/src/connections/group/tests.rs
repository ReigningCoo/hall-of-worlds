//! Groups through queued asks and `run`, with clients made by hand.

use shared::chat::{ChatKind, ChatLine};
use shared::group::{GroupAsk, GroupNews, GroupRefusal, INVITE_SECONDS};
use shared::id::Id;
use shared::protocol::{CharacterId, ClientLink, ServerMessage, local_pair};
use std::time::{Duration, Instant};

use super::{Groups, run};
use crate::connections::chat::{ChatItems, deliver_chat};
use crate::connections::tests::answers;
use crate::connections::{Client, Phase};

mod found;
mod slots;
mod whereabouts;

const NAMES: [&str; 4] = ["Brin", "Mara Tull", "Odo", "Pell"];

/// Four players, playing, and their ends; groups of at most `size`.
struct Room {
    clients: Vec<Client>,
    ends: Vec<ClientLink>,
    groups: Groups,
    size: u8,
    now: Instant,
}

impl Room {
    fn new(size: u8) -> Self {
        let (mut clients, mut ends) = (Vec::new(), Vec::new());
        for (n, name) in NAMES.iter().enumerate() {
            let (end, link) = local_pair();
            let mut client = Client::new(link, Some(CharacterId(Id::for_test(n as u128 + 1))));
            client.phase = Phase::Playing;
            client.name = (*name).into();
            clients.push(client);
            ends.push(end);
        }
        Self {
            clients,
            ends,
            groups: Groups::default(),
            size,
            now: Instant::now(),
        }
    }

    fn id(&self, n: usize) -> Id {
        self.clients[n].entity_id()
    }

    /// Client `n` asks this, and a tick passes.
    fn ask(&mut self, n: usize, ask: GroupAsk) {
        self.clients[n].ask_group(ask);
        self.tick();
    }

    fn tick(&mut self) {
        let (clients, groups) = (&mut self.clients, &mut self.groups);
        run(clients, groups, 0, self.size, self.now);
    }

    fn invite(&mut self, n: usize, name: &str) {
        self.ask(n, GroupAsk::Invite(name.into()));
    }

    /// `n` invites `m` and `m` allows it.
    fn join(&mut self, n: usize, m: usize) {
        self.invite(n, NAMES[m]);
        let by = self.id(n);
        self.ask(m, GroupAsk::Answer { by, allow: true });
    }

    /// The group news client `n` has been told since last asked.
    fn news(&self, n: usize) -> Vec<GroupNews> {
        let told = answers(&self.ends[n]).into_iter();
        told.filter_map(|told| match told {
            ServerMessage::Group(news) => Some(news),
            _ => None,
        })
        .collect()
    }

    /// The last `Members` client `n` was told: leader, members, invited.
    fn members(&self, n: usize) -> Option<(Id, Vec<Id>, Vec<Id>)> {
        self.news(n).into_iter().rev().find_map(|news| match news {
            GroupNews::Members {
                leader,
                members,
                invited,
                ..
            } => Some((
                leader,
                members.iter().map(|member| member.id).collect(),
                invited.iter().map(|(id, _)| *id).collect(),
            )),
            _ => None,
        })
    }

    fn refused(&self, n: usize) -> Vec<GroupRefusal> {
        let news = self.news(n).into_iter();
        news.filter_map(|news| match news {
            GroupNews::Refused(why) => Some(why),
            _ => None,
        })
        .collect()
    }

    fn log_out(&mut self, n: usize) {
        self.clients[n].phase = Phase::Greeting;
        self.tick();
    }

    fn log_in(&mut self, n: usize) {
        self.clients[n].phase = Phase::Playing;
        self.tick();
    }
}

#[test]
fn an_invite_allowed_makes_a_group_led_by_the_inviter() {
    let mut room = Room::new(6);
    room.invite(0, "mara tull");
    let invited = room.news(1);
    let by = room.id(0);
    assert!(invited.contains(&GroupNews::Invited {
        by,
        name: "Brin".into()
    }));
    assert_eq!(room.members(0), Some((by, vec![by], vec![room.id(1)])));
    room.ask(1, GroupAsk::Answer { by, allow: true });
    let both = vec![by, room.id(1)];
    assert_eq!(room.members(0), Some((by, both.clone(), vec![])));
    assert_eq!(room.members(1), Some((by, both, vec![])));
}

#[test]
fn a_denied_invite_tells_the_inviter_and_ends_the_group_of_one() {
    let mut room = Room::new(6);
    room.invite(0, "Odo");
    let by = room.id(0);
    room.news(0);
    room.ask(2, GroupAsk::Answer { by, allow: false });
    let news = room.news(0);
    let denied = GroupNews::Refused(GroupRefusal::Denied { name: "Odo".into() });
    assert!(news.contains(&denied), "{news:?}");
    assert!(news.contains(&GroupNews::Ended), "{news:?}");
    assert_eq!(room.groups.count(), 0);
}

#[test]
fn invites_are_refused_for_good_reasons() {
    let mut room = Room::new(6);
    room.invite(0, "Nobody");
    room.invite(0, "Brin");
    let not_online = GroupRefusal::NotOnline {
        name: "Nobody".into(),
    };
    assert_eq!(room.refused(0), vec![not_online, GroupRefusal::Yourself]);
    room.join(0, 1);
    room.invite(1, "Odo");
    assert_eq!(room.refused(1), vec![GroupRefusal::NotLeader]);
    room.invite(2, "Brin");
    let in_group = GroupRefusal::InGroup {
        name: "Brin".into(),
    };
    assert_eq!(room.refused(2), vec![in_group]);
    room.invite(0, "Odo");
    room.invite(3, "Odo");
    let waiting = GroupRefusal::Invited { name: "Odo".into() };
    assert_eq!(room.refused(3), vec![waiting]);
}

#[test]
fn pending_invites_count_towards_the_limit() {
    let mut room = Room::new(3);
    room.join(0, 1);
    room.invite(0, "Odo");
    room.invite(0, "Pell");
    assert_eq!(room.refused(0), vec![GroupRefusal::Full { size: 3 }]);
    // Cancelling makes room, and takes the invite's requester down.
    let odo = room.id(2);
    room.ask(0, GroupAsk::Cancel(odo));
    let by = room.id(0);
    assert!(room.news(2).contains(&GroupNews::Uninvited { by }));
    room.invite(0, "Pell");
    assert!(room.refused(0).is_empty());
}

#[test]
fn invites_lapse_unanswered() {
    let mut room = Room::new(6);
    room.join(0, 1);
    room.invite(0, "Odo");
    room.news(0);
    room.now += Duration::from_secs(INVITE_SECONDS);
    room.tick();
    let lapsed = GroupRefusal::Lapsed { name: "Odo".into() };
    assert_eq!(room.refused(0), vec![lapsed]);
    let by = room.id(0);
    assert!(room.news(2).contains(&GroupNews::Uninvited { by }));
    room.ask(2, GroupAsk::Answer { by, allow: true });
    assert_eq!(room.refused(2), vec![GroupRefusal::NoInvite]);
}

#[test]
fn the_leader_removes_and_promotes_and_the_last_two_end_it() {
    let mut room = Room::new(6);
    room.join(0, 1);
    room.join(0, 2);
    let (brin, mara, odo) = (room.id(0), room.id(1), room.id(2));
    room.ask(1, GroupAsk::Remove(odo));
    assert_eq!(room.refused(1), vec![GroupRefusal::NotLeader]);
    room.ask(0, GroupAsk::Promote(mara));
    assert_eq!(room.members(2), Some((mara, vec![brin, mara, odo], vec![])));
    room.ask(1, GroupAsk::Remove(odo));
    assert!(room.news(2).contains(&GroupNews::Ended));
    room.ask(0, GroupAsk::Leave);
    assert!(room.news(0).contains(&GroupNews::Ended));
    assert!(room.news(1).contains(&GroupNews::Ended));
    assert_eq!(room.groups.count(), 0);
}

#[test]
fn a_leader_logging_out_hands_on_and_stays_greyed_until_all_are_gone() {
    let mut room = Room::new(6);
    room.join(0, 1);
    let (brin, mara) = (room.id(0), room.id(1));
    room.log_out(0);
    let news = room.news(1);
    let greyed = news.iter().rev().find_map(|news| match news {
        GroupNews::Members {
            leader, members, ..
        } => Some((*leader, members[0].online)),
        _ => None,
    });
    assert_eq!(greyed, Some((mara, false)));
    room.log_in(0);
    assert_eq!(room.members(0), Some((mara, vec![brin, mara], vec![])));
    room.log_out(0);
    room.log_out(1);
    assert_eq!(room.groups.count(), 0);
}

#[test]
fn members_hear_each_others_vitals_and_effects() {
    let mut room = Room::new(6);
    room.join(0, 1);
    let brin = room.id(0);
    let told = answers(&room.ends[1]);
    let vitals = told
        .iter()
        .any(|told| matches!(told, ServerMessage::Vitals { who: Some(who), .. } if *who == brin));
    let effects = told.iter().any(
        |told| matches!(told, ServerMessage::Group(GroupNews::Effects { who, .. }) if *who == brin),
    );
    assert!(vitals && effects);
    // Brin's own Health being sent tells Mara too.
    room.clients[0].vitals_changed();
    room.tick();
    let told = answers(&room.ends[1]);
    assert!(told.iter().any(|told| {
        matches!(told, ServerMessage::Vitals { who: Some(who), .. } if *who == brin)
    }));
}

#[test]
fn group_lines_reach_only_the_group() {
    let mut room = Room::new(6);
    room.join(0, 1);
    room.news(0);
    room.news(1);
    let world = crate::ServerWorld::new(shared::world::WorldSeed::new(1));
    let mut accounts = crate::accounts::Accounts::default();
    let ask = shared::chat::ChatAsk::Group("hello".into());
    let client = &mut room.clients[1];
    assert!(crate::connections::chat::ask_chat(
        client,
        ask,
        &world,
        &mut accounts
    ));
    deliver_chat(&mut room.clients, &mut ChatItems::default(), &room.groups);
    let heard = |n: usize| -> Vec<ChatLine> {
        let told = answers(&room.ends[n]).into_iter();
        told.filter_map(|told| match told {
            ServerMessage::Chat(line) => Some(line),
            _ => None,
        })
        .collect()
    };
    let (brin, mara, odo) = (heard(0), heard(1), heard(2));
    assert_eq!(brin.len(), 1);
    assert_eq!(
        (brin[0].kind, brin[0].text.as_str()),
        (ChatKind::Group, "hello")
    );
    assert_eq!(mara.len(), 1);
    assert!(odo.is_empty());
}

#[test]
fn members_are_noted_as_each_others_mates() {
    let mut room = Room::new(6);
    room.join(0, 1);
    let (a, b, c) = (room.id(0), room.id(1), room.id(2));
    assert!(room.clients[0].in_group_with(b));
    assert!(room.clients[1].in_group_with(a));
    assert!(!room.clients[0].in_group_with(c));
    assert!(!room.clients[2].in_group_with(a));
    room.ask(1, GroupAsk::Leave);
    assert!(!room.clients[0].in_group_with(b));
    assert!(!room.clients[1].in_group_with(a));
}

#[test]
fn a_group_is_held_back_by_anyone_who_hasnt_won_even_logged_out() {
    let mut room = Room::new(6);
    room.clients[0].endgame.saved.won = true;
    room.join(0, 1);
    room.tick();
    assert!(room.clients[0].held_back() && room.clients[1].held_back());
    assert!(!room.clients[0].past_dark_gates());
    // The mate wins: every gate works for both.
    room.clients[1].endgame.saved.won = true;
    room.tick();
    assert!(room.clients[0].past_dark_gates() && room.clients[1].past_dark_gates());
    // Not any more, and nothing better for their logging out.
    room.clients[1].endgame.saved.won = false;
    room.tick();
    room.clients[1].phase = Phase::Greeting;
    room.invite(0, NAMES[2]);
    assert!(!room.clients[0].past_dark_gates());
    // Outside any group nobody is held back.
    assert!(!room.clients[3].held_back());
}

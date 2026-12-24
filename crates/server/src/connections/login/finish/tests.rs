use shared::protocol::{
    ClientLink, ClientMessage, Credentials, DiscordLink, GuestToken, LoginReceipt, ServerMessage,
};

use super::super::super::login_tests::{Server, provider};
use super::super::super::tests::answers;
use crate::oidc::tests::{BACK, FakeProvider, come_back};

/// Asks to log in through the fake provider and logs in there: the receipt
/// the browser takes back to the game.
fn receipt(server: &mut Server, end: &ClientLink) -> LoginReceipt {
    receipt_for(server, end, ClientMessage::Login(provider("fake")))
}

fn receipt_for(server: &mut Server, end: &ClientLink, asked: ClientMessage) -> LoginReceipt {
    let told = server.send(end, asked);
    let [ServerMessage::OpenLogin { url, state }] = &told[..] else {
        panic!("{told:?}");
    };
    assert!(url.contains(state.as_str()));
    let back = come_back(server.logins.as_ref().unwrap(), url, "good");
    back.receipt().unwrap()
}

fn is_logged_in(server: &Server, client: usize) -> bool {
    let connections = server.connections.as_ref().unwrap();
    connections.clients[client].account.is_some()
}

fn failed(told: &[ServerMessage]) -> bool {
    matches!(told, [ServerMessage::LoginFailed(_)])
}

#[test]
fn a_login_waits_for_its_game_to_bring_the_receipt() {
    let fake = FakeProvider::start();
    let mut server = Server::new(Some(fake.logins("secret")));
    let (end, _) = server.connect();
    let receipt = receipt(&mut server, &end);
    server.tick();
    assert!(answers(&end).is_empty());
    assert!(!is_logged_in(&server, 0));

    let told = server.send(&end, ClientMessage::FinishLogin(receipt));
    assert!(
        matches!(told[0], ServerMessage::LoggedIn { .. }),
        "{told:?}"
    );
    assert!(is_logged_in(&server, 0));
}

#[test]
fn only_the_connection_that_began_a_login_finishes_it() {
    let fake = FakeProvider::start();
    let mut server = Server::new(Some(fake.logins("secret")));
    let (end, _) = server.connect();
    let first = receipt(&mut server, &end);

    // One that began none, then one that began its own.
    let (other, _) = server.connect();
    let told = server.send(&other, ClientMessage::FinishLogin(first));
    assert!(failed(&told), "{told:?}");
    receipt(&mut server, &other);
    let told = server.send(&other, ClientMessage::FinishLogin(first));
    assert!(failed(&told), "{told:?}");
    assert!(!is_logged_in(&server, 0) && !is_logged_in(&server, 1));

    // Nobody is disconnected for it, and each may begin again.
    let again = receipt(&mut server, &end);
    server.send(&end, ClientMessage::FinishLogin(again));
    assert!(is_logged_in(&server, 0) && !is_logged_in(&server, 1));
}

#[test]
fn beginning_again_leaves_the_first_login_unfinished() {
    let fake = FakeProvider::start();
    let mut server = Server::new(Some(fake.logins("secret")));
    let (end, _) = server.connect();
    let first = receipt(&mut server, &end);
    let second = receipt(&mut server, &end);
    let told = server.send(&end, ClientMessage::FinishLogin(first));
    assert!(failed(&told), "{told:?}");
    let told = server.send(&end, ClientMessage::FinishLogin(second));
    assert!(
        matches!(told[0], ServerMessage::LoggedIn { .. }),
        "{told:?}"
    );
}

#[test]
fn a_receipt_does_nothing_once_logged_in_another_way() {
    let fake = FakeProvider::start();
    let mut server = Server::new(Some(fake.logins("secret")));
    let (end, _) = server.connect();
    let receipt = receipt(&mut server, &end);
    let guest = Credentials::Guest(GuestToken([3; 32]));
    server.send(&end, ClientMessage::Login(guest));
    let account = server.connections.as_ref().unwrap().clients[0].account;
    let told = server.send(&end, ClientMessage::FinishLogin(receipt));
    assert!(
        matches!(
            told[..],
            [ServerMessage::DiscordLink(DiscordLink::Failed(_))]
        ),
        "{told:?}"
    );
    let clients = &server.connections.as_ref().unwrap().clients;
    assert_eq!(clients[0].account, account);
}

#[test]
fn a_link_is_only_finished_by_the_connection_that_began_it() {
    let fake = FakeProvider::start();
    let mut server = Server::new(Some(fake.discord_logins("secret", false)));
    let (end, _) = server.connect();
    let login = receipt(&mut server, &end);
    server.send(&end, ClientMessage::FinishLogin(login));
    let link = receipt_for(&mut server, &end, ClientMessage::LinkDiscord { back: BACK });

    // Another, logging in, can't use it to log in or link.
    let (other, _) = server.connect();
    receipt(&mut server, &other);
    let told = server.send(&other, ClientMessage::FinishLogin(link));
    assert!(failed(&told), "{told:?}");
    let id = server.connections.as_ref().unwrap().clients[0]
        .account
        .unwrap();
    let accounts = &mut server.connections.as_mut().unwrap().accounts;
    assert_eq!(accounts.discord_of(&id).unwrap(), None);
}

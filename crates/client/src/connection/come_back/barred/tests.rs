use super::*;

const PAGE: &str = "https://game.example.com";
const SOCKET: &str = "wss://game.example.com:443/ws";

#[test]
fn a_page_logs_in_only_to_its_own_server_at_its_login_address() {
    assert_eq!(page_barred(PAGE, SOCKET, Some(PAGE)), None);
    let with_port = "https://Game.example.com:24691";
    let socket = "wss://game.example.com:24691/ws";
    assert_eq!(page_barred(with_port, socket, Some(with_port)), None);

    let at = |address: &str| Some(Barred::Elsewhere(Some(format!("{address}/web/"))));
    // Another server, whatever it says its address is.
    let other = "wss://other.example.com/ws";
    let others = "https://other.example.com";
    assert_eq!(page_barred(PAGE, other, Some(others)), at(others));
    assert_eq!(page_barred(PAGE, other, Some(PAGE)), at(PAGE));
    // Its own server, open at another of its addresses.
    assert_eq!(page_barred(PAGE, SOCKET, Some(others)), at(others));
    let port = "https://game.example.com:8443";
    assert_eq!(page_barred(PAGE, SOCKET, Some(port)), at(port));
}

#[test]
fn odd_addresses_are_never_shown() {
    let unknown = Some(Barred::Elsewhere(None));
    for address in [
        None,
        Some("http://game.example.com"),
        Some("https://"),
        Some("https://a@game.example.com"),
        Some("https://game example.com"),
    ] {
        assert_eq!(page_barred(PAGE, SOCKET, address), unknown, "{address:?}");
    }
    // A page that isn't secure has nowhere safe to keep a receipt.
    let plain = page_barred("http://game.example.com", SOCKET, Some(PAGE));
    assert!(plain.is_some());
}

#[cfg(desktop)]
#[test]
fn a_desktop_game_can_always_be_reached() {
    assert_eq!(barred(&Target::of_url(SOCKET.into()), None), None);
}

use super::*;

fn places(in_all: usize, per_address: usize) -> Arc<Places> {
    Places::new(ConnectionLimits {
        in_all,
        per_address,
        ..Default::default()
    })
}

fn at(last: u8) -> IpAddr {
    IpAddr::from([203, 0, 113, last])
}

/// A connection and its place among those playing.
type Player = (Place, Place);

fn player(places: &Arc<Places>, from: IpAddr) -> Option<Player> {
    let connection = places.enter(from)?;
    let playing = places.play(&connection, &HeaderMap::new())?;
    Some((connection, playing))
}

#[test]
fn an_address_has_so_many_players_and_leaving_gives_a_place_back() {
    let places = places(0, 2);
    let first = player(&places, at(1)).unwrap();
    let _second = player(&places, at(1)).unwrap();
    assert!(player(&places, at(1)).is_none());
    assert!(player(&places, at(2)).is_some());
    drop(first);
    assert!(player(&places, at(1)).is_some());
}

#[test]
fn an_address_downloads_over_more_connections_than_it_has_players() {
    let places = places(0, 2);
    let mut open: Vec<Place> = (0..8).map(|_| places.enter(at(1)).unwrap()).collect();
    assert!(places.enter(at(1)).is_none(), "four times as many");
    assert!(places.enter(at(2)).is_some());
    open.pop();
    // One already open can still go on to play.
    let _playing = places.play(&open[0], &HeaderMap::new()).unwrap();
    assert!(places.enter(at(1)).is_some());
}

#[test]
fn a_full_server_still_answers_this_computer() {
    let places = places(2, 0);
    let _both = [places.enter(at(1)).unwrap(), places.enter(at(1)).unwrap()];
    assert!(places.enter(at(2)).is_none());
    assert!(places.enter(IpAddr::from([192, 168, 0, 2])).is_none());
    assert!(places.enter(IpAddr::from([127, 0, 0, 1])).is_some());
}

#[test]
fn players_sharing_a_home_network_or_a_proxy_only_count_in_all() {
    let places = places(0, 1);
    let home = IpAddr::from([192, 168, 0, 2]);
    let _many: Vec<Place> = (0..50).map(|_| places.enter(home).unwrap()).collect();
    let proxied = Places::new(ConnectionLimits {
        per_address: 1,
        behind_proxy: true,
        ..Default::default()
    });
    let _many: Vec<Place> = (0..50).map(|_| proxied.enter(at(1)).unwrap()).collect();
}

#[test]
fn a_proxys_players_count_by_what_it_says() {
    let places = Places::new(ConnectionLimits {
        in_all: 1,
        per_address: 1,
        behind_proxy: true,
        address_header: Some("x-real-ip".try_into().unwrap()),
        ..Default::default()
    });
    let mut headers = HeaderMap::new();
    headers.insert("x-real-ip", "203.0.113.7".parse().unwrap());
    // Its connection has the place in all.
    let connection = places.enter(at(1)).unwrap();
    let _first = places.play(&connection, &headers).unwrap();
    assert!(places.play(&connection, &headers).is_none());
    assert!(places.play(&connection, &HeaderMap::new()).is_some());
}

#[test]
fn nothing_is_kept_of_an_address_once_it_has_gone() {
    let places = places(0, 5);
    drop(player(&places, at(1)).unwrap());
    let taken = places.taken.lock().unwrap();
    assert!(taken.by_network.is_empty() && taken.playing.is_empty());
    assert_eq!(taken.in_all, 0);
}

#[test]
fn many_ipv6_networks_of_one_customer_have_only_a_few_addresses_worth() {
    let places = places(0, 2);
    let from = |network: u16, at: u16| {
        let address = [0x2001, 0xdb8, 1, network, 0, 0, 0, at];
        player(&places, IpAddr::from(address))
    };
    let _one = [from(0, 1).unwrap(), from(0, 2).unwrap()];
    assert!(from(0, 3).is_none(), "one /64");
    let _two = [from(1, 1).unwrap(), from(2, 1).unwrap()];
    assert!(from(3, 1).is_none(), "one /56");
    let mut wider: Vec<Player> = (1..=4).map(|n| from(n << 8, 1).unwrap()).collect();
    assert!(from(5 << 8, 1).is_none(), "one /48");
    wider.pop();
    assert!(from(5 << 8, 1).is_some());
}

#[test]
fn a_wider_ipv6_network_downloads_over_no_more_connections_than_an_address() {
    let places = places(0, 1);
    let from = |network: u16| {
        let address = [0x2001, 0xdb8, 1, network, 0, 0, 0, 1];
        places.enter(IpAddr::from(address))
    };
    let _open: Vec<Place> = (0..4).map(|n| from(n << 8).unwrap()).collect();
    assert!(from(4 << 8).is_none());
}

use super::*;

fn address(text: &str) -> IpAddr {
    text.parse().unwrap()
}

fn behind_proxy(header: Option<&str>) -> ConnectionLimits {
    ConnectionLimits::of(800, 100, true, header).unwrap()
}

#[test]
fn public_addresses_are_counted_and_a_networks_own_are_not() {
    let limits = ConnectionLimits::default();
    let counted = |text| limits.counted_peer(address(text));
    assert_eq!(counted("203.0.113.7"), Some(address("203.0.113.7")));
    assert_eq!(counted("::ffff:203.0.113.7"), Some(address("203.0.113.7")));
    for own in [
        "127.0.0.1",
        "::1",
        "192.168.1.9",
        "10.0.0.1",
        "172.17.0.1",
        "169.254.3.4",
        "100.64.0.1",
        "fd12::9",
        "fe80::1",
    ] {
        assert_eq!(counted(own), None, "{own}");
    }
}

#[test]
fn one_customers_ipv6_network_counts_as_one() {
    let limits = ConnectionLimits::default();
    let one = limits.counted_peer(address("2001:db8:1:2::1"));
    assert!(one.is_some());
    assert_eq!(one, limits.counted_peer(address("2001:db8:1:2:ffff::9")));
    assert_ne!(one, limits.counted_peer(address("2001:db8:1:3::1")));
}

#[test]
fn a_header_is_only_believed_from_a_proxy() {
    let mut headers = HeaderMap::new();
    headers.insert("x-real-ip", "203.0.113.7".parse().unwrap());
    let there = Some(address("203.0.113.7"));
    assert_eq!(
        behind_proxy(Some("X-Real-IP")).counted_player(&headers),
        there
    );
    assert_eq!(behind_proxy(None).counted_player(&headers), None);
    assert_eq!(ConnectionLimits::default().counted_player(&headers), None);
    // Without a proxy, naming one is a mistake to put right.
    assert!(ConnectionLimits::of(800, 100, false, Some("X-Real-IP")).is_err());
    assert!(ConnectionLimits::of(800, 100, true, Some("not a header")).is_err());
}

#[test]
fn the_proxys_own_word_is_the_last_one() {
    let limits = behind_proxy(Some("X-Forwarded-For"));
    let said = |text: &str| {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", text.parse().unwrap());
        limits.counted_player(&headers)
    };
    let there = Some(address("203.0.113.7"));
    assert_eq!(said("198.51.100.1, 203.0.113.7"), there);
    assert_eq!(said("nobody"), None);
    assert_eq!(said(""), None);
}

#[test]
fn everyone_comes_from_the_proxy_so_it_isnt_counted() {
    let peer = address("203.0.113.7");
    assert_eq!(behind_proxy(None).counted_peer(peer), None);
}

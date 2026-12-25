use std::net::{Ipv4Addr, Ipv6Addr, TcpListener};

use super::*;

const WITHIN: Duration = Duration::from_secs(10);

#[test]
fn a_server_on_one_of_a_names_addresses_is_reached() {
    // As with `localhost`: only IPv4 listens, and IPv6 comes first.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let at = listener.local_addr().unwrap();
    let first = SocketAddr::from((Ipv6Addr::LOCALHOST, at.port()));
    let stream = first_to_take(&[first, at], WITHIN).unwrap();
    assert_eq!(stream.peer_addr().unwrap(), at);
}

#[test]
fn a_name_with_no_address_that_takes_it_is_an_error() {
    assert!(first_to_take(&[], WITHIN).is_err());
}

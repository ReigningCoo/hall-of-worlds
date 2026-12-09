//! Whether a server lets everyone know of every poi (`HOW_ALL_POIS_KNOWN`).

use super::tests::TestClient;
use super::welcome::send_welcome;
use crate::ServerOptions;

#[test]
fn every_poi_is_known_only_where_the_server_says() {
    let mut test = TestClient::new();
    for all in [false, true] {
        test.client.reveal_pois = false;
        let options = ServerOptions {
            all_pois_known: all,
            ..test.options()
        };
        assert!(send_welcome(&mut test.client, &mut test.world, &options));
        assert_eq!(test.client.reveal_pois, all);
    }
}

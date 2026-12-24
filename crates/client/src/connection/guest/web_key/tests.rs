use super::*;

#[test]
fn the_pages_own_server_keeps_its_key_however_it_is_written() {
    let home = home_url("https:", "play.example.org");
    assert_eq!(home, "wss://play.example.org/ws");
    for same in [
        home.as_str(),
        "wss://play.example.org:443/ws",
        "wss://Play.Example.org/ws",
    ] {
        assert_eq!(key(same, &home), HOME);
    }
    let home = home_url("http:", "localhost:24690");
    assert_eq!(key("ws://localhost:24690/ws", &home), HOME);
}

#[test]
fn every_other_server_has_a_key_of_its_own() {
    let home = home_url("https:", "play.example.org");
    let mut keys: Vec<String> = [
        "wss://play.example.org:24691/ws",
        "wss://other.example:24691/ws",
        "wss://other.example:443/ws",
        "wss://[2001:db8::1]:443/ws",
        "wss://[2001:db8::2]/ws",
    ]
    .iter()
    .map(|url| key(url, &home))
    .collect();
    assert_eq!(keys[4], format!("{HOME} [2001:db8::2]:443"));
    keys.push(HOME.into());
    let all = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), all);
}

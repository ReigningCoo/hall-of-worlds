use super::*;
use crate::common::Preferences;

fn joined(address: &str, key: &str) -> Vec<SavedServer> {
    let mut preferences = Preferences::default();
    preferences.joined(&SavedServer {
        address: address.into(),
        key: Some(key.into()),
        name: None,
    });
    preferences.servers
}

fn keys(text: &str, pasted: Option<&PastedKey>, saved: &[SavedServer]) -> Vec<Option<String>> {
    let tried = keys_to_try(text, pasted, saved);
    tried.into_iter().map(|(_, key)| key).collect()
}

#[test]
fn a_saved_key_is_checked_on_every_visit() {
    let key = Some("key".to_owned());
    // Saved with the port that answered, whichever that was.
    for port in [24691, 443, 9000] {
        let address = format!("play.example.com:{port}");
        let saved = joined(&address, "key");
        assert_eq!(keys(&address, None, &saved), std::slice::from_ref(&key));
        assert_eq!(
            keys(&address.to_uppercase(), None, &saved),
            std::slice::from_ref(&key)
        );
        assert_eq!(keys("other.example.com:9000", None, &saved), [None]);
    }
    for port in [24691, 443] {
        let saved = joined(&format!("play.example.com:{port}"), "key");
        assert_eq!(
            keys("play.example.com", None, &saved),
            [key.clone(), key.clone()]
        );
    }
}

#[test]
fn a_pasted_key_goes_before_a_saved_one() {
    let saved = joined("play.example.com:443", "old");
    let new = PastedKey::new("play.example.com", Some("new".into()));
    let tried = keys_to_try("play.example.com", new.as_ref(), &saved);
    assert_eq!(
        tried,
        [(24691, Some("new".into())), (443, Some("new".into()))]
    );
    // Still for it once the box holds the port that answered.
    assert_eq!(
        keys("play.example.com:443", new.as_ref(), &saved),
        [Some("new".into())]
    );
    assert_eq!(keys("play.example.com:9000", new.as_ref(), &saved), [None]);
    let cleared = PastedKey::new("play.example.com:443", None);
    assert_eq!(
        keys("play.example.com:443", cleared.as_ref(), &saved),
        [None]
    );
}

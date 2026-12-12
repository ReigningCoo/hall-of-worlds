use super::*;
use crate::lang::{Args, Lang, Language};

#[test]
fn every_refusal_is_worded() {
    let lang = Lang::new(Language::English);
    for refusal in GroupRefusal::SAMPLES {
        let args =
            (refusal.args().iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
        let words = lang.render(refusal.key(), &args);
        assert!(words.is_ok(), "{refusal:?}: {words:?}");
    }
}

#[test]
fn a_servers_limit_is_at_least_two() {
    assert_eq!(group_size(0), DEFAULT_GROUP_SIZE);
    assert_eq!(group_size(1), LEAST_GROUP_SIZE);
    assert_eq!(group_size(2), 2);
    assert_eq!(group_size(12), 12);
}

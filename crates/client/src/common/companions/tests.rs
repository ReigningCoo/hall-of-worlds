use shared::companion::Stance;

use super::{stance_of, stance_options, stance_value};

#[test]
fn every_stance_comes_back_from_its_value() {
    for stance in Stance::ALL {
        assert_eq!(stance_of(&stance_value(stance)), Some(stance));
    }
    assert_eq!(stance_options().len(), Stance::ALL.len());
    assert_eq!(stance_of("9"), None);
    assert_eq!(stance_of("none"), None);
}

#[test]
fn a_sheet_two_panels_want_is_asked_for_once_and_let_go_after_both() {
    use super::CompanionSheets;
    use shared::companion::CompanionAsk;
    let who = shared::id::Id::for_test(4);
    let mut sheets = CompanionSheets::default();
    sheets.want("companion_sheet", Some(who));
    assert_eq!(sheets.asks(|_| true), vec![CompanionAsk::Look(who)]);
    sheets.want("repair", Some(who));
    assert!(sheets.asks(|_| true).is_empty());
    sheets.want("companion_sheet", None);
    assert!(sheets.asks(|_| true).is_empty());
    sheets.want("repair", None);
    assert_eq!(sheets.asks(|_| true), vec![CompanionAsk::Unlook(who)]);
    // One not owned (any more) is never asked for.
    sheets.want("repair", Some(who));
    assert!(sheets.asks(|_| false).is_empty());
}

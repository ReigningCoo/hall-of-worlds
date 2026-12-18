use super::super::state::InnTab;
use super::{Shown, shown};

#[test]
fn sellers_have_tabs_and_open_on_talk() {
    let talk = shown(true, InnTab::default(), true);
    let want = Shown {
        tabs: true,
        talk: true,
        rooms: false,
        trade: true,
    };
    assert_eq!(talk, want);
}

#[test]
fn the_rooms_tab_hides_talk_and_trade() {
    let want = Shown {
        tabs: true,
        talk: false,
        rooms: true,
        trade: false,
    };
    assert_eq!(shown(true, InnTab::Rooms, true), want);
}

#[test]
fn others_have_no_tabs_or_rooms() {
    let want = Shown {
        tabs: false,
        talk: true,
        rooms: false,
        trade: false,
    };
    assert_eq!(shown(false, InnTab::Rooms, false), want);
}

use bevy::prelude::*;
use shared::id::Id;
use shared::lang::{Lang, Language};
use shared::mob::Occupation;
use shared::tutorial::InnQuest;

use super::super::state::{InnTab, InnTalk};
use super::{Shown, page_of, shown};
use crate::quests::{InnBook, inn_said, inn_told};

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

#[test]
fn asked_about_the_gates_garrick_tells_all_and_then_goes_back_to_his_own() {
    let lang = Lang::new(Language::English);
    let talk = InnTalk {
        mob: Id::for_test(1),
        occupation: Occupation::Innkeeper,
        panel: Entity::PLACEHOLDER,
        opened_at: (0, 0),
        offer: None,
        ended: Some(InnQuest::BrokenGates),
        refused: None,
        tab: InnTab::Talk,
        rooms_refused: None,
        sold: false,
        dirty: false,
    };
    let page = page_of(&talk, &InnBook::default(), &lang);
    let mut said = inn_told(&lang, InnQuest::BrokenGates);
    said.push(inn_said(&lang, InnQuest::BrokenGates, "done"));
    assert_eq!(page.paragraphs, said);
    assert!(page.back && !page.turn_in);
}

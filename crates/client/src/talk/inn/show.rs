//! Writing out an inn panel when what it shows changes. Garrick: his quest
//! on offer (Accept, Decline), under way (its steps as far as they have
//! gone, Complete once ready), just handed in (his words on it, Back),
//! or all he has to tell for the story's quest, which asking him hands in, or
//! his greeting once every quest is done. The cook and the barkeep: what
//! they say for the quest under way, or a greeting; the barkeep and the
//! waiters with a Trade button. Anyone else on the staff: a greeting. Garrick and the
//! barkeeps also have a Rooms tab (`rooms_page`), the page shown by the
//! panel's `InnTab`.

use bevy::prelude::*;
use shared::inn::sells_rooms;
use shared::lang::Lang;
use shared::mob::Occupation;
use shared::protocol::{InnOfferState, QuestState};
use shared::tutorial::InnQuest;

use super::rooms_page::write_rooms;
use super::state::{InnTab, InnTalk, InnTalks, RoomsHad};
use crate::common::Wording;
use crate::dom::Dom;
use crate::quests::{
    InnBook, inn_reward_line, inn_said, inn_step_lines, inn_step_text, inn_title, inn_told, plain,
};
use crate::talk::quests_page::Ids;

/// One panel's page, worked out before it is written.
#[derive(Default)]
struct Page {
    title: String,
    paragraphs: Vec<String>,
    steps: Vec<String>,
    reward: String,
    accept: bool,
    turn_in: bool,
    back: bool,
    trade: bool,
}

/// What a panel shows by tab: the tab bar, the Talk page, the Rooms page
/// and the Trade row (only on Talk, for a barkeep or waiter).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Shown {
    pub(super) tabs: bool,
    pub(super) talk: bool,
    pub(super) rooms: bool,
    pub(super) trade: bool,
}

/// What shows for a panel on someone selling rooms or not, on `tab`, whose
/// Talk page has a Trade button or not.
pub(super) fn shown(sells: bool, tab: InnTab, trade: bool) -> Shown {
    let rooms = sells && tab == InnTab::Rooms;
    Shown {
        tabs: sells,
        talk: !rooms,
        rooms,
        trade: trade && !rooms,
    }
}

pub(in crate::talk) fn show_inn_pages(
    mut open: ResMut<InnTalks>,
    (book, rooms): (Res<InnBook>, Res<RoomsHad>),
    wording: Res<Wording>,
    mut dom: Dom,
) {
    let changed = book.is_changed() || wording.is_changed() || rooms.is_changed();
    for talk in open.0.iter_mut().filter(|talk| talk.dirty || changed) {
        talk.dirty = false;
        let page = page_of(talk, &book, &wording.0);
        let ids = Ids(format!("talk#{}", talk.mob));
        write(&ids, &page, talk.refused.as_deref(), &mut dom);
        dom.set_text(&ids.of("steps_head"), plain(&wording.0, "talk-steps"));
        let sells = sells_rooms(talk.occupation);
        let show = shown(sells, talk.tab, page.trade);
        dom.set_flag(&ids.of("inn_tabs"), "hidden", !show.tabs);
        dom.set(&ids.of("inn_tabs"), "value", talk.tab.value());
        dom.set_flag(&ids.of("quests_page"), "hidden", !show.talk);
        dom.set_flag(&ids.of("rooms_page"), "hidden", !show.rooms);
        dom.set_flag(&ids.of("trade_row"), "hidden", !show.trade);
        if sells {
            let had = rooms.0.unwrap_or_default();
            write_rooms(&ids, talk, had, &wording.0, &mut dom);
        }
    }
}

fn page_of(talk: &InnTalk, book: &InnBook, lang: &Lang) -> Page {
    let under_way = book.under_way().map(|entry| entry.quest);
    let said = |id: &str| Page {
        paragraphs: vec![plain(lang, id)],
        ..default()
    };
    match talk.occupation {
        Occupation::Innkeeper => garrick(talk, book, lang),
        Occupation::Cook if under_way == Some(InnQuest::Cooking) => said("inn-cook-cooking"),
        Occupation::Cook => said("inn-cook-hello"),
        Occupation::Barkeep => Page {
            trade: true,
            ..said(match under_way {
                Some(InnQuest::Ale) => "inn-barkeep-ale",
                _ => "inn-barkeep-hello",
            })
        },
        Occupation::Waiter => Page {
            trade: true,
            ..said("inn-waiter-hello")
        },
        Occupation::Cleaner => said("inn-staff-hello"),
    }
}

/// What Garrick has to say.
fn garrick(talk: &InnTalk, book: &InnBook, lang: &Lang) -> Page {
    if let Some(quest) = talk.ended {
        // The story's is handed in by asking him: this is his answer.
        let told = quest.is_story().then(|| inn_told(lang, quest));
        let told = told.into_iter().flatten();
        return Page {
            title: inn_title(lang, quest),
            paragraphs: told.chain([inn_said(lang, quest, "done")]).collect(),
            reward: inn_reward_line(lang, quest).unwrap_or_default(),
            back: true,
            ..default()
        };
    }
    let Some(offer) = talk.offer else {
        return Page {
            paragraphs: vec![plain(lang, "inn-quest-finished")],
            ..default()
        };
    };
    let quest = offer.quest;
    let mut page = Page {
        title: inn_title(lang, quest),
        reward: inn_reward_line(lang, quest).unwrap_or_default(),
        ..default()
    };
    match offer.state {
        InnOfferState::Available => {
            page.paragraphs = vec![inn_said(lang, quest, "offer")];
            let steps = quest.chapter().steps;
            page.steps = (steps.iter())
                .map(|step| inn_step_text(lang, step, 0))
                .collect();
            page.accept = true;
        }
        InnOfferState::Taken | InnOfferState::Ready => {
            page.paragraphs = vec![inn_said(lang, quest, "under-way")];
            if let Some(entry) = book.entries.get(&quest) {
                page.steps = inn_step_lines(lang, entry);
            }
            let ready = (book.entries.get(&quest)).map(|entry| entry.state == QuestState::Ready);
            page.turn_in = ready.unwrap_or(offer.state == InnOfferState::Ready);
        }
    }
    page
}

/// Writes a page into the panel's detail (the list is never shown).
fn write(ids: &Ids, page: &Page, refused: Option<&str>, dom: &mut Dom) {
    dom.set_flag(&ids.of("list"), "hidden", true);
    dom.set_flag(&ids.of("detail"), "hidden", false);
    dom.set_flag(&ids.of("title"), "hidden", page.title.is_empty());
    dom.set_text(&ids.of("title"), page.title.clone());
    dom.empty(&ids.of("paras"));
    for (at, para) in page.paragraphs.iter().enumerate() {
        dom.copy_template(&ids.of("para"), &ids.of("paras"), at);
        dom.set_text(&ids.at("para", at), para.clone());
    }
    dom.empty(&ids.of("steps"));
    dom.set_flag(&ids.of("steps_head"), "hidden", page.steps.is_empty());
    for (at, step) in page.steps.iter().enumerate() {
        dom.copy_template(&ids.of("step"), &ids.of("steps"), at);
        dom.set_text(&ids.at("step", at), step.clone());
    }
    dom.set_flag(&ids.of("reward"), "hidden", page.reward.is_empty());
    dom.set_text(&ids.of("reward"), page.reward.clone());
    for (name, shown) in [
        ("accept", page.accept),
        ("decline", page.accept),
        ("turn_in", page.turn_in),
        ("back", page.back),
        ("enter", false),
    ] {
        dom.set_flag(&ids.of(name), "hidden", !shown);
    }
    let refused = refused.unwrap_or_default();
    dom.set_flag(&ids.of("refused"), "hidden", refused.is_empty());
    dom.set_text(&ids.of("refused"), refused.to_owned());
}

#[cfg(test)]
mod tests;

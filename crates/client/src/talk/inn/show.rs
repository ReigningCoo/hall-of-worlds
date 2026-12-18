//! Writing out an inn panel when what it shows changes. Garrick: his quest
//! on offer (Accept, Decline), under way (its steps as far as they have
//! gone, Complete once ready), just handed in (his words on it, Back), or
//! his greeting once every quest is done. The cook and the barkeep: what
//! they say for the quest under way, or a greeting; the barkeep with a
//! Trade button. Anyone else on the staff: a greeting. Garrick and the
//! barkeeps also list the larger rooms the player hasn't yet, each a button
//! with its price, and say so when one is bought.

use bevy::prelude::*;
use shared::inn::{RoomTiers, room_price, sells_rooms, tiers_for_sale};
use shared::lang::{Args, Lang};
use shared::mob::Occupation;
use shared::protocol::{InnOfferState, QuestState};
use shared::tutorial::InnQuest;

use super::state::{InnTalk, InnTalks, RoomsHad};
use crate::common::{Wording, coins_words};
use crate::dom::Dom;
use crate::quests::{
    InnBook, inn_reward_line, inn_said, inn_step_lines, inn_step_text, inn_title, plain,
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
    /// Rooms for sale: each tier and its button's words.
    rooms: Vec<(u8, String)>,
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
        let mut page = page_of(talk, &book, &wording.0);
        if sells_rooms(talk.occupation) {
            page.rooms = for_sale(rooms.0.unwrap_or_default(), &wording.0);
            if talk.sold {
                page.paragraphs.push(plain(&wording.0, "inn-room-bought"));
            }
        }
        let ids = Ids(format!("talk#{}", talk.mob));
        write(&ids, &page, talk.refused.as_deref(), &mut dom);
        dom.set_text(&ids.of("steps_head"), plain(&wording.0, "talk-steps"));
        dom.set_text(&ids.of("rooms_head"), plain(&wording.0, "inn-rooms-head"));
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
        _ => said("inn-staff-hello"),
    }
}

/// What Garrick has to say.
fn garrick(talk: &InnTalk, book: &InnBook, lang: &Lang) -> Page {
    if let Some(quest) = talk.ended {
        return Page {
            title: inn_title(lang, quest),
            paragraphs: vec![inn_said(lang, quest, "done")],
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

/// The rooms larger than the one had, smallest first: "Room 2: 50 silver".
fn for_sale(had: RoomTiers, lang: &Lang) -> Vec<(u8, String)> {
    (tiers_for_sale().filter(|&tier| had.may_buy(tier)))
        .filter_map(|tier| Some((tier, room_price(tier)?)))
        .map(|(tier, price)| {
            let args = (Args::new())
                .count("tier", i64::from(tier))
                .text("price", coins_words(price));
            let words = lang.render("inn-room-buy", &args);
            (tier, crate::quests::or_partly(words))
        })
        .collect()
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
    dom.set_flag(&ids.of("trade_row"), "hidden", !page.trade);
    // Each room's copy numbered by its tier: a press on `room.<tier>` buys it.
    dom.set_flag(&ids.of("rooms_head"), "hidden", page.rooms.is_empty());
    dom.empty(&ids.of("rooms"));
    for (tier, words) in &page.rooms {
        let at = usize::from(*tier);
        dom.copy_template(&ids.of("room"), &ids.of("rooms"), at);
        dom.set_text(&ids.at("room", at), words.clone());
    }
    let refused = refused.unwrap_or_default();
    dom.set_flag(&ids.of("refused"), "hidden", refused.is_empty());
    dom.set_text(&ids.of("refused"), refused.to_owned());
}

#[cfg(test)]
mod tests;

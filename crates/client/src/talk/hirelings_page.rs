//! Writing out a panel's tabs and its Hirelings page (companions plan PR
//! 10): the tab bar only with a board, the page shown by tab, the list of
//! who is on the board today (a row each), or one in full with their line,
//! attributes and gear, the share of coins offered, their wage and Hire.

use shared::companion::{Hireling, Script};
use shared::lang::{Args, Lang};
use shared::sheet::Attribute;
use shared::story::Person;

use super::OpenTalk;
use super::hiring::Tab;
use super::quests_page::Ids;
use super::words::plain;
use crate::dom::Dom;

pub(super) fn show_hirelings(ids: &Ids, talk: &OpenTalk, lang: &Lang, dom: &mut Dom) {
    let hiring = &talk.hiring;
    let tab = match hiring.board {
        Some(_) => hiring.tab,
        None => Tab::Quests,
    };
    dom.set_flag(&ids.of("tabs"), "hidden", hiring.board.is_none());
    let value = match tab {
        Tab::Quests => "Quests",
        Tab::Hirelings => "Hirelings",
    };
    dom.set(&ids.of("tabs"), "value", value);
    dom.set_flag(&ids.of("quests_page"), "hidden", tab != Tab::Quests);
    dom.set_flag(&ids.of("hirelings_page"), "hidden", tab != Tab::Hirelings);
    let Some(board) = &hiring.board else {
        return;
    };
    for (name, words) in [("h_said", &hiring.said), ("h_refused", &hiring.refused)] {
        dom.set_flag(&ids.of(name), "hidden", words.is_none());
        dom.set_text(&ids.of(name), words.clone().unwrap_or_default());
    }
    let chosen = (board.hirelings.iter()).find(|h| Some(h.slot) == hiring.chosen);
    dom.set_flag(&ids.of("hirelings"), "hidden", chosen.is_some());
    let none = chosen.is_none() && board.hirelings.is_empty();
    dom.set_flag(&ids.of("h_none"), "hidden", !none);
    dom.set_text(&ids.of("h_none"), plain(lang, "hireling-none"));
    dom.set_flag(&ids.of("hireling_detail"), "hidden", chosen.is_none());
    match chosen {
        Some(hireling) => show_one(ids, hireling, hiring.share(), lang, dom),
        None => show_list(ids, &board.hirelings, lang, dom),
    }
}

/// A row for each on the board: a press on row `at` is the `at`th.
fn show_list(ids: &Ids, hirelings: &[Hireling], lang: &Lang, dom: &mut Dom) {
    dom.empty(&ids.of("hirelings"));
    for (at, hireling) in hirelings.iter().enumerate() {
        let args = Args::new()
            .name("name", full_name(lang, hireling))
            .name("creature", hireling.kind.def().name)
            .name("quality", format!("{:?}", hireling.quality))
            .name("script", script_name(lang, hireling.script))
            .count("wage", i64::from(hireling.wage));
        let row = lang.render("hireling-row", &args).unwrap_or_default();
        dom.copy_template(&ids.of("hireling"), &ids.of("hirelings"), at);
        dom.set_text(&ids.at("hireling", at), row);
    }
}

/// One in full.
fn show_one(ids: &Ids, hireling: &Hireling, share: u8, lang: &Lang, dom: &mut Dom) {
    let title = format!(
        "{}, {} ({:?})",
        full_name(lang, hireling),
        hireling.kind.def().name,
        hireling.quality
    );
    dom.set_text(&ids.of("h_title"), title);
    let line = format!("hireling-line-{}", hireling.line);
    let args = Args::new().name("name", &hireling.given);
    dom.set_text(
        &ids.of("h_line"),
        lang.render(&line, &args).unwrap_or_default(),
    );
    let body = hireling.spawn();
    let mut args = Args::new();
    for which in Attribute::ALL {
        let key = which.name().to_lowercase();
        args = args.count(key, i64::from(body.attributes.get(which)));
    }
    let attributes = lang
        .render("hireling-attributes", &args)
        .unwrap_or_default();
    dom.set_text(&ids.of("h_attributes"), attributes);
    let gear: Vec<&str> = (body.gear.iter())
        .map(|(kind, _)| kind.def().name)
        .collect();
    let gear = match gear.is_empty() {
        true => plain(lang, "hireling-gear-none"),
        false => {
            let args = Args::new().name("gear", gear.join(", "));
            lang.render("hireling-gear", &args).unwrap_or_default()
        }
    };
    dom.set_text(&ids.of("h_gear"), gear);
    let wage = i64::from(hireling.pay(share).wage);
    let args = Args::new().count("wage", wage);
    let wage = lang.render("hireling-wage", &args).unwrap_or_default();
    dom.set_text(&ids.of("h_wage"), wage);
    dom.set(&ids.of("h_share"), "value", &format!("{share}%"));
}

/// Their whole name in the language's order: given and family.
fn full_name(lang: &Lang, hireling: &Hireling) -> String {
    let person = Person {
        kind: hireling.kind,
        gender: hireling.gender,
        given: hireling.given.clone(),
        family: hireling.family.clone(),
    };
    (person.full_name(lang)).unwrap_or_else(|_| hireling.given.clone())
}

/// A script's name, as the Companions panel words it.
fn script_name(lang: &Lang, script: Script) -> String {
    let key = format!("hireling-script-{script:?}").to_lowercase();
    plain(lang, &key)
}

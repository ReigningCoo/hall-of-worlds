//! Writing out the log's list for the planet shown and the tab chosen: its
//! quests (its giver's marker, then its name), newest first, and on the
//! Completed tab a line for each giver of dailies; The Way Inn's section first, on any planet (`inn`); and the quest
//! chosen in full beside it (`detail`).

use bevy::prelude::*;
use shared::lang::{Args, Lang};
use shared::protocol::{AnyQuest, DailyDone, LogEntry};

use super::detail::show_detail;
use super::entries::{Group, grouped};
use super::inn::inn_rows;
use super::inn::show_inn_detail;
use super::state::LogPanel;
use crate::common::{CurrentWorld, local_date_time};
use crate::dom::Dom;
use crate::quests::{InnBook, MarkLook, QuestBook, Whereabouts, followed_quest, or_partly, plain};

/// A log's ids: `quest_log/<name>`.
pub(super) fn id(name: &str) -> String {
    format!("quest_log/{name}")
}

/// A copy's: `quest_log/<name>.<at>`.
pub(super) fn id_at(name: &str, at: usize) -> String {
    format!("quest_log/{name}.{at}")
}

/// What the planet shown has: its quests and dailies, if told yet.
pub(super) fn shown<'a>(
    panel: &'a LogPanel,
    book: &'a QuestBook,
) -> Option<(Vec<&'a LogEntry>, &'a [DailyDone])> {
    match panel.planet {
        None => Some((book.entries.values().collect(), &book.dailies)),
        Some(world) => {
            let told = panel.others.get(&world)?;
            Some((told.quests.iter().collect(), &told.dailies))
        }
    }
}

pub(super) fn show_page(
    panel: &mut LogPanel,
    (book, inn): (&QuestBook, &InnBook),
    lang: &Lang,
    world: Option<&CurrentWorld>,
    (on_world_map, whereabouts): (bool, Whereabouts),
    dom: &mut Dom,
) {
    dom.set(&id("tabs"), "value", &plain(lang, panel.tab.tab()));
    dom.empty(&id("list"));
    panel.rows.clear();
    let tab = panel.tab;
    let mut headings = 0;
    let mut rows = Vec::new();
    // The Way Inn's quests are the same from every planet: first, always.
    inn_rows(
        inn,
        (tab, panel.chosen),
        lang,
        dom,
        (&mut headings, &mut rows),
    );
    let told = shown(panel, book);
    let mut lines = 0;
    if let Some((entries, dailies)) = &told {
        let quests = (grouped(entries.iter().copied()).into_iter())
            .find(|(group, _)| *group == tab)
            .map(|(_, quests)| quests)
            .unwrap_or_default();
        // Apart from The Way Inn's, if that shows.
        if headings > 0 && !quests.is_empty() {
            heading(&mut headings, plain(lang, "log-towns"), dom);
        }
        for entry in quests {
            let at = rows.len();
            let look = MarkLook::of_state(entry.kind, entry.state);
            // `mark-yellow` and so on, each its own template.
            let template = look.class().replace("mark-", "row_");
            dom.copy_template(&id(&template), &id("list"), at);
            dom.set_text(&id_at("mark", at), format!(" {} ", look.glyph()));
            dom.set_text(&id_at("quest", at), or_partly(entry.story.title(lang)));
            let quest = AnyQuest::Town(entry.id);
            dom.set_flag(&id_at("quest", at), "selected", panel.chosen == Some(quest));
            rows.push(quest);
        }
        // Dailies are done, so they are with the quests handed in.
        if tab == Group::Completed && !dailies.is_empty() {
            heading(&mut headings, plain(lang, "log-dailies"), dom);
            for daily in dailies.iter() {
                dom.copy_template(&id("line"), &id("list"), lines);
                dom.set_text(&id_at("line", lines), daily_line(daily, lang));
                lines += 1;
            }
        }
        if rows.is_empty() && lines == 0 {
            heading(&mut headings, plain(lang, tab.none()), dom);
        }
    }
    let followed = followed_quest(book, inn);
    let mut targets = Vec::new();
    let shows = match panel.chosen {
        Some(AnyQuest::Inn(quest)) => match inn.entries.get(&quest) {
            Some(entry) => {
                let tracked = inn.tracked == Some(quest);
                let state = (tracked, panel.abandoning, whereabouts);
                show_inn_detail(entry, state, lang, dom);
                true
            }
            None => false,
        },
        Some(AnyQuest::Town(chosen)) => {
            let entry = (told.as_ref())
                .and_then(|(entries, _)| entries.iter().find(|e| e.id == chosen).copied());
            if let Some(entry) = entry {
                let place = panel.planet.is_none().then_some(world).flatten();
                let town = match followed {
                    Some(AnyQuest::Town(id)) => Some(id),
                    _ => None,
                };
                let detail = (place, on_world_map, town, panel.abandoning);
                targets = show_detail(entry, detail, lang, dom);
            }
            entry.is_some()
        }
        None => false,
    };
    dom.set_flag(&id("detail"), "hidden", !shows);
    dom.set_flag(&id("choose"), "hidden", shows);
    let choose = if told.is_some() {
        "log-choose"
    } else {
        "log-asking"
    };
    dom.set_text(&id("choose"), plain(lang, choose));
    panel.targets = targets;
    panel.rows = rows;
}

/// A heading in the list (or a line saying it is empty).
fn heading(count: &mut usize, words: String, dom: &mut Dom) {
    dom.copy_template(&id("heading"), &id("list"), *count);
    dom.set_text(&id_at("heading", *count), words);
    *count += 1;
}

/// "Mara Tull of Ashby: 3 done, last 9 Nov 2026, 14:05".
fn daily_line(daily: &DailyDone, lang: &Lang) -> String {
    let giver = (daily.giver.as_ref()).map(|person| or_partly(person.full_name(lang)));
    let args = Args::new()
        .name("giver", giver.unwrap_or_else(|| daily.home.clone()))
        .name("town", daily.home.clone())
        .count("count", i64::from(daily.count))
        .text(
            "when",
            local_date_time(u64::try_from(daily.last).unwrap_or(0)),
        );
    or_partly(lang.render("log-daily", &args))
}

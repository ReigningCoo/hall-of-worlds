//! The Way Inn's section of the log, shown on any planet: Garrick's quests
//! taken or done (`quests::InnBook`), each after its marker; and one of them
//! in full, with Track and Abandon while it is under way.

use shared::lang::Lang;
use shared::protocol::{AnyQuest, InnEntry, QuestState};
use shared::quest::QuestKind;

use super::detail::state_message;
use super::entries::Group;
use super::page::{id, id_at};
use crate::dom::Dom;
use crate::quests::{
    InnBook, MarkLook, inn_reward_line, inn_said, inn_step_lines, inn_title, plain,
};

/// The section's heading and a row for each quest (under way first, then
/// those handed in, then any given up), its quests added to `rows` by
/// index. Nothing while the character has none.
pub(super) fn inn_rows(
    inn: &InnBook,
    chosen: Option<AnyQuest>,
    lang: &Lang,
    dom: &mut Dom,
    (headings, rows): (&mut usize, &mut Vec<AnyQuest>),
) {
    if inn.entries.is_empty() {
        return;
    }
    dom.copy_template(&id("heading"), &id("list"), *headings);
    dom.set_text(&id_at("heading", *headings), plain(lang, "inn-log-heading"));
    *headings += 1;
    for group in Group::ALL {
        for entry in inn.entries.values() {
            if Group::of(entry.state) != group {
                continue;
            }
            let at = rows.len();
            let look = MarkLook::of_state(QuestKind::Normal, entry.state);
            let template = look.class().replace("mark-", "row_");
            dom.copy_template(&id(&template), &id("list"), at);
            dom.set_text(&id_at("mark", at), format!(" {} ", look.glyph()));
            dom.set_text(&id_at("quest", at), inn_title(lang, entry.quest));
            let quest = AnyQuest::Inn(entry.quest);
            dom.set_flag(&id_at("quest", at), "selected", chosen == Some(quest));
            rows.push(quest);
        }
    }
}

/// One of Garrick's quests in full: its name, who gives it, where it
/// stands, what he says of it, its steps, its reward, and Track and Abandon
/// while it is under way. The places list is never used.
pub(super) fn show_inn_detail(
    entry: &InnEntry,
    tracked: bool,
    abandoning: bool,
    lang: &Lang,
    dom: &mut Dom,
) {
    let quest = entry.quest;
    dom.set_text(&id("title"), inn_title(lang, quest));
    dom.set_text(&id("giver"), plain(lang, "inn-giver"));
    dom.set_text(&id("state"), plain(lang, state_message(entry.state)));
    let active = matches!(entry.state, QuestState::Taken | QuestState::Ready);
    dom.empty(&id("paras"));
    let said = if entry.state == QuestState::Done {
        inn_said(lang, quest, "done")
    } else {
        inn_said(lang, quest, "offer")
    };
    dom.copy_template(&id("para"), &id("paras"), 0);
    dom.set_text(&id_at("para", 0), said);
    let mut steps = inn_step_lines(lang, entry);
    if active {
        steps.push(plain(lang, "inn-return"));
    }
    dom.set_text(&id("steps_head"), plain(lang, "talk-steps"));
    dom.empty(&id("steps"));
    for (at, step) in steps.into_iter().enumerate() {
        dom.copy_template(&id("step"), &id("steps"), at);
        dom.set_text(&id_at("step", at), step);
    }
    let reward = inn_reward_line(lang, quest).unwrap_or_default();
    dom.set_flag(&id("reward"), "hidden", reward.is_empty());
    dom.set_text(&id("reward"), reward);
    dom.set_flag(&id("targets_head"), "hidden", true);
    dom.empty(&id("targets"));
    dom.set_flag(&id("track"), "hidden", !active);
    dom.set_flag(&id("track"), "selected", active && tracked);
    dom.set_flag(&id("abandon"), "hidden", !active);
    // As a town quest's (`detail`).
    let abandon = if abandoning {
        "Really abandon?"
    } else {
        "Abandon"
    };
    dom.set_text(&id("abandon"), abandon);
}

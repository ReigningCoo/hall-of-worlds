//! Garrick's quests in words (`tutorial.ftl`), as the talk panel, the Quest
//! Log and the tracked quest write them: a quest's title, what Garrick says
//! of it, each step with how far along it is, and its reward.

use shared::cooking::Dishes;
use shared::lang::{Args, Lang};
use shared::protocol::InnEntry;
use shared::tutorial::{InnQuest, TutorialStep};

use super::inn::inn_done_steps;
use super::words::{or_partly, plain};

/// "A Room of Your Own".
pub fn inn_title(lang: &Lang, quest: InnQuest) -> String {
    plain(lang, &format!("inn-quest-{}-title", quest.key()))
}

/// What Garrick says of a quest: `when` is `offer`, `under-way` or `done`.
pub fn inn_said(lang: &Lang, quest: InnQuest, when: &str) -> String {
    plain(lang, &format!("inn-quest-{}-{when}", quest.key()))
}

/// What Garrick tells of the story's quest: his words while it is under way,
/// a paragraph each (`-under-way`, `-under-way-2`...).
pub fn inn_told(lang: &Lang, quest: InnQuest) -> Vec<String> {
    let first = inn_said(lang, quest, "under-way");
    let more = (2..)
        .map(|at| format!("inn-quest-{}-under-way-{at}", quest.key()))
        .take_while(|id| lang.has(id))
        .map(|id| plain(lang, &id));
    std::iter::once(first).chain(more).collect()
}

/// "Reward: a kitchen knife", if the quest has a reward to name.
pub fn inn_reward_line(lang: &Lang, quest: InnQuest) -> Option<String> {
    let id = format!("inn-quest-{}-reward", quest.key());
    if !lang.has(&id) {
        return None;
    }
    let args = Args::new().text("reward", plain(lang, &id));
    Some(or_partly(lang.render("talk-reward", &args)))
}

/// One step in words, `done` of its count along ("Take the things out of
/// your chest 2/5").
pub fn inn_step_text(lang: &Lang, step: &TutorialStep, done: u32) -> String {
    let dish = (step.deed.dish())
        .map(|key| match Dishes::built_in().get(key) {
            Some(def) => def.name.clone(),
            None => key.to_owned(),
        })
        .unwrap_or_default();
    let args = Args::new()
        .count("done", i64::from(done.min(step.count)))
        .count("count", i64::from(step.count))
        .text("dish", dish);
    or_partly(lang.render(&format!("inn-step-{}", step.deed.key()), &args))
}

/// Each step of a quest taken, with how far along it is ("(done)" once
/// done).
pub fn inn_step_lines(lang: &Lang, entry: &InnEntry) -> Vec<String> {
    let done = inn_done_steps(entry);
    let steps = entry.quest.chapter().steps;
    (steps.iter().enumerate())
        .map(|(at, step)| {
            let count = entry.counts.get(at).copied().unwrap_or(0);
            let text = inn_step_text(lang, step, count);
            if done[at] {
                let args = Args::new().text("step", text);
                or_partly(lang.render("talk-step-done", &args))
            } else {
                text
            }
        })
        .collect()
}

/// The step to do now (the first not done), with its count: the tracked
/// quest's objective. None once every step is done.
pub fn inn_objective(lang: &Lang, entry: &InnEntry) -> Option<String> {
    let done = inn_done_steps(entry);
    let at = done.iter().position(|done| !done)?;
    let steps = entry.quest.chapter().steps;
    let count = entry.counts.get(at).copied().unwrap_or(0);
    Some(inn_step_text(lang, &steps[at], count))
}

//! Writing the box out when the quest followed, its progress, the words or
//! the minimap change; and keeping it under the minimap.

use bevy::prelude::*;
use shared::protocol::{AnyQuest, InnEntry, LogEntry, QuestState};
use shared::quest::QuestKind;

use super::lines::{objectives, return_line};
use crate::common::{CurrentDungeon, GameView, Wording};
use crate::dom::Dom;
use crate::minimap::MinimapArea;
use crate::quests::{
    InnBook, MarkLook, QuestBook, Whereabouts, followed_quest, inn_objective, inn_title, or_partly,
    plain, way_to_garrick,
};

/// The gap between the minimap's picture and the box.
const GAP: f32 = 4.0;

/// What the box was last written from.
#[derive(Clone, PartialEq)]
pub(super) struct Shown {
    entry: Option<LogEntry>,
    /// Garrick's quest, shown in place of a town quest.
    inn: Option<InnEntry>,
    area: MinimapArea,
    playing: bool,
    /// How far from Garrick, for the way back to him.
    whereabouts: Whereabouts,
}

pub(super) fn show_tracked(
    (book, inn): (Res<QuestBook>, Res<InnBook>),
    wording: Res<Wording>,
    area: Res<MinimapArea>,
    (view, dungeon): (Res<State<GameView>>, Res<CurrentDungeon>),
    mut dom: Dom,
    mut was: Local<Option<Shown>>,
) {
    let books = book.is_changed() || inn.is_changed();
    let moved = view.is_changed() || dungeon.is_changed();
    if !(books || moved || wording.is_changed() || area.is_changed()) && was.is_some() {
        return;
    }
    let (entry, inn_entry) = match followed_quest(&book, &inn) {
        Some(AnyQuest::Town(id)) => (book.entries.get(&id).cloned(), None),
        Some(AnyQuest::Inn(quest)) => (None, inn.entries.get(&quest).cloned()),
        None => (None, None),
    };
    let now = Shown {
        entry,
        inn: inn_entry,
        area: *area,
        playing: *view.get() != GameView::Connecting,
        whereabouts: Whereabouts::of(*view.get(), &dungeon),
    };
    if was.as_ref() == Some(&now) {
        return;
    }
    let any = now.entry.is_some() || now.inn.is_some();
    let shows = now.playing && now.area.shown && any;
    dom.set_flag("tracked/box", "hidden", !shows);
    if was.as_ref().is_none_or(|was| was.area != now.area) {
        dom.set("tracked/box", "top", &(now.area.bottom + GAP).to_string());
        dom.set("tracked/box", "width", &now.area.across.to_string());
    }
    if let Some(entry) = &now.entry {
        write_out(entry, &wording.0, &mut dom);
    }
    if let Some(entry) = &now.inn {
        write_out_inn(entry, now.whereabouts, &wording.0, &mut dom);
    }
    *was = Some(now);
}

/// The marker and name, each objective, and "Return to ..." with "?".
fn write_out(entry: &LogEntry, lang: &shared::lang::Lang, dom: &mut Dom) {
    dom.empty("tracked/lines");
    let look = MarkLook::of_state(entry.kind, entry.state);
    let head = look.class().replace("mark-", "tracked/head_");
    dom.copy_template(&head, "tracked/lines", 0);
    dom.set_text("tracked/mark.0", format!(" {} ", look.glyph()));
    dom.set_text("tracked/name.0", or_partly(entry.story.title(lang)));
    let lines = objectives(entry, lang);
    for (at, line) in lines.iter().enumerate() {
        dom.copy_template("tracked/line", "tracked/lines", at);
        dom.set_text(&format!("tracked/line.{at}"), line.clone());
    }
    if let Some(words) = return_line(entry, lang) {
        let ready = MarkLook::new(entry.kind, true);
        let template = ready.class().replace("mark-", "tracked/return_");
        dom.copy_template(&template, "tracked/lines", 0);
        dom.set_text("tracked/to.0", words);
        dom.set_text("tracked/ready.0", format!(" {} ", ready.glyph()));
    }
}

/// Garrick's quest: its marker and name, the step to do now, and "Return to
/// Garrick Tailor" with "?" once it is ready. The story's quest: the way to
/// him from here.
fn write_out_inn(entry: &InnEntry, from: Whereabouts, lang: &shared::lang::Lang, dom: &mut Dom) {
    dom.empty("tracked/lines");
    let look = MarkLook::of_state(QuestKind::Normal, entry.state);
    let head = look.class().replace("mark-", "tracked/head_");
    dom.copy_template(&head, "tracked/lines", 0);
    dom.set_text("tracked/mark.0", format!(" {} ", look.glyph()));
    dom.set_text("tracked/name.0", inn_title(lang, entry.quest));
    let story = entry.quest.is_story();
    let line = match story {
        true => way_to_garrick(lang, from).into_iter().next(),
        false => inn_objective(lang, entry),
    };
    if let Some(line) = line {
        dom.copy_template("tracked/line", "tracked/lines", 0);
        dom.set_text("tracked/line.0", line);
    }
    if entry.state == QuestState::Ready && !story {
        let ready = MarkLook::new(QuestKind::Normal, true);
        let template = ready.class().replace("mark-", "tracked/return_");
        dom.copy_template(&template, "tracked/lines", 0);
        dom.set_text("tracked/to.0", plain(lang, "inn-return"));
        dom.set_text("tracked/ready.0", format!(" {} ", ready.glyph()));
    }
}

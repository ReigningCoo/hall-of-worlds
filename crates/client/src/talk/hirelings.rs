//! What the server says of hireling boards (companions plan PR 10): the
//! board at a door (opening its panel if nothing else did), someone hired
//! from it ("Brin joins you", the one shown put away), and hiring refused,
//! in `companion.ftl`'s words.

use bevy::prelude::*;
use shared::lang::{Args, Lang};
use shared::protocol::QuestNews;

use super::OpenTalks;
use super::spawn::open_panel;
use crate::common::CurrentDungeon;
use crate::common::companions::OwnCompanions;
use crate::dom::Dom;

/// Takes board news into its panel.
pub(super) fn hear(
    news: &QuestNews,
    (open, dungeon, dom, commands): (&mut OpenTalks, &CurrentDungeon, &mut Dom, &mut Commands),
    owned: &OwnCompanions,
    lang: &Lang,
) {
    match news {
        QuestNews::Hirelings(board) => {
            let Some(talk) = open_panel(open, board.building, dungeon, dom, commands) else {
                return;
            };
            let has_quests = !talk.offers.is_empty();
            talk.hiring.told(board.clone(), has_quests);
            talk.dirty = true;
        }
        QuestNews::Hired { building, who } => {
            let Some(talk) = open.of(*building) else {
                return;
            };
            let name = (owned.owned.iter())
                .find(|one| one.companion.id == *who)
                .map(|one| one.companion.name.clone())
                .unwrap_or_default();
            let args = Args::new().name("name", name);
            talk.hiring.said = lang.render("hireling-hired", &args).ok();
            talk.hiring.chosen = None;
            talk.dirty = true;
        }
        QuestNews::HireRefused { building, why } => {
            let Some(talk) = open.of(*building) else {
                return;
            };
            let args = (why.args().iter()).fold(Args::new(), |args, (k, v)| args.text(k, v));
            let words = lang.render(why.key(), &args);
            talk.hiring.refused = Some(words.unwrap_or_else(|_| why.key().to_owned()));
            talk.dirty = true;
        }
        _ => {}
    }
}

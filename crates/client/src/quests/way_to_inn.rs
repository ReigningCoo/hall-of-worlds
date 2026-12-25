//! How to get back to Garrick from where the player is, in words, for the
//! story's quest: the way in is hidden, so it is told rather than marked.

use bevy::prelude::*;
use shared::lang::Lang;
use shared::protocol::LevelKind;

use super::words::plain;
use crate::common::{CurrentDungeon, GameView, in_inn};

/// How far from Garrick the player is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whereabouts {
    #[default]
    Planet,
    Hall,
    Inn,
}

impl Whereabouts {
    pub fn of(view: GameView, dungeon: &CurrentDungeon) -> Self {
        let kind = dungeon.info.as_ref().map(|info| info.kind);
        if in_inn(view, dungeon) {
            Self::Inn
        } else if view == GameView::Dungeon && matches!(kind, Some(LevelKind::Hall { .. })) {
            Self::Hall
        } else {
            Self::Planet
        }
    }
}

/// What is left to do to talk to Garrick, the next first.
pub fn way_to_garrick(lang: &Lang, from: Whereabouts) -> Vec<String> {
    let all = [
        "inn-way-from-planet",
        "inn-way-from-hall",
        "inn-step-talked-to-innkeeper",
    ];
    let left = match from {
        Whereabouts::Planet => &all[..],
        Whereabouts::Hall => &all[1..],
        Whereabouts::Inn => &all[2..],
    };
    left.iter().map(|id| plain(lang, id)).collect()
}

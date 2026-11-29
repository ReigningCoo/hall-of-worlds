//! What a spell is built from on the panel: the wheres and the effects, each
//! a tool (`craft_panel::spawn_tool`: wheres octagons, effects squares) with its skill's icon on the
//! colour of what that skill leans on, a where not yet unlocked pale; and
//! the three filters, round toggles above the steps (`toggles.rs`).

use bevy::prelude::*;
use shared::lang::Lang;
use shared::sheet::Attribute;
use shared::skill::Skills;
use shared::spell::{Effect, Filters, Where, effect_about};

use super::words::unlock_words;
use crate::craft_panel::{ToolLook, ToolShape};
use crate::skills_page::skill_icon;
use crate::widgets::{AbilityLook, Shade, attribute_colour};

/// One of the three filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum FilterKind {
    /// Self: the caster.
    Caster,
    Friend,
    Enemy,
}

impl FilterKind {
    pub(super) const ALL: [Self; 3] = [Self::Caster, Self::Friend, Self::Enemy];

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Caster => "Self",
            Self::Friend => "Friend",
            Self::Enemy => "Enemy",
        }
    }

    const fn about(self) -> &'static str {
        match self {
            Self::Caster => "aims the first where at you, whatever is targeted",
            Self::Friend => {
                "aims at the target if a friend, else the nearest friend, and hits only friends"
            }
            Self::Enemy => {
                "aims at the target if an enemy, else the nearest enemy, and hits only enemies"
            }
        }
    }

    /// Its tip: its name and what it does.
    pub(super) fn tip(self) -> String {
        format!("{}: {} (on the first where)", self.name(), self.about())
    }

    pub(super) const fn icon(self) -> &'static str {
        match self {
            Self::Caster => "icons/delapouite/person.png",
            Self::Friend => "icons/delapouite/shaking-hands.png",
            Self::Enemy => "icons/delapouite/angry-eyes.png",
        }
    }

    /// Whether these filters have it.
    pub(super) const fn of(self, filters: Filters) -> bool {
        match self {
            Self::Caster => filters.caster,
            Self::Friend => filters.friend,
            Self::Enemy => filters.enemy,
        }
    }

    pub(super) fn set(self, filters: &mut Filters, on: bool) {
        match self {
            Self::Caster => filters.caster = on,
            Self::Friend => filters.friend = on,
            Self::Enemy => filters.enemy = on,
        }
    }
}

/// A tool along the top of the panel, or in a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Piece {
    Where(Where),
    Effect(Effect),
}

/// A where's name, as the panel writes it.
pub(super) fn where_name(place: Where) -> &'static str {
    match place {
        Where::Touch => "Touch",
        Where::Missile => "Missile",
        Where::Surround => "Surround",
        Where::Beam => "Beam",
        Where::Point => "Point",
    }
}

pub(super) fn effect_name(effect: Effect) -> String {
    capitalised(effect.key())
}

/// A word with its first letter a capital.
pub(super) fn capitalised(word: &str) -> String {
    let mut letters = word.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

const fn where_about(place: Where) -> &'static str {
    match place {
        Where::Touch => "touching distance in the direction faced; more make a wider arc",
        Where::Missile => "flies to a spot, hitting the first creature in its way; more fly faster",
        Where::Surround => "a ring round its centre, not the centre itself; more make it larger",
        Where::Beam => "a line to the target and everything along it; more add beams either side",
        Where::Point => {
            "exactly the target, at once, in clear sight; more add the nearest on its side"
        }
    }
}

impl Piece {
    /// Its tip: its name and what it does.
    pub(super) fn tip(self) -> String {
        match self {
            Self::Where(place) => format!("{}: {}", where_name(place), where_about(place)),
            Self::Effect(Effect::Void) => {
                "Void: reverses every effect after it in its step".to_owned()
            }
            Self::Effect(effect) => effect_name(effect),
        }
    }

    /// Its id's name and index, for the debug API.
    pub(super) fn id(self) -> (&'static str, usize) {
        match self {
            Self::Where(place) => ("where", place as usize),
            Self::Effect(effect) => ("effect", effect as usize),
        }
    }

    fn leans(self) -> &'static [Attribute] {
        match self {
            Self::Where(place) => place.skill().leans(),
            Self::Effect(effect) => effect.skill().leans(),
        }
    }

    pub(super) fn icon_path(self) -> String {
        let skill = match self {
            Self::Where(place) => place.skill(),
            Self::Effect(effect) => effect.skill(),
        };
        skill_icon(skill).unwrap_or_else(|| "icons/lorc/magic-swirl.png".to_owned())
    }

    /// How it is drawn as a tool: pale when `locked`, its tip then saying
    /// when it unlocks (a where, by `skills`); an effect's tip says what it
    /// does and what it does after a Void (`spell::effect_about`).
    pub(super) fn tool(
        self,
        locked: bool,
        (skills, assets, lang): (&Skills, &AssetServer, &Lang),
    ) -> ToolLook {
        let tip = match (self, locked) {
            (Self::Where(place), true) => format!("{} {}", self.tip(), unlock_words(place, skills)),
            (Self::Effect(effect), _) => effect_about(effect, lang),
            _ => self.tip(),
        };
        ToolLook {
            icon: assets.load(self.icon_path()),
            colour: self.colour(),
            tip,
            locked,
            // Only wheres are octagons; effects stay square (owner,
            // 2026-11-29).
            shape: match self {
                Self::Where(_) => ToolShape::Octagon,
                Self::Effect(_) => ToolShape::Square,
            },
            ..Default::default()
        }
    }

    /// The colour of what its skill leans on.
    fn colour(self) -> Color {
        attribute_colour(self.leans(), Shade::Active)
    }

    /// How it is drawn while dragged: as an ability (wheres round, effects
    /// square), as `dom` draws what is held.
    pub(super) fn look(self, assets: &AssetServer) -> AbilityLook {
        AbilityLook {
            icon: assets.load(self.icon_path()),
            name: self.tip(),
            passive: matches!(self, Self::Where(_)),
            usable: true,
            colour: self.colour(),
            item: None,
        }
    }
}

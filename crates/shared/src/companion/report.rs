//! What a pet doing a trick tells its owner (companions plan PR 9), worded
//! by the client from `companion.ftl`.

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;
use crate::lang::{Args, Lang, RenderError};

/// The eight ways, for saying where something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Compass {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Compass {
    /// The way from one cell to another (`y` growing southwards); `None`
    /// for the same cell.
    pub fn of(dx: i64, dy: i64) -> Option<Self> {
        if dx == 0 && dy == 0 {
            return None;
        }
        // Within about 22.5° of an axis counts as straight: |minor| × 5 ≤
        // |major| × 2 (tan 22.5° is about 0.41).
        let straight = |minor: i64, major: i64| minor.abs() * 5 <= major.abs() * 2;
        Some(match (dx.signum(), dy.signum()) {
            _ if straight(dx, dy) && dy < 0 => Self::North,
            _ if straight(dx, dy) => Self::South,
            _ if straight(dy, dx) && dx > 0 => Self::East,
            _ if straight(dy, dx) => Self::West,
            (1, -1) => Self::NorthEast,
            (1, _) => Self::SouthEast,
            (_, -1) => Self::NorthWest,
            _ => Self::SouthWest,
        })
    }

    /// Its words.
    pub fn words(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::NorthEast => "north-east",
            Self::East => "east",
            Self::SouthEast => "south-east",
            Self::South => "south",
            Self::SouthWest => "south-west",
            Self::West => "west",
            Self::NorthWest => "north-west",
        }
    }
}

/// What a pet doing a trick has to tell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrickReport {
    /// Fetch coins: it brought coins worth this many copper.
    Fetched { copper: u64 },
    /// Scout: back, having seen these creatures (how many of each) that way;
    /// none, it saw nobody.
    Scouted {
        way: Option<Compass>,
        seen: Vec<(CreatureKind, u16)>,
    },
    /// Search: its nose found a creature out of your sight, that way and
    /// that many cells off.
    Smelled {
        kind: CreatureKind,
        way: Compass,
        cells: u16,
    },
    /// Search or Scout: its nose found something hidden (a trap or a secret
    /// door), now known to you.
    Found,
}

impl TrickReport {
    /// What it says, of the pet called `name`.
    pub fn text(&self, name: &str, lang: &Lang) -> Result<String, RenderError> {
        let args = Args::new().name("name", name);
        match self {
            Self::Fetched { copper } => {
                let coins = coin_words(*copper);
                lang.render("companion-fetched", &args.text("coins", coins))
            }
            Self::Scouted { seen, .. } if seen.is_empty() => {
                lang.render("companion-scouted-nobody", &args)
            }
            Self::Scouted { way, seen } => {
                let list: Vec<String> = (seen.iter())
                    .map(|(kind, count)| match count {
                        1 => kind.def().name.to_lowercase(),
                        n => format!("{n} × {}", kind.def().name.to_lowercase()),
                    })
                    .collect();
                let way = way.map_or("about", Compass::words);
                let args = args.text("seen", list.join(", ")).text("way", way);
                lang.render("companion-scouted", &args)
            }
            Self::Smelled { kind, way, cells } => {
                let args = (args.text("creature", kind.def().name.to_lowercase()))
                    .text("way", way.words())
                    .count("cells", i64::from(*cells));
                lang.render("companion-smelled", &args)
            }
            Self::Found => lang.render("companion-found", &args),
        }
    }
}

/// A sum as "2 silver, 5 copper", leaving out what is none.
pub(super) fn coin_words(copper: u64) -> String {
    let coins = crate::value::Coins::from_copper(copper);
    let parts: Vec<String> = [
        (coins.gold, "gold"),
        (coins.silver, "silver"),
        (coins.copper, "copper"),
    ]
    .iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, name)| format!("{count} {name}"))
    .collect();
    match parts.is_empty() {
        true => "nothing".to_owned(),
        false => parts.join(", "),
    }
}

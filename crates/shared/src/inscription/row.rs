//! A rune's row of the tables, in words (`lang/en/rune.ftl`), for its tooltip.

use super::{Place, Word};
use crate::lang::{Args, Lang};
use crate::rune::skill_of;

/// Everything a rune can mean. Only for someone who knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuneRow {
    /// "Þorn".
    pub name: String,
    pub lines: Vec<RowLine>,
}

/// What it means in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowLine {
    /// The one `place_if_added` gives is picked out.
    pub place: Place,
    /// "As the When".
    pub heading: String,
    /// "A loud noise".
    pub effect: String,
}

impl Word {
    /// The places it can take, in the tables' order.
    pub fn places(self) -> [Place; 3] {
        match self {
            Self::Doing(_) => [Place::When, Place::Do, Place::Ending],
            Self::Thing(_) => [Place::When, Place::With, Place::Alone],
        }
    }
}

impl Place {
    /// Its name in the language files.
    fn key(self) -> &'static str {
        match self {
            Self::When => "when",
            Self::Do => "do",
            Self::With => "with",
            Self::Ending => "ending",
            Self::Alone => "alone",
        }
    }
}

/// A rune's whole row, `None` for what isn't one.
pub fn rune_row(rune: u8, lang: &Lang) -> Option<RuneRow> {
    let word = Word::of(rune)?;
    let id = format!("rune-{}", skill_of(rune)?.key());
    let lines = word.places().map(|place| RowLine {
        place,
        heading: say(lang, &format!("rune-place-{}", place.key())),
        effect: say(lang, &format!("{id}.{}", place.key())),
    });
    Some(RuneRow {
        name: say(lang, &id),
        lines: lines.into(),
    })
}

/// A message without values. What can't be rendered shows as far as it can.
fn say(lang: &Lang, id: &str) -> String {
    lang.render(id, &Args::new())
        .unwrap_or_else(|error| error.text)
}

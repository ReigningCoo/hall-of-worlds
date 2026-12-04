//! What a design needs (jewellery plan PR 2): a ring its band; a necklace its
//! strand (a chain or torc cast, or a leather cord) and the blank its
//! ornament hangs from. A design not asking a necklace's strand gets a chain,
//! not asking its ornament none.

use super::Blank;
use crate::craft::Draft;
use crate::item::ItemKind;
use crate::item_form::{OrnamentKind, StrandKind};

/// The top row's piece: a blank, or a leather cord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Main {
    Blank(Blank),
    Cord,
}

/// The pieces a design is finished from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    pub main: Main,
    /// The bottom row's: a mount or charm.
    pub extra: Option<Blank>,
    /// A necklace's strand and ornament as made; none for a ring.
    pub strand: Option<StrandKind>,
    pub ornament: Option<OrnamentKind>,
}

impl Parts {
    /// What `draft` needs; `None` for what Jewellery doesn't make.
    pub fn of(draft: &Draft) -> Option<Self> {
        match draft.kind {
            ItemKind::Ring => Some(Self {
                main: Main::Blank(Blank::RingBlank),
                extra: None,
                strand: None,
                ornament: None,
            }),
            ItemKind::Necklace => {
                let strand = draft.request.strand.unwrap_or(StrandKind::Chain);
                let ornament = draft.request.ornament.unwrap_or(OrnamentKind::None);
                let main = Blank::of_strand(strand).map_or(Main::Cord, Main::Blank);
                Some(Self {
                    main,
                    extra: Blank::of_ornament(ornament),
                    strand: Some(strand),
                    ornament: Some(ornament),
                })
            }
            _ => None,
        }
    }

    /// The blank the top row casts, if it is cast.
    pub fn main_blank(&self) -> Option<Blank> {
        match self.main {
            Main::Blank(blank) => Some(blank),
            Main::Cord => None,
        }
    }
}

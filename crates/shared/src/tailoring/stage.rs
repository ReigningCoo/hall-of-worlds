//! Where a piece of stock stands in tailoring's chain (tailoring plan PR
//! 3): raw or readied fibre, singles or plied thread, or cloth; and the
//! fibre it is of, for its traits.

use super::{Prep, Textile};
use crate::fibre::Fibre;
use crate::item::Item;
use crate::stock::{Stock, StockForm};

/// What a piece is to tailoring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Raw fibre, or tow; readied by the Cards (`prep`).
    Fibre { prep: Option<Prep> },
    /// Thread, singles or plied.
    Thread { plied: bool },
    /// Cloth (felt too).
    Cloth,
}

impl Stage {
    /// The stage of a piece of stock, if tailoring works it.
    pub fn of(form: &StockForm) -> Option<Stage> {
        let textile = form.textile.clone().unwrap_or_default();
        match form.stock {
            Stock::Fibre => Some(Self::Fibre { prep: textile.prep }),
            Stock::Thread => Some(Self::Thread {
                plied: textile.plied,
            }),
            Stock::Cloth => Some(Self::Cloth),
            _ => None,
        }
    }

    /// The same of an item, if it is stock tailoring works.
    pub fn of_item(item: &Item) -> Option<Stage> {
        Self::of(item.stock()?)
    }
}

/// The fibre a piece is of: raw fibre's own, else the one its source keeps,
/// else the first spinning into its material (shop thread and cloth).
pub fn fibre_of(form: &StockForm) -> Option<Fibre> {
    let kept = form.source.as_deref().and_then(Fibre::of_key);
    kept.or_else(|| Fibre::of_thread(form.material).next())
}

/// A piece's textile, empty when none was kept.
pub fn textile_of(form: &StockForm) -> Textile {
    form.textile.clone().unwrap_or_default()
}

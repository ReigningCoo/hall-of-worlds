//! Materials used by grams plus waste (owner): a step takes what the item
//! needs and a craft's share more, cut from a piece of stock
//! (`stock::take_grams`), the rest staying a smaller piece.

use crate::id::Id;
use crate::item::{Item, Quality};
use crate::stock::take_grams;

/// What a step uses of one material: the grams the item keeps, and the waste
/// in percent of them (offcuts, scale, sawdust).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialUse {
    pub grams: u32,
    pub waste_percent: u32,
}

impl MaterialUse {
    /// The grams taken from the stock: the grams and their waste, rounded up.
    pub fn taken(self) -> u32 {
        self.grams + (self.grams * self.waste_percent).div_ceil(100)
    }
}

/// What `take_material` took from a piece.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    /// All of it: the caller uses the piece up.
    Whole,
    /// A new piece cut off (`id`), the rest left in the old one.
    Cut(Box<Item>),
}

/// Takes what `used` asks from a piece of stock: `None` if it isn't stock or
/// holds too little.
pub fn take_material(piece: &mut Item, used: MaterialUse, id: Id) -> Option<Taken> {
    let have = piece.stock()?.grams;
    let want = used.taken();
    match want.cmp(&have) {
        std::cmp::Ordering::Greater => None,
        std::cmp::Ordering::Equal => Some(Taken::Whole),
        std::cmp::Ordering::Less => {
            take_grams(piece, want, id).map(|cut| Taken::Cut(Box::new(cut)))
        }
    }
}

/// The least quality among materials (owner: least material quality), those
/// without quality as Common, each worse as it has decayed
/// (`Item::material_quality`); a stack counts by its top, the one used (the
/// most decayed); Common for none.
pub fn least_material_quality<'a>(materials: impl IntoIterator<Item = &'a Item>) -> Quality {
    (materials.into_iter())
        .map(|item| item.top().material_quality().unwrap_or(Quality::Common))
        .min()
        .unwrap_or(Quality::Common)
}

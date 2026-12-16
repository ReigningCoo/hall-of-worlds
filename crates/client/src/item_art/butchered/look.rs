//! `ButcheredLook`: what can be seen of a part taken from a corpse (butchered
//! parts plan PR 2): a cut of meat by its shape, tinted by the kind of meat,
//! a hide in that very animal's coat, or an organ, fat or other part by its
//! key (PR 3), and the cells it fills.

use shared::butchery::Piece;
use shared::herb::Rgb;
use shared::item::Item;
use shared::livestock::{Carcass, Class, Cure};

use super::colour::{meat_tint, usual_coat};
use super::cut::Cut;
use super::fats::Fat;
use super::organs::Organ;
use super::others::Other;

/// How a hide's outer side looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coat {
    /// Short hair, as leather is tanned from (cowhide, deerskin).
    Hair,
    /// Long soft fur, kept on as a pelt (wolf, fox).
    Fur,
    /// A sheep's, llama's or alpaca's curly wool.
    Fleece,
    /// A reptile's or fish's scaly skin.
    Scales,
}

/// What is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drawing {
    Cut(Cut),
    Hide(Coat),
    Organ(Organ),
    Fat(Fat),
    Other(Other),
}

/// How a butchered part looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ButcheredLook {
    pub drawing: Drawing,
    /// The meat's colour (a hide's flesh side is drawn paler).
    pub tint: Rgb,
    /// The animal's coat or skin, from the corpse; its usual one for old items.
    pub coat: Rgb,
    /// The cells it fills, wide and long (`ButcheredForm::shape`).
    pub cells: (u8, u8),
}

impl ButcheredLook {
    /// A butchered item's look (a stack's by its top item), or `None` for
    /// anything else. A part whose key is unknown (an old item's testicles)
    /// is drawn as a plain organ.
    pub fn of(item: &Item) -> Option<Self> {
        let form = item.top().butchered()?;
        let carcass = Carcass::of_key(&form.animal);
        let class = carcass.map_or(Class::Mammal, |carcass| carcass.class);
        let drawing = match &form.piece {
            Piece::Hide => Drawing::Hide(coat_of(&form.animal, class, carcass)),
            Piece::Meat => Drawing::Cut(Cut::of_name(&form.name, class)),
            Piece::Organ(key) => part(Organ::of_key(key).map(Drawing::Organ)),
            Piece::Fat(key) => part(Fat::of_key(key).map(Drawing::Fat)),
            Piece::Other(key) => part(Other::of_key(key).map(Drawing::Other)),
        };
        let shape = form.shape();
        Some(Self {
            drawing,
            tint: meat_tint(&form.animal, class),
            coat: form
                .coat
                .map_or_else(|| usual_coat(&form.animal), |[r, g, b]| Rgb(r, g, b)),
            cells: (shape.width, shape.height),
        })
    }
}

/// A part's drawing, or the plain organ for a key not drawn on its own.
fn part(drawing: Option<Drawing>) -> Drawing {
    drawing.unwrap_or(Drawing::Organ(Organ::Plain))
}

/// How this animal's hide looks on its outer side.
fn coat_of(animal: &str, class: Class, carcass: Option<Carcass>) -> Coat {
    if matches!(class, Class::Reptile | Class::Fish) {
        return Coat::Scales;
    }
    if matches!(animal, "sheep" | "llama" | "alpaca") {
        return Coat::Fleece;
    }
    match carcass
        .and_then(|carcass| carcass.hide)
        .map(|hide| hide.cure)
    {
        Some(Cure::Pelt) => Coat::Fur,
        _ => Coat::Hair,
    }
}

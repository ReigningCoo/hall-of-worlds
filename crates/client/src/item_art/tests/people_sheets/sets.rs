//! The sets of clothes and armour people are drawn and tried in, the same every time.

use shared::armour::Construction;
use shared::armour::legs::{self, LegsKind};
use shared::armour::set::{self, SetKind};
use shared::clothing::{self, ClothingPiece};
use shared::footwear::{self, FootwearPiece};
use shared::item::Quality;
use shared::item_form::ItemForm;
use shared::rng::Seed;
use shared::underclothes::{self, UnderPiece};
use shared::wear::WornLook;

pub(super) const QUALITY: Quality = Quality::Common;

/// Each set with its name, from the least covering to the most.
pub(in crate::item_art) fn all() -> Vec<(String, Vec<WornLook>)> {
    let under =
        |piece| ItemForm::Under(underclothes::roll(&mut Seed::new(3).rng(), piece, QUALITY));
    let cloth = |piece| ItemForm::Clothing(clothing::roll(&mut Seed::new(5).rng(), piece, QUALITY));
    let feet = |piece| ItemForm::Footwear(footwear::roll(&mut Seed::new(7).rng(), piece, QUALITY));
    let sets = [
        (
            "Underclothes",
            vec![under(UnderPiece::Shirt), under(UnderPiece::Hose)],
        ),
        (
            "Light clothes",
            vec![
                cloth(ClothingPiece::Tunic),
                cloth(ClothingPiece::Trousers),
                feet(FootwearPiece::Shoes),
            ],
        ),
        (
            "Doublet",
            vec![
                under(UnderPiece::Hose),
                cloth(ClothingPiece::Doublet),
                cloth(ClothingPiece::Belt),
                feet(FootwearPiece::Boots),
            ],
        ),
        (
            "Skirt",
            vec![cloth(ClothingPiece::Bodice), cloth(ClothingPiece::Skirt)],
        ),
        ("Robe", vec![cloth(ClothingPiece::Robe)]),
        (
            "Mail",
            vec![
                armour(SetKind::Coat, Construction::Mail),
                mail_chausses(),
                feet(FootwearPiece::Boots),
            ],
        ),
        ("Plate", vec![armour(SetKind::Full, Construction::Plate)]),
    ];
    (sets.into_iter())
        .map(|(name, forms)| (name.to_string(), forms.into_iter().map(worn).collect()))
        .collect()
}

pub(super) fn worn(form: ItemForm) -> WornLook {
    WornLook {
        form,
        quality: Some(QUALITY),
        fingers: None,
        sheathed: false,
    }
}

/// The first set of this kind rolled in this make.
fn armour(kind: SetKind, make: Construction) -> ItemForm {
    (0..5000)
        .map(|seed| set::roll(&mut Seed::new(seed).rng(), kind, None, QUALITY))
        .find(|set| set.construction() == make)
        .map(|set| ItemForm::Set(Box::new(set)))
        .expect("one in this make")
}

fn mail_chausses() -> ItemForm {
    (0..5000)
        .map(|seed| {
            legs::roll(
                &mut Seed::new(seed).rng(),
                LegsKind::Chausses,
                None,
                QUALITY,
            )
        })
        .find(|legs| legs.construction == Construction::Mail)
        .map(ItemForm::Legs)
        .expect("one of mail")
}

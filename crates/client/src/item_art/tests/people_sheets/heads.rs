//! What people have on and round their heads, for looking at those close up: every way
//! of wearing hair and a beard, then one of each kind of helmet, hood, hat, coif and
//! neck piece.

use std::collections::BTreeSet;

use shared::armour::head::{self, HeadKind};
use shared::armour::neck::{self, NeckKind};
use shared::body::{Beard, Hair, HairStyle};
use shared::clothing::{self, ClothingPiece, Garment};
use shared::item_form::ItemForm;
use shared::rng::Seed;
use shared::underclothes::{self, UnderPiece};
use shared::wear::WornLook;

use super::sets::{QUALITY, worn};

/// Each hair and beard, and what is worn, with its name.
pub(in crate::item_art) type Heads = Vec<(String, Option<Hair>, Vec<WornLook>)>;

/// Every style of hair, each with a beard of another kind.
pub(in crate::item_art) fn hair() -> Heads {
    use Beard::{Braided, Forked, Full, Long, None as NoBeard, Short};
    [
        (HairStyle::Bald, NoBeard),
        (HairStyle::Short, NoBeard),
        (HairStyle::Long, NoBeard),
        (HairStyle::Short, Short),
        (HairStyle::TiedBack, Full),
        (HairStyle::Long, Long),
        (HairStyle::Braids, Braided),
        (HairStyle::Topknot, Forked),
        (HairStyle::Crest, NoBeard),
        (HairStyle::Curly, NoBeard),
    ]
    .into_iter()
    .map(|(style, beard)| {
        let name = format!("{} hair, {} beard", style.name(), beard.name());
        (name, Some(Hair { style, beard }), Vec::new())
    })
    .collect()
}

/// The first rolled of every kind of thing worn on the head or round the neck, told
/// apart by `kind`.
fn one_of_each(roll: impl Fn(u64) -> Option<(String, ItemForm)>) -> Heads {
    let mut seen = BTreeSet::new();
    (0..400)
        .filter_map(roll)
        .filter(|(kind, _)| seen.insert(kind.clone()))
        .map(|(kind, form)| (kind, None, vec![worn(form)]))
        .collect()
}

/// One of each kind of helmet by how it covers the face, hood, cap, headcloth,
/// headdress, hat, coif, wimple and neck piece.
pub(in crate::item_art) fn worn_on_heads() -> Heads {
    let mut heads = Heads::new();
    for kind in [
        HeadKind::Helmet,
        HeadKind::Cap,
        HeadKind::Coif,
        HeadKind::BevoredHelm,
    ] {
        heads.extend(one_of_each(|seed| {
            let form = head::roll(&mut Seed::new(seed).rng(), kind, None, QUALITY);
            Some((format!("{kind:?} {:?}", form.face), ItemForm::Head(form)))
        }));
    }
    for piece in [
        ClothingPiece::Hood,
        ClothingPiece::Cap,
        ClothingPiece::Headcloth,
        ClothingPiece::Headdress,
        ClothingPiece::Hat,
        ClothingPiece::Neckwear,
        ClothingPiece::Shawl,
    ] {
        heads.extend(one_of_each(|seed| {
            let form = clothing::roll(&mut Seed::new(seed).rng(), piece, QUALITY);
            let kind = match &form.garment {
                Garment::Hood(hood) => format!("{:?} chaperon {}", hood.face, hood.chaperon),
                Garment::Cap(cap) => format!("ear flaps {}", cap.ear_flaps),
                Garment::Headcloth(cloth) => {
                    format!("{:?} face covered {}", cloth.form, cloth.face_covered)
                }
                Garment::Headdress(dress) => format!("{:?}", dress.form),
                Garment::Hat(hat) => format!("chin strap {}", hat.chin_strap),
                Garment::Neckwear(neckwear) => format!("{:?}", neckwear.form),
                _ => String::new(),
            };
            Some((format!("{piece:?} {kind}"), ItemForm::Clothing(form)))
        }));
    }
    for piece in [UnderPiece::Coif, UnderPiece::Wimple] {
        heads.extend(one_of_each(|seed| {
            let form = underclothes::roll(&mut Seed::new(seed).rng(), piece, QUALITY);
            let kind = match &form.garment {
                underclothes::Garment::Coif(coif) => format!("{:?}", coif.form),
                _ => String::new(),
            };
            Some((format!("{piece:?} {kind}"), ItemForm::Under(form)))
        }));
    }
    for kind in NeckKind::ALL {
        heads.extend(one_of_each(|seed| {
            let form = neck::roll(&mut Seed::new(seed).rng(), kind, None, QUALITY);
            let high = format!("{kind:?} high {}", form.high);
            Some((high, ItemForm::Neck(form)))
        }));
    }
    heads
}

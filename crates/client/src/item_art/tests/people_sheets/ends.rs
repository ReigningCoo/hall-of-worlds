//! What people are drawn holding, and wearing on their hands and feet, for looking at
//! those close up.

use shared::armour::hands::{self, HandsPiece};
use shared::blade::{self, Family as Blade};
use shared::blunt::{self, Family as Blunt};
use shared::clothing::{self, ClothingPiece, Fingers, Garment};
use shared::creature::Size;
use shared::footwear::{self, FootwearPiece};
use shared::item_form::ItemForm;
use shared::ranged::{self, Design};
use shared::rng::Seed;
use shared::shield::{self, Family as Shield};
use shared::wear::WornLook;

use super::sets::{QUALITY, worn};

type Sets = Vec<(String, Vec<WornLook>)>;

fn named(sets: Vec<(&str, Vec<ItemForm>)>) -> Sets {
    (sets.into_iter())
        .map(|(name, forms)| (name.to_string(), forms.into_iter().map(worn).collect()))
        .collect()
}

/// Something held each way things are, and gloves of each make.
pub(super) fn hands() -> Sets {
    let sword = || blade(Blade::Sword);
    let gauntlets = || armour(HandsPiece::Gauntlets, 1);
    named(vec![
        ("Sword and shield", vec![sword(), shield(Shield::Round)]),
        ("Bow", vec![ranged(Design::Longbow)]),
        ("Spear", vec![blade(Blade::Spear)]),
        (
            "Club and fist",
            vec![blunt(Blunt::Club), blunt(Blunt::Fist)],
        ),
        ("Whip", vec![blunt(Blunt::Whip)]),
        ("Gloves", vec![gloves(Fingers::Five)]),
        ("Mittens, sword", vec![gloves(Fingers::Mitten), sword()]),
        (
            "Fingerless, bow",
            vec![gloves(Fingers::Fingerless), ranged(Design::Longbow)],
        ),
        ("Gauntlets", vec![gauntlets()]),
        (
            "Gauntlets, sword and shield",
            vec![gauntlets(), sword(), shield(Shield::Kite)],
        ),
    ])
}

/// Something on the feet of each kind.
pub(super) fn feet() -> Sets {
    let feet = |piece| ItemForm::Footwear(footwear::roll(&mut Seed::new(7).rng(), piece, QUALITY));
    named(vec![
        ("Sandals", vec![feet(FootwearPiece::Sandals)]),
        ("Shoes", vec![feet(FootwearPiece::Shoes)]),
        ("Boots", vec![feet(FootwearPiece::Boots)]),
        ("Clogs", vec![feet(FootwearPiece::Clogs)]),
        ("Slippers", vec![feet(FootwearPiece::Slippers)]),
    ])
}

fn blade(family: Blade) -> ItemForm {
    let form = blade::roll_blade(&mut Seed::new(2).rng(), family, QUALITY);
    ItemForm::Blade(Box::new(form))
}

fn blunt(family: Blunt) -> ItemForm {
    let form = blunt::roll_blunt(&mut Seed::new(2).rng(), family, QUALITY);
    ItemForm::Blunt(Box::new(form))
}

fn shield(family: Shield) -> ItemForm {
    shield::roll_shield(&mut Seed::new(2).rng(), family, Size::Medium, None)
        .map(|form| ItemForm::Shield(Box::new(form)))
        .expect("a shield")
}

fn ranged(design: Design) -> ItemForm {
    ranged::roll_design(&mut Seed::new(2).rng(), design, Size::Medium, None)
        .map(ItemForm::Ranged)
        .expect("a weapon")
}

fn armour(piece: HandsPiece, seed: u64) -> ItemForm {
    ItemForm::Hands(hands::roll(&mut Seed::new(seed).rng(), piece, None))
}

fn gloves(fingers: Fingers) -> ItemForm {
    (0..500)
        .map(|seed| clothing::roll(&mut Seed::new(seed).rng(), ClothingPiece::Gloves, QUALITY))
        .find(|form| matches!(&form.garment, Garment::Gloves(gloves) if gloves.fingers == fingers))
        .map(ItemForm::Clothing)
        .expect("a pair")
}

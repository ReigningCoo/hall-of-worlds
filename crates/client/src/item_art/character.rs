//! A character's picture: its body with everything that can be seen of what it
//! wears, each piece built in place on its frame, drawn as an item's picture is.

use bevy::prelude::*;
use shared::armour::hands::Hand;
use shared::behaviour::Caste;
use shared::body::{Beard, Hair, Layout};
use shared::creature::{CreatureKind, Size};
use shared::gender::Gender;
use shared::item_form::ItemForm;
use shared::livestock::Stage;
use shared::sheet::{Appearance, Trait};
use shared::wear::WornLook;

mod cover;
mod down;
mod dressed;
mod own_size;
mod portrait;

pub(super) use dressed::{BODY_PIECES, dressed};
pub use own_size::at_own_size;
pub use portrait::portrait_look;
pub(super) use portrait::{PORTRAIT_CELLS, portrait_scale};

use super::armour::set;
use super::colours::Colours;
use super::{
    ArmsLook, FeetLook, FootwearLook, HandsLook, HeadLook, LegsLook, Look, NeckLook, Part, SetLook,
    ShouldersLook, TorsoLook, WaistLook, body,
};

/// A character's picture is square, to stand in place of a token's icon.
pub(super) const CELLS: (u8, u8) = (2, 2);

/// A piece's own picture never comes into it: only its form.
const ANY: (u8, u8) = (1, 1);

/// How a grown creature of this kind and gender looks wearing these, if its body is
/// drawn: what its token shows in place of its icon, its body in its own colours, bare
/// when nothing it wears is drawn (`character_look_at`).
pub fn character_look(
    kind: CreatureKind,
    gender: Gender,
    appearance: &Appearance,
    worn: &[WornLook],
) -> Option<Look> {
    character_look_at(kind, gender, Stage::Adult, appearance, worn)
}

/// As `character_look`, at a stage of its life. An animal is its bare body (only its
/// tack drawn on it), with its sex's horns and size where they differ, young
/// or juvenile, or with a castrate's look when Neutral (`Layout::of_stage`); a young
/// bird in its down.
pub fn character_look_at(
    kind: CreatureKind,
    gender: Gender,
    stage: Stage,
    appearance: &Appearance,
    worn: &[WornLook],
) -> Option<Look> {
    // A hive member's body is its caste's (`Layout::of_caste`).
    let layout = match Caste::of_look(appearance, kind) {
        Some(caste) => Layout::of_caste(kind, caste)?,
        None => Layout::of_stage(kind, gender, stage)?,
    };
    let mut hair = appearance.hair(kind);
    if !Trait::Beard.applies(kind, gender) {
        // Not even the one its kind has when none is chosen, as a dwarf's.
        hair.beard = Beard::None;
    }
    let height = appearance.height_share(kind);
    if layout.worn_frame().is_none() {
        // An animal's layout is at its own size: taller or shorter by its looks.
        let layout = layout.scaled(height);
        let colours = Colours::of(kind, appearance);
        return Some(Look::Body {
            layout: Box::new(layout),
            height: layout.spine.base[1],
            colours: match stage {
                Stage::Young => down::in_down(kind, colours),
                _ => colours,
            },
            hair,
            // Tack (`shared::tack`): its only thing drawn yet.
            tack: worn.iter().find_map(|worn| match &worn.form {
                ItemForm::Tack(tack) => Some(*tack),
                _ => None,
            }),
        });
    }
    let worn: Vec<Look> = worn.iter().filter_map(piece_look).collect();
    Some(Look::Character {
        kind,
        worn,
        colours: Colours {
            sex: gender,
            ..Colours::of(kind, appearance)
        },
        hair,
        height,
    })
}

/// How one worn thing looks, for its form.
fn piece_look(worn: &WornLook) -> Option<Look> {
    if worn.sheathed {
        // In the holder before it, at the hip (`sheath::hung_on`).
        let weapon = WornLook {
            sheathed: false,
            ..worn.clone()
        };
        return piece_look(&weapon).map(|look| Look::Sheathed(Box::new(look)));
    }
    let quality = worn.quality;
    Some(match &worn.form {
        ItemForm::Hands(form) => Look::Hands {
            hands: HandsLook::new(*form, Hand::digits(worn.fingers), ANY),
            quality,
        },
        ItemForm::Shoulders(form) => Look::Shoulders {
            shoulders: ShouldersLook::new(*form, ANY),
            quality,
        },
        ItemForm::Torso(form) => Look::Torso {
            torso: TorsoLook::new(*form, ANY),
            quality,
        },
        ItemForm::Head(form) => Look::Head {
            head: HeadLook::new(*form, ANY),
            quality,
        },
        ItemForm::Arms(form) => Look::Arms {
            arms: ArmsLook::new(*form, ANY),
            quality,
        },
        ItemForm::Legs(form) => Look::Legs {
            legs: LegsLook::new(*form, ANY),
            quality,
        },
        ItemForm::Waist(form) => Look::Waist {
            waist: WaistLook::new(*form, ANY),
            quality,
        },
        ItemForm::Feet(form) => Look::Feet {
            feet: FeetLook::new(*form, ANY),
            quality,
        },
        ItemForm::Neck(form) => Look::Neck {
            neck: NeckLook::new(*form, ANY),
            quality,
        },
        ItemForm::Footwear(form) => Look::Footwear {
            footwear: FootwearLook::new(*form, ANY),
            quality,
        },
        ItemForm::Set(form) => Look::Set {
            set: SetLook::new(**form, Hand::digits(worn.fingers), ANY),
            quality,
        },
        ItemForm::Under(form) => Look::Under {
            under: super::UnderLook::new(*form, ANY),
            quality,
        },
        // Settings' sizes don't show worn: only gems against their settings.
        ItemForm::Necklace(form) => Look::Necklace {
            necklace: super::NecklaceLook::new(form, Size::Medium),
            quality,
        },
        ItemForm::Clothing(form) => Look::Clothing {
            clothing: super::ClothingLook::new(*form, ANY).with_digits(Hand::digits(worn.fingers)),
            quality,
        },
        // Held: drawn in a hand on the model (`held.rs`), never in pictures.
        ItemForm::Blade(form) => Look::Blade {
            blade: super::BladeLook {
                form: **form,
                cells: ANY,
            },
            quality,
        },
        ItemForm::Ranged(form) => Look::Ranged {
            ranged: super::RangedLook {
                form: *form,
                cells: ANY,
            },
            quality,
        },
        ItemForm::Blunt(form) => Look::Blunt {
            blunt: super::BluntLook::new(form, ANY),
            quality,
        },
        ItemForm::Shield(form) => Look::Shield {
            shield: super::ShieldLook::new(form, ANY),
            quality,
        },
        // Hung at a hip (`sheath::hung_on`).
        ItemForm::Sheath(form) => Look::Sheath(super::SheathLook::new(*form, quality)),
        ItemForm::Gem(_)
        | ItemForm::Ring(_)
        | ItemForm::Ammo(_)
        | ItemForm::Key(_)
        | ItemForm::Herb(_)
        | ItemForm::Bottle(_)
        | ItemForm::Cask(_)
        | ItemForm::Vessel(_)
        | ItemForm::Flour(_)
        | ItemForm::Stock(_)
        | ItemForm::Work(_)
        | ItemForm::Furniture(_)
        | ItemForm::Part(_)
        | ItemForm::Trap(_)
        | ItemForm::Lace(_)
        | ItemForm::Dyestuff(_)
        | ItemForm::Colourant(_)
        | ItemForm::Glaze(_)
        | ItemForm::Ware(_)
        | ItemForm::Egg(_)
        | ItemForm::Butchered(_)
        | ItemForm::Spoiled(_)
        | ItemForm::Pet(_)
        | ItemForm::Tack(_)
        | ItemForm::Food(_)
        | ItemForm::Yeast(_)
        | ItemForm::Log(_)
        | ItemForm::Kindling(_)
        | ItemForm::Ointment(_)
        | ItemForm::Paste(_)
        | ItemForm::Powder(_)
        | ItemForm::Fruit(_)
        | ItemForm::Vegetable(_)
        | ItemForm::Fungus(_)
        | ItemForm::Recipe(_)
        | ItemForm::SpellScroll(_)
        | ItemForm::Lantern(_) => {
            return None;
        }
    })
}

/// A body of this kind wearing these, filling its picture (or, with `standing`,
/// in a portrait at that scale: `portrait_scale`), in its own colours, with what
/// can be seen of its hair.
#[allow(clippy::too_many_arguments)]
pub(super) fn character_parts(
    kind: CreatureKind,
    worn: &[Look],
    colours: Colours,
    hair: Hair,
    standing: Option<f32>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    // What is held is drawn on the model only: a pike would shrink the picture.
    let worn: Vec<Look> = worn
        .iter()
        .filter(|look| !super::held::is_held(look))
        .cloned()
        .collect();
    let Some((pieces, _, layout)) = dressed(kind, &worn, colours, hair) else {
        return Vec::new();
    };
    let cells = if standing.is_some() {
        PORTRAIT_CELLS
    } else {
        CELLS
    };
    let turned = body::turn_of(&layout);
    set::fit_standing(pieces, cells, turned, standing, meshes, materials)
}

#[cfg(test)]
mod tests;

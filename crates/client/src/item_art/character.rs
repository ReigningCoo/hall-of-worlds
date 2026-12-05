//! A character's picture: its body with everything that can be seen of what it
//! wears, each piece built in place on its frame, drawn as an item's picture is.

use bevy::prelude::*;
use shared::armour::hands::Hand;
use shared::body::{Hair, Layout};
use shared::creature::{CreatureKind, Size};
use shared::gender::Gender;
use shared::item_form::ItemForm;
use shared::livestock::Stage;
use shared::sheet::Appearance;
use shared::wear::WornLook;

mod cover;
mod down;
mod portrait;

pub use portrait::portrait_look;
pub(super) use portrait::{PORTRAIT_CELLS, portrait_scale};

use super::armour::{set, worn};
use super::colours::{Colours, material};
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

/// As `character_look`, at a stage of its life. An animal is its bare body, as
/// nothing is drawn on it yet, with its sex's horns and size where they differ, young
/// or juvenile, or with a castrate's look when Neutral (`Layout::of_stage`); a young
/// bird in its down.
pub fn character_look_at(
    kind: CreatureKind,
    gender: Gender,
    stage: Stage,
    appearance: &Appearance,
    worn: &[WornLook],
) -> Option<Look> {
    let layout = Layout::of_stage(kind, gender, stage)?;
    let hair = appearance.hair(kind);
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
        });
    }
    let worn: Vec<Look> = worn.iter().filter_map(piece_look).collect();
    Some(Look::Character {
        kind,
        worn,
        colours: Colours::of(kind, appearance),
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
        | ItemForm::Lace(_)
        | ItemForm::Dyestuff(_)
        | ItemForm::Colourant(_)
        | ItemForm::Glaze(_)
        | ItemForm::Ware(_)
        | ItemForm::Egg(_)
        | ItemForm::Butchered(_)
        | ItemForm::Spoiled(_)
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
    let Some((pieces, layout)) = dressed(kind, &worn, colours, hair) else {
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

/// A body of this kind wearing these, in millimetres on its frame (a person's height,
/// whatever the kind), in its own colours, with what can be seen of its hair; and its
/// layout. The skin and a taur's coat come first, either perhaps empty. `None` for a
/// kind with no frame to wear things on.
pub(super) fn dressed(
    kind: CreatureKind,
    worn: &[Look],
    colours: Colours,
    hair: Hair,
) -> Option<(set::Coloured, Layout)> {
    let layout = Layout::of(kind)?;
    // What is worn is built on the frame and moved into place: on a taur, up onto its
    // lower body.
    let (frame, offset) = layout.worn_frame()?;
    let offset = Vec3::new(offset[0] as f32, offset[1] as f32, offset[2] as f32);
    let (skin, coat) = body::build_coated(&layout);
    let (skin, marked) = body::split_marks(&layout, skin, colours.marks);
    let marks = colours.marks.map_or(colours.skin, |marks| marks.colour);
    let mut pieces: set::Coloured = vec![
        (skin, material(colours.skin)),
        (marked, material(marks)),
        (coat, material(colours.coat)),
        (body::wings(&layout), material(colours.feathers)),
    ];
    // The hair on the upper body's head, for a taur, under whatever covers it.
    let head = layout.upper_body().unwrap_or(layout);
    let cover = cover::cover_of(worn, &frame, offset.y);
    pieces.push((body::hair(&head, hair, cover), material(colours.hair)));
    pieces.push((body::coat_hair(&layout), material(colours.mane)));
    pieces.push((body::flesh(&layout), material(super::colours::FLESH)));
    // An aventail hangs from the helmet worn with it.
    let rim = worn.iter().find_map(|look| match look {
        Look::Head { head, .. } => Some(head.form.rim(&frame)),
        _ => None,
    });
    let wearer = super::clothing::Wearer::of(&layout, worn);
    for look in worn {
        for (triangles, stuff) in worn::worn(look, &frame, rim.as_deref(), &wearer) {
            let moved = triangles
                .into_iter()
                .map(|triangle| triangle.map(|corner| corner + offset))
                .collect();
            pieces.push((moved, stuff));
        }
    }
    pieces.extend(super::held::held_pieces(&layout, worn));
    pieces.extend(super::shield::slung_on(&layout, worn));
    pieces.extend(super::sheath::hung_on(&layout, worn));
    Some((pieces, layout))
}

#[cfg(test)]
mod tests;

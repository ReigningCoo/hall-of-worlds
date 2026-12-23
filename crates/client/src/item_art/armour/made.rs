//! What each form's parts are made of: their colours, and which hang or bend softly
//! (cloth, leather, padding, mail) and so are shaded smooth. Plates, scales, splints and
//! fittings keep their hard edges.

use bevy::prelude::*;
use shared::armour::Construction;
use shared::armour::arms::ArmsForm;
use shared::armour::feet::FeetForm;
use shared::armour::hands::HandsForm;
use shared::armour::head::HeadForm;
use shared::armour::legs::LegsForm;
use shared::armour::neck::NeckForm;
use shared::armour::shoulders::ShouldersForm;
use shared::armour::torso::TorsoForm;
use shared::armour::waist::WaistForm;
use shared::clothing::ClothingForm;
use shared::footwear::FootwearForm;
use shared::item::Quality;
use shared::material::{Category, Material};
use shared::underclothes::UnderForm;

use super::{Model, Stuff, arms, feet, hands, head, legs, neck, shoulders, torso, waist};
use crate::item_art::{CAMERA_AT, CAMERA_UP, Part, clothing, footwear, under};

pub(in crate::item_art) trait Made {
    fn material(&self, stuff: Stuff, quality: Option<Quality>) -> StandardMaterial;
    fn soft(&self, stuff: Stuff) -> bool;
}

/// Whether a part of armour of this make is soft.
fn soft_armour(stuff: Stuff, make: Construction, material: Material) -> bool {
    match stuff {
        Stuff::Backing | Stuff::Cloth => true,
        Stuff::Main | Stuff::Shade => match make {
            Construction::Padded | Construction::Leather | Construction::Mail => true,
            Construction::PlatesInCloth => {
                matches!(material.category(), Category::Textile | Category::Leather)
            }
            _ => false,
        },
        Stuff::Trim => make == Construction::Padded,
        _ => false,
    }
}

macro_rules! armour {
    ($($form:ty, $place:ident;)*) => {$(
        impl Made for $form {
            fn material(&self, stuff: Stuff, quality: Option<Quality>) -> StandardMaterial {
                $place::material_of(stuff, self, quality)
            }

            fn soft(&self, stuff: Stuff) -> bool {
                soft_armour(stuff, self.construction, self.material)
            }
        }
    )*};
}

armour! {
    ArmsForm, arms;
    FeetForm, feet;
    HandsForm, hands;
    HeadForm, head;
    LegsForm, legs;
    NeckForm, neck;
    ShouldersForm, shoulders;
    TorsoForm, torso;
    WaistForm, waist;
}

macro_rules! clothes {
    ($($form:ty, $place:ident;)*) => {$(
        impl Made for $form {
            fn material(&self, stuff: Stuff, quality: Option<Quality>) -> StandardMaterial {
                $place::material_of(stuff, self, quality)
            }

            /// All but buttons and buckles.
            fn soft(&self, stuff: Stuff) -> bool {
                stuff != Stuff::Rivet
            }
        }
    )*};
}

clothes! {
    ClothingForm, clothing;
    FootwearForm, footwear;
    UnderForm, under;
}

/// A piece's picture: the model, fitted to it, drawn facing the camera.
pub(in crate::item_art) fn picture_parts(
    model: Model,
    form: &impl Made,
    quality: Option<Quality>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let camera = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    (model.shaded(|stuff| form.soft(stuff)).into_iter())
        .filter(|(_, shaped, _)| !shaped.is_empty())
        .map(|(stuff, shaped, _)| Part {
            mesh: meshes.add(shaped.mesh()),
            material: materials.add(form.material(stuff, quality)),
            transform: Transform::from_rotation(camera.rotation),
        })
        .collect()
}

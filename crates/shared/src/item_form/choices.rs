//! What can be asked for: `choices`, every value each option of a `RollRequest` can
//! take for a kind of item, so whoever offers them needn't list them itself.

use super::Cut;
use super::armour::Piece;
use super::armour_choices::armour_choices;
use super::fields::fields;
use super::furniture_choices::furniture_choices;
use super::gem::GemAsk;
use super::jewel_choices::{necklace_choices, ring_choices};
use super::request::{Field, RollRequest};
use crate::armour::{Construction, Dye, Finish, Style};
use crate::blade;
use crate::item::{ItemKind, Quality};
use crate::material::{Category, Material};
use crate::sheath::sheath_choices;

/// The values each option can take. An option the kind doesn't take is empty (and
/// `limits` false). Each list is in its type's own order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    pub styles: Vec<Style>,
    pub constructions: Vec<Construction>,
    pub materials: Vec<Material>,
    pub finishes: Vec<Finish>,
    pub dyes: Vec<Dye>,
    pub gem_materials: Vec<Material>,
    pub gem_cuts: Vec<Cut>,
    pub settings: Vec<u8>,
    /// What a bottle may hold: the waters, the oils, then a potion.
    pub liquids: Vec<crate::potion::LiquidKind>,
    /// How many effects a bottle may hold, 0 (empty) first.
    pub effects: Vec<u8>,
    /// What size a cask may be, smallest first.
    pub cask_sizes: Vec<crate::cask::CaskSize>,
    /// Which vessels, smallest first.
    pub vessels: Vec<crate::vessel::VesselKind>,
    /// Ammunition's makes, whole ones first.
    pub ammo: Vec<crate::ranged::AmmoMake>,
    /// A furniture item's designs (`shared::furniture`), its kind's.
    pub furniture: Vec<crate::furniture::Furniture>,
    /// A furniture item's sizes, long side first: the design asked for's, else
    /// any of its kind's designs'.
    pub furniture_sizes: Vec<(u8, u8)>,
    /// A smith's part's designs (`shared::part`), its kind's.
    pub parts: Vec<crate::part::PartDesign>,
    /// A trap item's devices or triggers (`shared::trap`), its kind's.
    pub traps: Vec<crate::trap::TrapPiece>,
    /// A torso piece's own parts (smithing plan PR 9): mail's links, weave
    /// and rings, sleeves or none, scales' shape, scales' or lamellae's size.
    pub links: Vec<crate::armour::torso::Links>,
    pub weaves: Vec<crate::armour::torso::Weave>,
    pub rings: Vec<crate::armour::torso::Rings>,
    pub sleeves: Vec<bool>,
    pub scale_shapes: Vec<crate::armour::torso::ScaleShape>,
    pub plate_sizes: Vec<crate::armour::torso::PlateSize>,
    /// Footwear's own options (leatherwork plan PR 4).
    pub builds: Vec<crate::footwear::Build>,
    pub heights: Vec<crate::footwear::Height>,
    pub toes: Vec<crate::footwear::Toe>,
    pub heels: Vec<crate::footwear::Heel>,
    pub fastenings: Vec<crate::footwear::Fastening>,
    pub decorations: Vec<crate::footwear::Decoration>,
    /// Rings' and necklaces' own options (jewellery plan PR 2).
    pub profiles: Vec<super::Profile>,
    pub band_widths: Vec<super::BandWidth>,
    pub surfaces: Vec<super::Pattern>,
    pub strands: Vec<super::StrandKind>,
    pub ornaments: Vec<super::OrnamentKind>,
    pub lengths: Vec<super::NecklaceLength>,
    pub thicknesses: Vec<super::Thickness>,
    pub chain_links: Vec<super::Link>,
    pub torc_ends: Vec<super::TorcEnd>,
    /// Whether it takes limits (sizes and weights, which aren't a list).
    pub limits: bool,
}

/// What each option can be for a new item of this kind and quality, given the other
/// options asked for in `request` (the option's own value there is ignored): a style
/// narrows the constructions, a construction the materials, quality the finishes. The
/// same rules and tables the rolls use. For armour and footwear, each value listed is
/// one a roll asked for it makes from one of a fixed seed or two, so it can be made,
/// though a different seed may still refuse a rare combination.
pub fn choices(kind: ItemKind, quality: Quality, request: &RollRequest) -> Choices {
    let mut choices = match kind {
        _ if let Some(piece) = Piece::of(kind) => armour_choices(kind, piece, quality, request),
        ItemKind::Gem => gem_choices(quality, request),
        ItemKind::Ring => ring_choices(quality, request),
        ItemKind::Necklace => necklace_choices(quality, request),
        ItemKind::Bottle => bottle_choices(request),
        // Any size and wood; empty, or full of a water or an oil.
        ItemKind::Cask => Choices {
            cask_sizes: crate::cask::CaskSize::ALL.to_vec(),
            materials: {
                let mut woods = crate::cask::WOODS.to_vec();
                woods.sort();
                woods
            },
            liquids: (crate::potion::LiquidKind::all().into_iter())
                .filter(|liquid| *liquid != crate::potion::LiquidKind::Potion)
                .collect(),
            ..Choices::default()
        },
        // Any tree's wood.
        ItemKind::Log | ItemKind::Kindling => Choices {
            materials: crate::material::WOODS
                .iter()
                .map(|wood| wood.material)
                .collect(),
            ..Choices::default()
        },
        // Stock (`shared::stock`): its metals, tannages, fibres or woods.
        _ if let Some(stock) = crate::stock::Stock::of(kind) => Choices {
            materials: stock.materials(),
            ..Choices::default()
        },
        // A work piece (`craft::dev_work_piece`): a blank of any metal.
        ItemKind::WorkPiece => Choices {
            materials: crate::stock::Stock::Ingot.materials(),
            ..Choices::default()
        },
        // Any vessel; empty, or full of a water or an oil; of what the vessel
        // asked for (or any) may be made of.
        ItemKind::Vessel => Choices {
            vessels: crate::vessel::VesselKind::ALL.to_vec(),
            materials: crate::ware::vessel_materials(request.vessel),
            liquids: (crate::potion::LiquidKind::all().into_iter())
                .filter(|liquid| *liquid != crate::potion::LiquidKind::Potion)
                .collect(),
            ..Choices::default()
        },
        // A ware's materials (`shared::ware`).
        _ if kind.usual_material().is_some() => Choices {
            materials: crate::ware::materials_in(kind.ware_categories()),
            ..Choices::default()
        },
        ItemKind::Ointment | ItemKind::Paste | ItemKind::Powder => Choices {
            effects: (1..=crate::potion::MOST_EFFECTS).collect(),
            ..Choices::default()
        },
        _ if kind.blade_family().is_some() => Choices {
            materials: passing(Material::ALL, |metal| {
                blade::takes_blade_metal(quality, metal)
            }),
            ..Choices::default()
        },
        // Every make of the kind's ammunition, and its shafts' woods.
        _ if kind.is_ammo() => {
            let ammos = crate::ranged::Ammo::of_kind(kind);
            let mut materials: Vec<Material> = (ammos.iter())
                .flat_map(|&(ammo, _)| crate::ranged::shafts(ammo).iter().map(|&(wood, _)| wood))
                .collect();
            materials.sort();
            Choices {
                ammo: (ammos.iter())
                    .flat_map(|&(ammo, _)| crate::ranged::AmmoMake::every(ammo))
                    .collect(),
                materials,
                ..Choices::default()
            }
        }
        // What any of the family's heads may be made of (`shared::blunt`).
        _ if let Some(family) = kind.blunt_family() => Choices {
            materials: crate::blunt::head_materials(family),
            ..Choices::default()
        },
        // What any of the family's designs' main parts are made of.
        _ if let Some(family) = kind.ranged_family() => Choices {
            materials: crate::ranged::main_materials(family),
            ..Choices::default()
        },
        // Its kind's designs, the sizes they come in, any tree's wood.
        kind if kind.is_furniture() => furniture_choices(kind, request),
        kind if kind.is_part() => crate::part::part_choices(kind, quality, request),
        ItemKind::Trap | ItemKind::TrapTrigger => crate::trap::trap_choices(kind),
        kind if let Some(hanger) = crate::sheath::Hanger::of(kind) => sheath_choices(hanger),
        ItemKind::Shield => Choices {
            materials: crate::shield::main_materials(),
            ..Choices::default()
        },
        // Straps' and cords' leathers, then tack's.
        _ if kind.is_lace() => leathers(&crate::leatherwork::LACE_LEATHERS),
        _ if crate::tack::Tack::of(kind).is_some() => leathers(&crate::tack::TACK_LEATHERS),
        _ => Choices::default(),
    };
    choices.limits = fields(kind).contains(&Field::Limits);
    choices
}

/// Only a material, one of `leathers`.
fn leathers(leathers: &[Material]) -> Choices {
    let mut materials = leathers.to_vec();
    materials.sort();
    Choices {
        materials,
        ..Choices::default()
    }
}

/// Any liquid; effects only for a potion, or with no liquid asked for (0 an
/// empty bottle then), as `potion::bottle_to` makes them.
fn bottle_choices(request: &RollRequest) -> Choices {
    use crate::potion::{LiquidKind, MOST_EFFECTS};
    let effects = match request.liquid {
        None => (0..=MOST_EFFECTS).collect(),
        Some(LiquidKind::Potion) => (1..=MOST_EFFECTS).collect(),
        Some(_) => Vec::new(),
    };
    Choices {
        liquids: LiquidKind::all(),
        effects,
        materials: crate::ware::materials_in(&[Category::Glass, Category::Ceramic]),
        ..Choices::default()
    }
}

fn gem_choices(quality: Quality, request: &RollRequest) -> Choices {
    let ask = GemAsk::of(request);
    Choices {
        gem_materials: passing(Material::GEMS, |material| {
            let ask = GemAsk {
                material: Some(material),
                ..ask
            };
            ask.check(quality, true).is_ok()
        }),
        gem_cuts: passing(Cut::ALL, |cut| {
            let ask = GemAsk {
                cut: Some(cut),
                ..ask
            };
            ask.check(quality, true).is_ok()
        }),
        ..Choices::default()
    }
}

/// The values that pass, in order.
pub(super) fn passing<T: Copy>(
    values: impl IntoIterator<Item = T>,
    ok: impl Fn(T) -> bool,
) -> Vec<T> {
    values.into_iter().filter(|&value| ok(value)).collect()
}

//! Which options of a `RollRequest` each kind of item takes (`fields`).

use super::Field;
use crate::clothing::ClothingPiece;
use crate::footwear::FootwearPiece;
use crate::item::ItemKind;
use crate::underclothes::UnderPiece;

/// The options a kind of item takes; none for kinds without a form.
pub fn fields(kind: ItemKind) -> &'static [Field] {
    use Field::*;
    // Footwear's own options too (leatherwork plan PR 4).
    if FootwearPiece::of(kind).is_some() {
        return &[
            Material, Dye, Build, Height, Toe, Heel, Fastening, Decoration,
        ];
    }
    if ClothingPiece::of(kind).is_some() || UnderPiece::of(kind).is_some() {
        return &[Material, Dye, Tailored, Sewn];
    }
    if kind.blade_family().is_some() || kind.blunt_family().is_some() {
        return &[Material, Limits];
    }
    if kind.ranged_family().is_some() || kind == ItemKind::Shield {
        return &[Material];
    }
    // Ammunition's make, and the wood of a shaft if it has one.
    if let Some(&(ammo, _)) = crate::ranged::Ammo::of_kind(kind).first() {
        return match ammo.has_shaft() {
            true => &[Ammo, Material],
            false => &[Ammo],
        };
    }
    if kind.is_furniture() {
        return &[Furniture, FurnitureSize, Material];
    }
    match kind {
        ItemKind::Rivets | ItemKind::CrossbowProd => &[Material],
        _ if kind.is_hanger() || kind.is_lace() => &[Material],
        // Tack's leather (`shared::tack`).
        ItemKind::PetCollar | ItemKind::PackBelt | ItemKind::Saddle => &[Material],
        ItemKind::CaskHoops => &[CaskSize, Material],
        ItemKind::WeaponHead => &[Part, Material, Limits],
        _ if kind.is_part() => &[Part, Material],
        ItemKind::Trap | ItemKind::TrapTrigger => &[Trap],
        ItemKind::Gem => &[GemMaterial, GemCut],
        ItemKind::Bottle => &[Liquid, Effects, Material],
        // Wares' material (`shared::ware`).
        _ if kind.usual_material().is_some() => &[Material],
        ItemKind::Ointment | ItemKind::Paste | ItemKind::Powder => &[Effects],
        ItemKind::Cask => &[CaskSize, Material, Liquid],
        ItemKind::Log | ItemKind::Kindling => &[Material],
        ItemKind::Ingot
        | ItemKind::Leather
        | ItemKind::Cloth
        | ItemKind::Thread
        | ItemKind::Plank
        | ItemKind::Fibre
        | ItemKind::Abrasive
        | ItemKind::Glass
        | ItemKind::Clay
        | ItemKind::DragonScales
        | ItemKind::WorkPiece => &[Material],
        ItemKind::Vessel => &[Vessel, Liquid, Material],
        // Their own options too (jewellery plan PR 2).
        ItemKind::Ring => &[
            Material,
            Settings,
            GemMaterial,
            GemCut,
            Profile,
            BandWidth,
            Surface,
        ],
        ItemKind::Necklace => &[
            Material,
            Settings,
            GemMaterial,
            GemCut,
            Strand,
            Ornament,
            Length,
            Thickness,
            ChainLink,
            TorcEnds,
        ],
        // Their cloth is a material, and shoulders' finish is leather's own.
        ItemKind::Gauntlets
        | ItemKind::DemiGauntlets
        | ItemKind::PaddedGloves
        | ItemKind::ShoulderArmour => &[Style, Construction, Material],
        // A torso piece's own parts too (smithing plan PR 9), a set's its
        // torso's.
        ItemKind::TorsoArmour
        | ItemKind::ArmourCoat
        | ItemKind::Corslet
        | ItemKind::HalfArmour
        | ItemKind::FullArmour => &[
            Style,
            Construction,
            Material,
            Finish,
            Dye,
            Links,
            Weave,
            Rings,
            Sleeves,
            ScaleShape,
            PlateSize,
        ],
        _ if super::armour::is_armour(kind) => &[Style, Construction, Material, Finish, Dye],
        _ => &[],
    }
}

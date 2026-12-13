//! Which options a `RollRequest` asks for, and taking one away.

use super::request::{Field, RollRequest};
use crate::item::ItemKind;

impl RollRequest {
    /// The options it asks for.
    pub fn asked(&self) -> Vec<Field> {
        let asked = [
            (Field::Style, self.style.is_some()),
            (Field::Construction, self.construction.is_some()),
            (Field::Material, self.material.is_some()),
            (Field::Finish, self.finish.is_some()),
            (Field::Dye, self.dye.is_some()),
            (Field::GemMaterial, self.gem_material.is_some()),
            (Field::GemCut, self.gem_cut.is_some()),
            (Field::Settings, self.settings.is_some()),
            (Field::Limits, self.limits.is_some()),
            (Field::Liquid, self.liquid.is_some()),
            (Field::Effects, self.effects.is_some()),
            (Field::CaskSize, self.cask_size.is_some()),
            (Field::Vessel, self.vessel.is_some()),
            (Field::Ammo, self.ammo.is_some()),
            (Field::Furniture, self.furniture.is_some()),
            (Field::FurnitureSize, self.furniture_size.is_some()),
            (Field::Part, self.part.is_some()),
            (Field::Trap, self.trap.is_some()),
            (Field::Links, self.links.is_some()),
            (Field::Weave, self.weave.is_some()),
            (Field::Rings, self.rings.is_some()),
            (Field::Sleeves, self.sleeves.is_some()),
            (Field::ScaleShape, self.scale_shape.is_some()),
            (Field::PlateSize, self.plate_size.is_some()),
            (Field::Build, self.build.is_some()),
            (Field::Height, self.height.is_some()),
            (Field::Toe, self.toe.is_some()),
            (Field::Heel, self.heel.is_some()),
            (Field::Fastening, self.fastening.is_some()),
            (Field::Decoration, self.decoration.is_some()),
            (Field::Profile, self.profile.is_some()),
            (Field::BandWidth, self.band_width.is_some()),
            (Field::Surface, self.surface.is_some()),
            (Field::Strand, self.strand.is_some()),
            (Field::Ornament, self.ornament.is_some()),
            (Field::Length, self.length.is_some()),
            (Field::Thickness, self.thickness.is_some()),
            (Field::ChainLink, self.chain_link.is_some()),
            (Field::TorcEnds, self.torc_ends.is_some()),
            (Field::Tailored, self.tailored.is_some()),
            (Field::Sewn, self.sewn.is_some()),
        ];
        asked
            .into_iter()
            .filter_map(|(field, asked)| asked.then_some(field))
            .collect()
    }

    /// The same, with one option rolled as usual again.
    pub fn without(mut self, field: Field) -> Self {
        match field {
            Field::Style => self.style = None,
            Field::Construction => self.construction = None,
            Field::Material => self.material = None,
            Field::Finish => self.finish = None,
            Field::Dye => self.dye = None,
            Field::GemMaterial => self.gem_material = None,
            Field::GemCut => self.gem_cut = None,
            Field::Settings => self.settings = None,
            Field::Limits => self.limits = None,
            Field::Liquid => self.liquid = None,
            Field::Effects => self.effects = None,
            Field::CaskSize => self.cask_size = None,
            Field::Vessel => self.vessel = None,
            Field::Ammo => self.ammo = None,
            Field::Furniture => self.furniture = None,
            Field::FurnitureSize => self.furniture_size = None,
            Field::Part => self.part = None,
            Field::Trap => self.trap = None,
            Field::Links => self.links = None,
            Field::Weave => self.weave = None,
            Field::Rings => self.rings = None,
            Field::Sleeves => self.sleeves = None,
            Field::ScaleShape => self.scale_shape = None,
            Field::PlateSize => self.plate_size = None,
            Field::Build => self.build = None,
            Field::Height => self.height = None,
            Field::Toe => self.toe = None,
            Field::Heel => self.heel = None,
            Field::Fastening => self.fastening = None,
            Field::Decoration => self.decoration = None,
            Field::Profile => self.profile = None,
            Field::BandWidth => self.band_width = None,
            Field::Surface => self.surface = None,
            Field::Strand => self.strand = None,
            Field::Ornament => self.ornament = None,
            Field::Length => self.length = None,
            Field::Thickness => self.thickness = None,
            Field::ChainLink => self.chain_link = None,
            Field::TorcEnds => self.torc_ends = None,
            Field::Tailored => self.tailored = None,
            Field::Sewn => self.sewn = None,
        }
        self
    }

    /// The first option asked for that this kind doesn't take.
    pub(super) fn not_for(&self, kind: ItemKind) -> Option<Field> {
        let takes = super::fields(kind);
        self.asked()
            .into_iter()
            .find(|field| !takes.contains(field))
    }
}

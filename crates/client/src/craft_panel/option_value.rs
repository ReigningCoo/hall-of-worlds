//! The options of an item's form (`RollRequest`), as dropdowns offer them:
//! the values each can take (from `item_form::choices`), their words, and
//! reading them in a request (setting them is `option_asking.rs`). A
//! draft's writer (`draft_writer.rs`) and the debug menu's Give Item both use
//! them.

use shared::armour::torso::{Links, PlateSize, Rings, ScaleShape, Weave};
use shared::armour::{Construction, Dye, Finish, Style};
use shared::cask::CaskSize;
use shared::furniture::{Furniture, design_name};
use shared::item_form::{Choices, Cut, Field, RollRequest};
use shared::material::Material;
use shared::part::PartDesign;
use shared::potion::LiquidKind;
use shared::ranged::AmmoMake;
use shared::trap::TrapPiece;
use shared::vessel::VesselKind;

use super::footwear_value::{self, FootwearValue};
use super::jewel_value::{self, JewelValue};

/// Every option, in the order the panel shows them.
pub const FIELDS: [Field; 39] = [
    Field::Trap,
    Field::Part,
    Field::Furniture,
    Field::FurnitureSize,
    Field::Ammo,
    Field::CaskSize,
    Field::Vessel,
    Field::Style,
    Field::Construction,
    Field::Material,
    Field::Finish,
    Field::Dye,
    Field::Build,
    Field::Height,
    Field::Toe,
    Field::Heel,
    Field::Fastening,
    Field::Decoration,
    Field::Profile,
    Field::BandWidth,
    Field::Surface,
    Field::Strand,
    Field::Ornament,
    Field::Length,
    Field::Thickness,
    Field::ChainLink,
    Field::TorcEnds,
    Field::Links,
    Field::Weave,
    Field::Rings,
    Field::Sleeves,
    Field::ScaleShape,
    Field::PlateSize,
    Field::Settings,
    Field::GemMaterial,
    Field::GemCut,
    Field::Limits,
    Field::Liquid,
    Field::Effects,
];

/// The longest a blade can be asked to be at least, in cells.
const LONGEST: u8 = 8;

/// A value one of the options can take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionValue {
    Style(Style),
    Construction(Construction),
    Material(Material),
    Finish(Finish),
    Dye(Dye),
    Settings(u8),
    Gem(Material),
    Cut(Cut),
    /// A blade at least this many cells long.
    Long(u8),
    /// What a bottle holds.
    Liquid(LiquidKind),
    /// How many effects a bottle holds, 0 for an empty one.
    Effects(u8),
    CaskSize(CaskSize),
    Vessel(VesselKind),
    /// Ammunition's make.
    Ammo(AmmoMake),
    /// A furniture item's design.
    Furniture(Furniture),
    /// A furniture item's size, long side first.
    FurnitureSize((u8, u8)),
    /// A smith's part's design.
    Part(PartDesign),
    Trap(TrapPiece),
    /// Torso mail's links, weave and rings (smithing plan PR 9).
    Links(Links),
    Weave(Weave),
    Rings(Rings),
    /// A torso piece with sleeves, or without.
    Sleeves(bool),
    /// Torso scales' shape, and scales' or lamellae's size.
    ScaleShape(ScaleShape),
    PlateSize(PlateSize),
    /// Footwear's own options (leatherwork plan PR 4).
    Footwear(FootwearValue),
    /// Rings' and necklaces' own options (jewellery plan PR 4).
    Jewel(JewelValue),
}

/// A field's dropdown's name in a form.
pub fn ui_name(field: Field) -> &'static str {
    match field {
        Field::Style => "style",
        Field::Construction => "construction",
        Field::Material => "material",
        Field::Finish => "finish",
        Field::Dye => "dye",
        Field::Settings => "settings",
        Field::GemMaterial => "gem_material",
        Field::GemCut => "gem_cut",
        Field::Limits => "limits",
        Field::Liquid => "liquid",
        Field::Effects => "effects",
        Field::CaskSize => "cask_size",
        Field::Vessel => "vessel",
        Field::Ammo => "ammo",
        Field::Furniture => "furniture",
        Field::FurnitureSize => "furniture_size",
        Field::Part => "part",
        Field::Trap => "trap",
        Field::Links => "links",
        Field::Weave => "weave",
        Field::Rings => "rings",
        Field::Sleeves => "sleeves",
        Field::ScaleShape => "scale_shape",
        Field::PlateSize => "plate_size",
        field => jewel_value::ui_name(field).unwrap_or_else(|| footwear_value::ui_name(field)),
    }
}

/// What the dropdown says when nothing is asked for.
pub fn any(field: Field) -> &'static str {
    match field {
        Field::Style => "Any style",
        Field::Construction => "Any construction",
        Field::Material => "Any material",
        Field::Finish => "Any finish",
        Field::Dye => "Any colour",
        Field::Settings => "Any settings",
        Field::GemMaterial => "Any gem",
        Field::GemCut => "Any cut",
        Field::Limits => "Any length",
        Field::Liquid => "Empty or potion",
        Field::Effects => "Empty",
        Field::CaskSize => "Any size",
        Field::Vessel => "Any vessel",
        Field::Ammo => "Any make",
        Field::Furniture => "Any design",
        Field::FurnitureSize => "Any size",
        Field::Part => "Any design",
        Field::Trap => "Any trap",
        Field::Links => "Any links",
        Field::Weave => "Any weave",
        Field::Rings => "Any rings",
        Field::Sleeves => "Sleeves or not",
        Field::ScaleShape => "Any scales",
        Field::PlateSize => "Any plate size",
        field => jewel_value::any(field).unwrap_or_else(|| footwear_value::any(field)),
    }
}

/// The values this option can take, as `choices` found them.
pub fn values(field: Field, choices: &Choices) -> Vec<OptionValue> {
    use OptionValue as V;
    match field {
        Field::Style => choices.styles.iter().map(|&v| V::Style(v)).collect(),
        Field::Construction => choices
            .constructions
            .iter()
            .map(|&v| V::Construction(v))
            .collect(),
        Field::Material => choices.materials.iter().map(|&v| V::Material(v)).collect(),
        Field::Finish => choices.finishes.iter().map(|&v| V::Finish(v)).collect(),
        Field::Dye => choices.dyes.iter().map(|&v| V::Dye(v)).collect(),
        Field::Settings => choices.settings.iter().map(|&v| V::Settings(v)).collect(),
        Field::GemMaterial => choices.gem_materials.iter().map(|&v| V::Gem(v)).collect(),
        Field::GemCut => choices.gem_cuts.iter().map(|&v| V::Cut(v)).collect(),
        Field::Limits if choices.limits => (1..=LONGEST).map(V::Long).collect(),
        Field::Limits => Vec::new(),
        Field::Liquid => choices.liquids.iter().map(|&v| V::Liquid(v)).collect(),
        // Not asking is already an empty bottle: the dropdown's first entry.
        Field::Effects => (choices.effects.iter().filter(|&&v| v > 0))
            .map(|&v| V::Effects(v))
            .collect(),
        Field::CaskSize => choices.cask_sizes.iter().map(|&v| V::CaskSize(v)).collect(),
        Field::Vessel => choices.vessels.iter().map(|&v| V::Vessel(v)).collect(),
        Field::Ammo => choices.ammo.iter().map(|&v| V::Ammo(v)).collect(),
        Field::Furniture => choices.furniture.iter().map(|&v| V::Furniture(v)).collect(),
        Field::FurnitureSize => (choices.furniture_sizes.iter())
            .map(|&v| V::FurnitureSize(v))
            .collect(),
        Field::Part => choices.parts.iter().map(|&v| V::Part(v)).collect(),
        Field::Trap => choices.traps.iter().map(|&v| V::Trap(v)).collect(),
        Field::Links => choices.links.iter().map(|&v| V::Links(v)).collect(),
        Field::Weave => choices.weaves.iter().map(|&v| V::Weave(v)).collect(),
        Field::Rings => choices.rings.iter().map(|&v| V::Rings(v)).collect(),
        Field::Sleeves => choices.sleeves.iter().map(|&v| V::Sleeves(v)).collect(),
        Field::ScaleShape => (choices.scale_shapes.iter())
            .map(|&v| V::ScaleShape(v))
            .collect(),
        Field::PlateSize => (choices.plate_sizes.iter())
            .map(|&v| V::PlateSize(v))
            .collect(),
        field => match jewel_value::values(field, choices) {
            Some(jewels) => jewels.into_iter().map(V::Jewel).collect(),
            None => (footwear_value::values(field, choices).into_iter())
                .map(V::Footwear)
                .collect(),
        },
    }
}

/// How a value reads in its dropdown.
pub fn words(value: OptionValue) -> String {
    match value {
        OptionValue::Style(style) => style.name().to_owned(),
        OptionValue::Construction(construction) => format!("{construction:?}"),
        OptionValue::Material(material) | OptionValue::Gem(material) => material.name().to_owned(),
        OptionValue::Finish(Finish::Painted(dye)) => format!("Painted {}", dye.name()),
        OptionValue::Finish(Finish::Lacquered(dye)) => format!("Lacquered {}", dye.name()),
        OptionValue::Finish(finish) => format!("{finish:?}"),
        OptionValue::Dye(dye) => dye.name().to_owned(),
        OptionValue::Settings(1) => "1 setting".to_owned(),
        OptionValue::Settings(count) => format!("{count} settings"),
        OptionValue::Cut(cut) => cut.name().to_owned(),
        OptionValue::Long(cells) => format!("{cells}+ cells long"),
        OptionValue::Liquid(liquid) => liquid.name().to_owned(),
        OptionValue::Effects(1) => "Potion, 1 effect".to_owned(),
        OptionValue::Effects(count) => format!("Potion, {count} effects"),
        OptionValue::CaskSize(size) => format!("{} ({} L)", size.name(), size.litres()),
        OptionValue::Vessel(vessel) => format!("{} ({} ml)", vessel.name(), vessel.most_ml()),
        OptionValue::Ammo(make) => make.name(),
        OptionValue::Furniture(furniture) => design_name(furniture),
        OptionValue::FurnitureSize((long, short)) => format!("{long} × {short}"),
        OptionValue::Part(design) => design.name().to_string(),
        OptionValue::Trap(piece) => piece.name().to_string(),
        OptionValue::Links(Links::Butted) => "Butted links".to_owned(),
        OptionValue::Links(Links::Riveted) => "Riveted links".to_owned(),
        OptionValue::Links(Links::RivetedSolid) => "Riveted and solid links".to_owned(),
        OptionValue::Links(Links::Welded) => "Welded links".to_owned(),
        OptionValue::Weave(Weave::FourInOne) => "4-in-1 weave".to_owned(),
        OptionValue::Weave(Weave::SixInOne) => "6-in-1 weave".to_owned(),
        OptionValue::Weave(Weave::Japanese) => "Japanese weave".to_owned(),
        OptionValue::Rings(rings) => format!("{rings:?} rings ({} mm)", rings.outside()),
        OptionValue::Sleeves(true) => "With sleeves".to_owned(),
        OptionValue::Sleeves(false) => "Sleeveless".to_owned(),
        OptionValue::ScaleShape(shape) => format!("{shape:?} scales"),
        OptionValue::PlateSize(size) => format!("{size:?} plates"),
        OptionValue::Footwear(value) => footwear_value::words(value),
        OptionValue::Jewel(value) => jewel_value::words(value),
    }
}

/// What a request asks of this option.
pub fn asked(request: &RollRequest, field: Field) -> Option<OptionValue> {
    use OptionValue as V;
    match field {
        Field::Style => request.style.map(V::Style),
        Field::Construction => request.construction.map(V::Construction),
        Field::Material => request.material.map(V::Material),
        Field::Finish => request.finish.map(V::Finish),
        Field::Dye => request.dye.map(V::Dye),
        Field::Settings => request.settings.map(V::Settings),
        Field::GemMaterial => request.gem_material.map(V::Gem),
        Field::GemCut => request.gem_cut.map(V::Cut),
        Field::Limits => request
            .limits
            .and_then(|limits| limits.at_least_long.map(V::Long)),
        Field::Liquid => request.liquid.map(V::Liquid),
        Field::Effects => request.effects.filter(|&v| v > 0).map(V::Effects),
        Field::CaskSize => request.cask_size.map(V::CaskSize),
        Field::Vessel => request.vessel.map(V::Vessel),
        Field::Ammo => request.ammo.map(V::Ammo),
        Field::Furniture => request.furniture.map(V::Furniture),
        Field::FurnitureSize => request.furniture_size.map(V::FurnitureSize),
        Field::Part => request.part.map(V::Part),
        Field::Trap => request.trap.map(V::Trap),
        Field::Links => request.links.map(V::Links),
        Field::Weave => request.weave.map(V::Weave),
        Field::Rings => request.rings.map(V::Rings),
        Field::Sleeves => request.sleeves.map(V::Sleeves),
        Field::ScaleShape => request.scale_shape.map(V::ScaleShape),
        Field::PlateSize => request.plate_size.map(V::PlateSize),
        field if jewel_value::ui_name(field).is_some() => {
            jewel_value::asked(request, field).map(V::Jewel)
        }
        field => footwear_value::asked(request, field).map(V::Footwear),
    }
}

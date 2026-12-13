//! Setting an option's value in a request (`option_value.rs` reads them).

use shared::item_form::{Limits, RollRequest};

use super::option_value::OptionValue;

/// The request asking for this value of its option.
pub fn asking(request: RollRequest, value: OptionValue) -> RollRequest {
    match value {
        OptionValue::Style(style) => RollRequest {
            style: Some(style),
            ..request
        },
        OptionValue::Construction(c) => RollRequest {
            construction: Some(c),
            ..request
        },
        OptionValue::Material(m) => RollRequest {
            material: Some(m),
            ..request
        },
        OptionValue::Finish(finish) => RollRequest {
            finish: Some(finish),
            ..request
        },
        OptionValue::Dye(dye) => RollRequest {
            dye: Some(dye),
            ..request
        },
        OptionValue::Settings(count) => RollRequest {
            settings: Some(count),
            ..request
        },
        OptionValue::Gem(m) => RollRequest {
            gem_material: Some(m),
            ..request
        },
        OptionValue::Cut(cut) => RollRequest {
            gem_cut: Some(cut),
            ..request
        },
        OptionValue::Liquid(liquid) => RollRequest {
            liquid: Some(liquid),
            ..request
        },
        OptionValue::Effects(count) => RollRequest {
            effects: Some(count),
            ..request
        },
        OptionValue::CaskSize(size) => RollRequest {
            cask_size: Some(size),
            ..request
        },
        OptionValue::Vessel(vessel) => RollRequest {
            vessel: Some(vessel),
            ..request
        },
        OptionValue::Ammo(make) => RollRequest {
            ammo: Some(make),
            ..request
        },
        OptionValue::Furniture(furniture) => RollRequest {
            furniture: Some(furniture),
            ..request
        },
        OptionValue::Part(design) => RollRequest {
            part: Some(design),
            ..request
        },
        OptionValue::Trap(piece) => RollRequest {
            trap: Some(piece),
            ..request
        },
        OptionValue::FurnitureSize(size) => RollRequest {
            furniture_size: Some(size),
            ..request
        },
        OptionValue::Links(links) => RollRequest {
            links: Some(links),
            ..request
        },
        OptionValue::Weave(weave) => RollRequest {
            weave: Some(weave),
            ..request
        },
        OptionValue::Rings(rings) => RollRequest {
            rings: Some(rings),
            ..request
        },
        OptionValue::Sleeves(sleeves) => RollRequest {
            sleeves: Some(sleeves),
            ..request
        },
        OptionValue::ScaleShape(shape) => RollRequest {
            scale_shape: Some(shape),
            ..request
        },
        OptionValue::PlateSize(size) => RollRequest {
            plate_size: Some(size),
            ..request
        },
        OptionValue::Footwear(value) => super::footwear_value::asking(request, value),
        OptionValue::Jewel(value) => super::jewel_value::asking(request, value),
        OptionValue::Long(cells) => {
            let limits = Limits {
                at_least_long: Some(cells),
                ..Limits::NONE
            };
            RollRequest {
                limits: Some(limits),
                ..request
            }
        }
    }
}

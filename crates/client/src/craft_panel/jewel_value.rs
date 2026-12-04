//! Rings' and necklaces' own options as dropdowns offer them (jewellery plan
//! PR 4): a ring's profile, band width and surface; a necklace's strand,
//! ornament, length, chain thickness, links and torc ends; each one
//! `OptionValue::Jewel` (`option_value.rs`).

use shared::item_form::{
    BandWidth, Choices, Field, Link, NecklaceLength, OrnamentKind, Pattern, Profile, RollRequest,
    StrandKind, Thickness, TorcEnd,
};

/// One jewellery option's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JewelValue {
    Profile(Profile),
    BandWidth(BandWidth),
    Surface(Pattern),
    Strand(StrandKind),
    Ornament(OrnamentKind),
    Length(NecklaceLength),
    Thickness(Thickness),
    ChainLink(Link),
    TorcEnds(TorcEnd),
}

/// A jewellery field's dropdown's name in a form; `None` for any other.
pub fn ui_name(field: Field) -> Option<&'static str> {
    Some(match field {
        Field::Profile => "profile",
        Field::BandWidth => "band_width",
        Field::Surface => "surface",
        Field::Strand => "strand",
        Field::Ornament => "ornament",
        Field::Length => "length",
        Field::Thickness => "thickness",
        Field::ChainLink => "chain_link",
        Field::TorcEnds => "torc_ends",
        _ => return None,
    })
}

/// What its dropdown says when nothing is asked for.
pub fn any(field: Field) -> Option<&'static str> {
    Some(match field {
        Field::Profile => "Any profile",
        Field::BandWidth => "Any width",
        Field::Surface => "Any surface",
        Field::Strand => "Any strand",
        Field::Ornament => "Any ornament",
        Field::Length => "Any length",
        Field::Thickness => "Any thickness",
        Field::ChainLink => "Any links",
        Field::TorcEnds => "Any torc ends",
        _ => return None,
    })
}

/// The values a jewellery option can take, as `choices` found them; `None`
/// for any other field.
pub fn values(field: Field, choices: &Choices) -> Option<Vec<JewelValue>> {
    use JewelValue as V;
    fn all<T: Copy>(list: &[T], wrap: fn(T) -> JewelValue) -> Vec<JewelValue> {
        list.iter().map(|&v| wrap(v)).collect()
    }
    Some(match field {
        Field::Profile => all(&choices.profiles, V::Profile),
        Field::BandWidth => all(&choices.band_widths, V::BandWidth),
        Field::Surface => all(&choices.surfaces, V::Surface),
        Field::Strand => all(&choices.strands, V::Strand),
        Field::Ornament => all(&choices.ornaments, V::Ornament),
        Field::Length => all(&choices.lengths, V::Length),
        Field::Thickness => all(&choices.thicknesses, V::Thickness),
        Field::ChainLink => all(&choices.chain_links, V::ChainLink),
        Field::TorcEnds => all(&choices.torc_ends, V::TorcEnds),
        _ => return None,
    })
}

/// How a value reads in its dropdown.
pub fn words(value: JewelValue) -> String {
    match value {
        JewelValue::Profile(profile) => format!("{profile:?} profile"),
        JewelValue::BandWidth(width) => format!("{width:?} band"),
        JewelValue::Surface(surface) => format!("{surface:?}"),
        JewelValue::Strand(StrandKind::Cord) => "On a cord".to_owned(),
        JewelValue::Strand(strand) => format!("{strand:?}"),
        JewelValue::Ornament(OrnamentKind::None) => "No ornament".to_owned(),
        JewelValue::Ornament(ornament) => format!("{ornament:?}"),
        JewelValue::Length(length) => format!("{length:?} length"),
        JewelValue::Thickness(thickness) => format!("{thickness:?} chain"),
        JewelValue::ChainLink(link) => format!("{link:?} links"),
        JewelValue::TorcEnds(TorcEnd::Beast) => "Beast-head ends".to_owned(),
        JewelValue::TorcEnds(end) => format!("{end:?} ends"),
    }
}

/// What a request asks of a jewellery option; `None` too for any other.
pub fn asked(request: &RollRequest, field: Field) -> Option<JewelValue> {
    use JewelValue as V;
    match field {
        Field::Profile => request.profile.map(V::Profile),
        Field::BandWidth => request.band_width.map(V::BandWidth),
        Field::Surface => request.surface.map(V::Surface),
        Field::Strand => request.strand.map(V::Strand),
        Field::Ornament => request.ornament.map(V::Ornament),
        Field::Length => request.length.map(V::Length),
        Field::Thickness => request.thickness.map(V::Thickness),
        Field::ChainLink => request.chain_link.map(V::ChainLink),
        Field::TorcEnds => request.torc_ends.map(V::TorcEnds),
        _ => None,
    }
}

/// `request` asking for `value`.
pub fn asking(mut request: RollRequest, value: JewelValue) -> RollRequest {
    match value {
        JewelValue::Profile(v) => request.profile = Some(v),
        JewelValue::BandWidth(v) => request.band_width = Some(v),
        JewelValue::Surface(v) => request.surface = Some(v),
        JewelValue::Strand(v) => request.strand = Some(v),
        JewelValue::Ornament(v) => request.ornament = Some(v),
        JewelValue::Length(v) => request.length = Some(v),
        JewelValue::Thickness(v) => request.thickness = Some(v),
        JewelValue::ChainLink(v) => request.chain_link = Some(v),
        JewelValue::TorcEnds(v) => request.torc_ends = Some(v),
    }
    request
}

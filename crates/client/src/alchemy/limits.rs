//! What each apparatus's boxes take and how many (crafting panels plan
//! PR 4): a Mortar herbs (or fungi used like them, or dyestuffs), one of
//! each, up to `MOST_HERBS`, and one oil, pure alcohol or water; a Retort water, oil, a drink
//! or pure alcohol, 100 ml a box up to `RETORT_UNITS`, and one solid; an
//! Alembic one drink or pure alcohol; a Filter one Powder; a Cupel and a
//! Pelican nothing. Each refusal says why, for the box's tip.

use shared::alchemy::{Apparatus, RETORT_UNITS, Solid};
use shared::dyestuff::Dyeing;
use shared::id::Id;
use shared::item::Inventory;
use shared::potion::Liquid;

use super::bench::{Kind, Station};
use super::spaces::MOST_HERBS;
use crate::craft_panel::Refusal;

/// What the carried stack `id` counts as in a box of `apparatus`, or why it
/// can't go in one.
pub(super) fn kind_in(apparatus: Apparatus, carried: &Inventory, id: Id) -> Result<Kind, Refusal> {
    let stack = carried.find(id).ok_or("Not carried")?;
    let top = stack.top();
    let liquid = top.bottle().and_then(|b| b.liquid.as_ref());
    let kind = match apparatus {
        Apparatus::Mortar if carried.herb_stacks().iter().any(|h| h.stack == id) => Kind::Herb,
        // A dyestuff, or a plant that dyes and isn't a herb (tailoring plan PR 2).
        Apparatus::Mortar if Dyeing::of(top).is_some() => Kind::Herb,
        Apparatus::Mortar
            if matches!(
                liquid,
                Some(Liquid::Oil(_) | Liquid::Alcohol | Liquid::Water(_))
            ) =>
        {
            Kind::Solvent
        }
        Apparatus::Retort if Solid::of_item(top).is_some() => Kind::Solid,
        Apparatus::Retort
            if matches!(
                liquid,
                Some(Liquid::Water(_) | Liquid::Oil(_) | Liquid::Drink(_) | Liquid::Alcohol)
            ) =>
        {
            Kind::Liquid
        }
        Apparatus::Alembic if liquid.is_some_and(|it| it.alcohol_strength() > 0) => Kind::Alcohol,
        Apparatus::Filter if top.powder().is_some() => Kind::Powder,
        _ => return Err(takes_words(apparatus)),
    };
    Ok(kind)
}

/// Whether a step's boxes keep to its limits, or the first broken.
pub(super) fn station_ok(station: &Station) -> Result<(), Refusal> {
    let inputs = &station.inputs;
    let count = |kind: Kind| inputs.of(kind).count();
    let herbs = station.all(Kind::Herb);
    let twice = (herbs.iter().enumerate()).any(|(at, id)| herbs[..at].contains(id));
    let broken = [
        (
            count(Kind::Herb) > MOST_HERBS,
            "A Mortar takes at most 8 herbs",
        ),
        (twice, "That herb is in this Mortar already"),
        (
            count(Kind::Solvent) > 1,
            "A Mortar takes one oil, pure alcohol or water",
        ),
        (
            count(Kind::Liquid) > RETORT_UNITS,
            "A Retort takes at most 500 ml of liquid",
        ),
        (count(Kind::Solid) > 1, "A Retort takes one solid"),
        (
            count(Kind::Alcohol) > 1,
            "An Alembic takes one drink or pure alcohol",
        ),
        (count(Kind::Powder) > 1, "A Filter takes one Powder"),
    ];
    match broken.into_iter().find(|(broken, _)| *broken) {
        Some((_, why)) => Err(why),
        None => Ok(()),
    }
}

/// Whether a step has room for one more input of any kind it takes.
pub(super) fn has_room(station: &Station) -> bool {
    let count = |kind: Kind| station.inputs.of(kind).count();
    match station.apparatus {
        Apparatus::Mortar => count(Kind::Herb) < MOST_HERBS || count(Kind::Solvent) < 1,
        Apparatus::Retort => count(Kind::Liquid) < RETORT_UNITS || count(Kind::Solid) < 1,
        Apparatus::Alembic => count(Kind::Alcohol) < 1,
        Apparatus::Filter => count(Kind::Powder) < 1,
        Apparatus::Cupel | Apparatus::Pelican => false,
    }
}

/// What an apparatus's boxes take, refusing anything else.
fn takes_words(apparatus: Apparatus) -> Refusal {
    match apparatus {
        Apparatus::Mortar => {
            "A Mortar takes herbs, fungi used like them or dyestuffs, and an oil, pure alcohol or water"
        }
        Apparatus::Retort => "A Retort takes water, oil, a drink or pure alcohol, and a solid",
        Apparatus::Alembic => "An Alembic takes a drink or pure alcohol",
        Apparatus::Filter => "A Filter takes a Powder",
        Apparatus::Cupel => "A Cupel takes nothing",
        Apparatus::Pelican => "A Pelican takes nothing",
    }
}

/// A box's tip: what it takes, and how to empty or move it.
pub(super) fn tip(apparatus: Apparatus, filled: bool) -> String {
    let what = match apparatus {
        Apparatus::Mortar => {
            "Herbs, or fungi used like them, one of each kind; a bottle of oil, pure alcohol for a tincture, or none for a Paste; or dyestuffs with a bottle of water, for Dye"
        }
        Apparatus::Retort => {
            "100 ml of water, oil, a drink or pure alcohol a box; a solid: Salt leans to Body, Sulphur to Mind, Mercury to Spirit, a Carrot turns Perception into Darkvision, Alum fixes a dye, Alum Stone leaves Alum once distilled"
        }
        Apparatus::Alembic => {
            "A drink or pure alcohol, reducing what is distilled: the stronger, the more"
        }
        Apparatus::Filter => {
            "A Powder: stats in both add together, the rest are taken out; with none, Dirty Water alone comes out as Water"
        }
        Apparatus::Cupel | Apparatus::Pelican => "",
    };
    match filled {
        true => format!("{what}. Click or tap to take it out, or drag it to another box"),
        false => what.to_owned(),
    }
}

/// The source's tip.
pub(super) const SOURCE_TIP: &str =
    "A Paste, Ointment or Powder to start from, instead of a Mortar";

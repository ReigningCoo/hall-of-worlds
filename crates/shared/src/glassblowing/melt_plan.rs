//! A melt's chance and quality on the crafting rules' sums (`craft`), and
//! the glass it gives. Colour goes into the chance (owner: crystal, opaque
//! white and ruby are harder to get right) and the batch into the quality.

use super::{GLASSBLOWING, Melt, MeltChecked, Tool};
use crate::craft::sub_root;
use crate::craft::{Planned, WorkHistory, chance, least_material_quality, least_quality, moved};
use crate::glass::GlassColour;
use crate::herb::{skill_percent, skill_value};
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::material::Material;
use crate::skill::Skills;
use crate::stock::{Stock, StockForm, new_item};

/// The chance's extra halvings for a colour: lead crystal and opaque white
/// one, ruby (gold struck just so) two.
pub fn colour_halvings(colour: GlassColour) -> u32 {
    match colour {
        GlassColour::Ruby => 2,
        GlassColour::Crystal | GlassColour::OpaqueWhite => 1,
        _ => 0,
    }
}

/// What a checked melt comes to for a crafter with `skills` using a Glass
/// Pot of quality `pot`, before the server's rolls: one step, always at a
/// furnace (a bench).
pub fn plan_melt(
    melt: &Melt,
    checked: &MeltChecked,
    pot: Option<Quality>,
    skills: &Skills,
) -> Planned {
    let skill = skill_percent(skill_value(skills, GLASSBLOWING));
    let chance = chance(skill, 1, colour_halvings(checked.colour));
    let mut history = WorkHistory::default();
    if let Some(kind) = Tool::GlassPot.item() {
        history.add_step(kind, sub_root(skills, Tool::GlassPot.sub_skill()), pot);
    }
    let inputs = (melt.cullet.iter().copied())
        .chain(melt.flux)
        .chain(melt.colourant);
    let materials = moved(least_material_quality(inputs), checked.steps);
    let quality = least_quality(materials, chance, &history, true);
    Planned {
        chance,
        history,
        quality,
    }
}

/// A piece of `colour` glass of `grams` at `quality`.
pub fn glass_piece(
    colour: GlassColour,
    grams: u32,
    quality: Quality,
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    let form = StockForm {
        stock: Stock::Glass,
        material: Material::Glass,
        source: Some(colour.key().to_owned()),
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, quality, id, made_at)
}

/// The glass a melt gives at `quality` (rolled: `craft::outcome`): pieces
/// of at most what a piece of glass may weigh.
pub fn melted(
    checked: &MeltChecked,
    quality: Quality,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Vec<Item> {
    let most = Stock::Glass.most_grams();
    let mut left = checked.grams;
    let mut pieces = Vec::new();
    while left > 0 {
        let grams = left.min(most);
        pieces.push(glass_piece(
            checked.colour,
            grams,
            quality,
            new_id(),
            made_at,
        ));
        left -= grams;
    }
    pieces
}

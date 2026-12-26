//! What every dragon has over a reptile's skin (`reptiles/`), each by the body's own
//! measurements, so that any dragon can wear them: a crest of spines from the neck to
//! the tail (`crest.rs`, `Parts::crest`), keeled scales beside it (`scales.rs`), and
//! horns, with short ones at the jaw and brow (`horns.rs`, `Horns::Dragon`); and a
//! wyvern's barb (`barb.rs`, `Parts::barb`). Their colours
//! are the kind's (`shared::sheet::DragonColours`), never the model's.

use shared::body::{Horns, Layout};
use shared::sheet::DragonColours;

use super::details::shade;
use super::{Colours, Shaped, Skin, coat_colour, reptiles};

mod barb;
mod crest;
mod horns;
mod ridge;
mod scales;

/// Whether a body has anything of a dragon's on it.
pub(super) fn is_dragon(layout: &Layout) -> bool {
    layout.parts.crest > 0 || layout.parts.horns == Horns::Dragon
}

/// Its colours, or shades of its coat for one without (changing from another shape).
pub(super) fn colours(colours: &Colours, coat: [u8; 3]) -> DragonColours {
    colours.dragon.unwrap_or(DragonColours {
        hide: coat,
        belly: coat,
        bands: shade(coat, 0.5),
        wings: shade(coat, 0.7),
        crest: shade(coat, 0.55),
        horns: [[110, 96, 78], [46, 40, 36]],
        claws: [50, 43, 36],
        eyes: [206, 168, 60],
    })
}

/// All of it, over its skin.
pub(super) fn details(details: &mut Shaped, layout: &Layout, worn: &Colours, skin: &Skin) {
    let colours = colours(worn, coat_colour(layout, worn));
    let line = ridge::along(layout, skin);
    details.add_hard(scales::build(&line, skin));
    details.paint(shade(colours.hide, 0.78));
    details.add_hard(crest::build(&line, layout.parts.crest as f32));
    details.paint(colours.crest);
    barb::build(details, layout, &colours);
    if let Some(shape) = reptiles::head_shape(layout) {
        horns::build(details, layout, &shape, colours.horns);
    }
}

#[cfg(test)]
mod tests;

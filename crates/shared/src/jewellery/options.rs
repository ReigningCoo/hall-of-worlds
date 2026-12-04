//! Which jewellery step decides which option of a design (jewellery plan,
//! owner 2026-12-01: options belong to tool steps): the metal is the
//! Crucible's stock, a band's profile and width and a torc's ends the
//! Hammer's, a chain's thickness the Draw Plate's, its links the Pliers', the
//! ornament (pendant, amulet, charm) the Crucible's, settings and stations the
//! Blowpipe's. Some hang on a value or the strand (`request_for`): a band
//! hammered by the Hammer, twisted by the Pliers, engraved by the Graver; a
//! chain's length by the Pliers, a torc's by the Hammer, a cord's as asked;
//! beast heads also need the Graver. Gems are those set, not asked.

use super::{Parts, Tool};
use crate::craft::{Decides, Draft, OptionTable};
use crate::item::ItemKind;
use crate::item_form::{Field, OrnamentKind, Pattern, RollRequest, StrandKind, TorcEnd};

const fn row(tool: ItemKind, field: Field) -> Decides {
    Decides {
        tool,
        field,
        kinds: &[],
    }
}

use ItemKind as K;

/// Jewellery's option table, by each step's tool.
pub const OPTIONS: OptionTable = OptionTable(&[
    row(K::SmithsCrucible, Field::Material),
    row(K::SmithsCrucible, Field::Ornament),
    row(K::JewellersHammer, Field::Profile),
    row(K::JewellersHammer, Field::BandWidth),
    row(K::JewellersHammer, Field::TorcEnds),
    row(K::DrawPlate, Field::Thickness),
    row(K::Pliers, Field::ChainLink),
    row(K::Blowpipe, Field::Settings),
]);

/// The tool kinds `tools` stand for (the Lap none: it decides only a gem's
/// cut).
pub fn tool_kinds(tools: &[Tool]) -> Vec<ItemKind> {
    tools.iter().filter_map(|tool| tool.item()).collect()
}

/// What a design is finished as once `used` (every tool of the process and
/// its blanks') have worked it, with `gems` cut stones to set: the options
/// they decided, the strand and ornament as made (`parts`), settings for the
/// gems when the Blowpipe made them (none without), gems never asked.
pub fn request_for(draft: &Draft, parts: &Parts, used: &[Tool], gems: usize) -> RollRequest {
    let kinds = tool_kinds(used);
    let asked = draft.request;
    let mut request = OPTIONS.kept(draft.kind, asked, &kinds);
    let has = |tool: Tool| used.contains(&tool);
    request.surface = asked.surface.filter(|&surface| match surface {
        Pattern::Hammered => has(Tool::Hammer),
        Pattern::Twisted => has(Tool::Pliers),
        Pattern::Engraved => has(Tool::Graver),
        Pattern::Plain => true,
    });
    request.length = asked.length.filter(|_| match parts.strand {
        Some(StrandKind::Chain) => has(Tool::Pliers),
        Some(StrandKind::Torc) => has(Tool::Hammer),
        _ => true,
    });
    if request.torc_ends == Some(TorcEnd::Beast) && !has(Tool::Graver) {
        request.torc_ends = None;
    }
    request.strand = parts.strand;
    request.ornament = parts.ornament;
    request.settings = settings(draft, parts, has(Tool::Blowpipe), gems);
    request.gem_material = None;
    request.gem_cut = None;
    request
}

/// How many settings: none without the Blowpipe; else as asked, or one for
/// each gem (a pendant one, an amulet at least one, stations at least
/// three).
fn settings(draft: &Draft, parts: &Parts, blowpipe: bool, gems: usize) -> Option<u8> {
    if !blowpipe {
        return Some(0);
    }
    let gems = gems as u8;
    Some(match (draft.request.settings, parts.ornament) {
        (Some(asked), _) => asked,
        (None, Some(OrnamentKind::Pendant)) => 1,
        (None, Some(OrnamentKind::Amulet)) => gems.max(1),
        (None, Some(OrnamentKind::Stations)) => gems.max(3),
        (None, _) => gems,
    })
}

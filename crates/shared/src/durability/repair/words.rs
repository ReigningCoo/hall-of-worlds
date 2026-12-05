//! The progress bar's words while repairing (owner: flavour, such as
//! "Scouring the cauldron…" or "Oiling the saw…").

use super::Method;
use crate::item::{Item, ItemKind};
use crate::material::Category;

/// "Sharpening the iron longsword…", "Scouring the cauldron…".
pub fn repair_words(item: &Item, method: Method) -> String {
    let verb = match method {
        Method::Clean => cleaning(item),
        _ => method.verb(),
    };
    format!("{verb} the {}…", item.name().to_lowercase())
}

/// How a crafting tool is cleaned, by what it is.
fn cleaning(item: &Item) -> &'static str {
    use ItemKind::*;
    match item.kind {
        Cauldron | Pan | Bowl | Sieve | SlackTub | Vat | GlassPot | SmithsCrucible => "Scouring",
        Retort | Alembic | Pelican | Cupel | Filter | MortarAndPestle => "Rinsing",
        Whetstone | Grindstone => "Flattening",
        GlazeMop | Cards | Needle | Spindle | BandLoom => "Brushing out",
        _ => match crate::value::main_material(item).map(|material| material.category()) {
            Some(Category::Metal) => "Oiling",
            _ => "Wiping down",
        },
    }
}

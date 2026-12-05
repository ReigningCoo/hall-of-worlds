//! Pictures for the Glassblowing and Pottery pages (`docs/glassblowing.md`,
//! `docs/pottery.md`): the tools, glass in each colour, clay of each body,
//! a jug in each glaze and the apparatus they make, saved by
//! `cargo xtask wiki --pictures` (`pictures.rs`) in `docs/assets/glass-pottery/`.

use std::fs;
use std::path::{Path, PathBuf};

use shared::creature::CreatureKind;
use shared::glass::GlassColour;
use shared::glassblowing::glass_piece;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{ItemOrder, RollRequest, make_item};
use shared::material::Material;
use shared::pottery::Glazing;
use shared::rng::Seed;
use shared::stock::{Stock, StockForm, new_item};
use shared::vessel::VesselKind;
use shared::ware::Finish;

/// Where the pictures go, from the workspace root.
pub(super) const GLASS_POTTERY_PICTURES: &str = "docs/assets/glass-pottery";
/// Pixels per cell of a picture's longest side.
const CELL_PIXELS: u32 = 128;

/// The tools and wares pictured, by their file names.
const KINDS: &[(&str, ItemKind)] = &[
    ("glass-pot", ItemKind::GlassPot),
    ("blowing-iron", ItemKind::BlowingIron),
    ("jacks", ItemKind::Jacks),
    ("pontil", ItemKind::Pontil),
    ("wedging-wire", ItemKind::WedgingWire),
    ("turning-tool", ItemKind::TurningTool),
    ("glaze-mop", ItemKind::GlazeMop),
    ("retort", ItemKind::Retort),
    ("alembic", ItemKind::Alembic),
    ("pelican", ItemKind::Pelican),
    ("cupel", ItemKind::Cupel),
    ("crucible", ItemKind::SmithsCrucible),
];

/// The glazes pictured on a stoneware jug, by their file names.
const GLAZES: &[(&str, Glazing)] = &[
    ("lead", Glazing::Lead { green: false }),
    ("lead-green", Glazing::Lead { green: true }),
    ("tin", Glazing::Tin),
    ("ash", Glazing::Ash),
    ("salt", Glazing::Salt),
    ("celadon", Glazing::Celadon),
];

/// A file name from a name: "opaque-white".
fn file(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// A made item of `kind` as ordered, at Common.
fn made(kind: ItemKind, request: RollRequest) -> Item {
    let order = ItemOrder {
        request,
        ..ItemOrder::plain(kind, Quality::Common)
    };
    let mut new_id = shared::id::stand_ins();
    make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(1),
        Seed::new(1),
        None,
        &mut new_id,
    )
}

/// Clay of `body`, a lump of 5 kg.
fn clay(body: Material) -> Item {
    let form = StockForm {
        stock: Stock::Clay,
        material: body,
        source: None,
        weave: None,
        grams: 5_000,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::stand_in(1), None)
}

/// Every picture to save: where, its pixels and the item as JSON. Removes
/// pictures no longer made.
pub(super) fn glass_pottery_pictures(root: &Path) -> Result<Vec<(PathBuf, u32, String)>, String> {
    let folder = root.join(GLASS_POTTERY_PICTURES);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("Can't make {}: {error}", folder.display()))?;
    let mut items: Vec<(String, Item)> = Vec::new();
    for &(name, kind) in KINDS {
        items.push((name.to_owned(), made(kind, RollRequest::NONE)));
    }
    for colour in GlassColour::ALL {
        let piece = glass_piece(colour, 1_000, Quality::Common, Id::stand_in(1), None);
        items.push((format!("glass-{}", file(colour.name())), piece));
    }
    for body in shared::clay::BODIES {
        items.push((format!("clay-{}", file(body.name())), clay(body)));
    }
    let jug = RollRequest {
        vessel: Some(VesselKind::Jug),
        material: Some(Material::Stoneware),
        ..RollRequest::NONE
    };
    items.push(("jug-unglazed".to_owned(), made(ItemKind::Vessel, jug)));
    for &(name, glazing) in GLAZES {
        let mut pot = made(ItemKind::Vessel, jug);
        pot.set_finish(Finish::Glaze(glazing));
        items.push((format!("jug-{name}"), pot));
    }
    let mut pictures = Vec::new();
    for (name, item) in items {
        let shape = item.shape();
        let pixels = CELL_PIXELS * u32::from(shape.width.max(shape.height));
        let json = serde_json::to_string(&item).map_err(|error| error.to_string())?;
        pictures.push((folder.join(format!("{name}.png")), pixels, json));
    }
    for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
        if !pictures.iter().any(|(path, ..)| *path == entry.path()) {
            let _ = fs::remove_file(entry.path());
            println!(
                "==> Removed {GLASS_POTTERY_PICTURES}/{}",
                entry.file_name().to_string_lossy()
            );
        }
    }
    Ok(pictures)
}

//! Drawing the item chosen: its name and condition, the tools it needs as
//! `craft_panel`'s octagons (in the quality of the one found, or a red
//! edge when none is to hand), what it uses, the time, how much comes back
//! and how well it will work then, why it can't be done now, and Repair or
//! Clean (greyed by `worker.rs`). With a hireling as the Worker, all of it is
//! by its own tools and skills. Drawn
//! again only when any of that changes.

use bevy::prelude::*;
use shared::durability::{Condition, Method, RepairRefused, ToolNeed};

use super::details::{Details, details_of, worker_details};
use super::here::Near;
use super::panel::RepairPanel;
use super::rows::{condition_words, percent};
use crate::character::CharacterSheet;
use crate::common::companions::{CompanionSheets, OwnCompanions};
use crate::craft_panel::{ToolLook, Workers, spawn_tool};
use crate::dom::Dom;
use crate::inventory::Carried;
use crate::widgets::{GRID_COLOUR, ToolEdge};

/// The canvas the tools are drawn in.
#[derive(Component)]
pub(super) struct ToolsCanvas;

/// The smith's hammer's icon (a blunt weapon has no picture without its
/// form).
#[derive(Resource)]
pub(super) struct HammerIcon(Handle<Image>);

impl FromWorld for HammerIcon {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self(assets.load("icons/delapouite/stake-hammer.png"))
    }
}

/// "A whetstone", capitalised.
fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// Why it can't be done now.
fn refused_words(details: &Details) -> Option<String> {
    Some(match details.refused? {
        RepairRefused::NoTool => {
            let missing: Vec<&str> = (details.tools.iter())
                .filter(|(_, found)| found.is_none())
                .map(|(need, _)| need.word())
                .collect();
            let missing = missing.join(" and ");
            match &details.worker {
                Some(name) => format!("{name} needs {missing} to hand."),
                None => format!("Needs {missing} to hand."),
            }
        }
        RepairRefused::NoMaterial => match (details.uses, &details.worker) {
            (Some((material, grams)), Some(name)) => {
                format!("{name} needs {grams} g of {} carried.", material.word())
            }
            (Some((material, grams)), None) => {
                format!("Needs {grams} g of {} carried.", material.word())
            }
            (None, _) => "Needs more carried.".to_owned(),
        },
        RepairRefused::NothingToRepair => {
            "Nothing more comes back: decay is never undone.".to_owned()
        }
        RepairRefused::CantRepair | RepairRefused::NotHere => "It can't be mended here.".to_owned(),
    })
}

/// Keeps the details to the item chosen.
pub(super) fn show_details(
    mut panel: ResMut<RepairPanel>,
    (carried, sheet, near, time): (Res<Carried>, Res<CharacterSheet>, Near, Res<Time>),
    (workers, owned, sheets): (Res<Workers>, Res<OwnCompanions>, Res<CompanionSheets>),
    (canvases, added): (
        Query<Entity, With<ToolsCanvas>>,
        Query<(), Added<ToolsCanvas>>,
    ),
    (hammer, mut waited): (Res<HammerIcon>, Local<bool>),
    mut dom: Dom,
    mut commands: Commands,
) {
    if panel.document.is_none() {
        return;
    }
    let waiting = panel.waiting(time.elapsed_secs_f64());
    let mine = panel.is_changed() || carried.is_changed() || sheet.is_changed();
    let theirs = workers.is_changed() || owned.is_changed() || sheets.is_changed();
    // Waiting ends with time alone.
    if !(mine || theirs || near.is_changed() || waiting != *waited || !added.is_empty()) {
        return;
    }
    *waited = waiting;
    let near = near.now();
    let details = match workers.of("repair") {
        None => panel
            .chosen
            .and_then(|id| details_of(&carried.0, &near.place(), (id, &sheet.0.skills), waiting)),
        // A hireling's own tools, materials and skills, once told.
        Some(who) => (owned.get(who).zip(sheets.of(who)).zip(panel.chosen)).and_then(
            |((one, theirs), id)| {
                let worker = (one.companion.name.as_str(), theirs);
                worker_details(worker, &carried.0, near.town, id)
            },
        ),
    };
    if details == panel.details && added.is_empty() {
        return;
    }
    dom.set_flag("repair/pick", "hidden", details.is_some());
    dom.set_flag("repair/details", "hidden", details.is_none());
    for canvas in &canvases {
        commands.entity(canvas).despawn_related::<Children>();
    }
    if let Some(details) = &details {
        write_details(&mut dom, details);
        for canvas in &canvases {
            commands.entity(canvas).with_children(|row| {
                for &(need, quality) in &details.tools {
                    spawn_tool(row, tool_look(need, quality, &hammer.0), false, ());
                }
            });
        }
    }
    panel.details = details;
}

/// The words, the button's too (`show_workers` says whether it can be
/// pressed).
fn write_details(dom: &mut Dom, details: &Details) {
    let cleaning = details.method == Method::Clean;
    dom.set_text(
        "repair/chosen",
        format!("{}: {}", details.name, condition_words(details.condition)),
    );
    dom.set_flag("repair/tools_row", "hidden", details.tools.is_empty());
    let uses = match details.uses {
        Some((material, grams)) => format!("Uses {grams} g of {}.", material.word()),
        None if cleaning => "Uses nothing: a crafting tool is only cleaned.".to_owned(),
        None => "Uses nothing but the tools.".to_owned(),
    };
    dom.set_text("repair/uses", uses);
    dom.set_text("repair/time", format!("Takes about {} s.", details.seconds));
    let after = Condition::new(details.to, details.condition.ceiling);
    let back = format!(
        "Brings it back to {}, working at {}.",
        percent(details.to),
        percent(after.effectiveness())
    );
    dom.set_text("repair/back", back);
    let refused = refused_words(details);
    dom.set_flag("repair/refused", "hidden", refused.is_none());
    dom.set_text("repair/refused", refused.unwrap_or_default());
    dom.set_text("repair/go", if cleaning { "Clean" } else { "Repair" });
}

/// A needed tool's octagon: its item's picture (the hammer's icon), edged
/// in the found one's quality, or red when none is to hand.
fn tool_look(
    need: ToolNeed,
    quality: Option<shared::item::Quality>,
    hammer: &Handle<Image>,
) -> ToolLook {
    let found = match quality {
        Some(_) => "to hand",
        None => "not to hand",
    };
    let (item, icon) = match need {
        ToolNeed::Hammer => (None, hammer.clone()),
        _ => (Some(need.kind()), Handle::default()),
    };
    ToolLook {
        icon,
        item,
        colour: GRID_COLOUR,
        tip: format!("{}: {found}", capital(need.word())),
        edge: Some(ToolEdge::of(quality)),
        ..Default::default()
    }
}

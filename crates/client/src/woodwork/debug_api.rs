//! `client.woodwork`: the Woodwork panel's row, after opening the panel,
//! setting its steps, using a plan from the Plans tab (by its row), putting
//! a stack in a box (or emptying one), swapping two boxes, and setting the
//! count and the rive and toast choices, if asked; as dragging would, so
//! the panel can be tested by id. It answers the carried and lying wood and
//! finishes' ids to put in, and what one run would make. Start and the
//! count's buttons are pressed with `client.ui.press` (`woodwork/start`).
//! See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::cask::Toast;
use shared::id::Id;
use shared::recipe::{Entry, Own};
use shared::woodwork::{Blank, Tool, wood_of};

use super::OpenWoodwork;
use super::bench::{Bench, Kind, Station};
use super::here::Shop;
use super::plans::Plans;
use super::plans::use_plan;
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use super::words::{product_item, product_name, unready_words};
use crate::character::CharacterSheet;
use crate::inventory::Carried;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.woodwork", woodwork);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WoodworkParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied, by tool names (`"Saw"`, `"Drawknife"`).
    steps: Option<Vec<Tool>>,
    /// Uses the plan in this row of the Plans tab; `-1` takes the plan off.
    plan: Option<i64>,
    /// A stack put in a box by its widget id's name, `input.<step × 100 +
    /// n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One box dragged onto another (`input.<step × 100 + n>` each).
    swap: Option<(String, String)>,
    count: Option<u32>,
    /// What a Froe rives into: `"Stave"` or `"Billet"`.
    rive_into: Option<Blank>,
    toast: Option<Toast>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn woodwork(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    (carried, shop, sheet): (Res<Carried>, Res<Shop>, Res<CharacterSheet>),
    plans: Res<Plans>,
    mut open: MessageWriter<OpenWoodwork>,
) -> BrpResult {
    let asked: WoodworkParams = params(request)?;
    let to_hand = (&carried.0, &shop.0);
    if asked.open && !bench.is_open() {
        open.write(OpenWoodwork);
    }
    if let Some(steps) = asked.steps {
        bench.steps = steps.into_iter().map(Station::new).collect();
        bench.made = None;
    }
    match asked.plan {
        Some(row) if row < 0 => bench.draft = None,
        Some(row) => match plans.listed.get(row as usize) {
            Some(Entry::Own(Own::Draft { draft, name, .. })) => {
                use_plan(&mut bench, *draft, name.clone())
            }
            _ => {
                return Err(refused(format!(
                    "No plan in row {row} (open the Plans tab first)"
                )));
            }
        },
        None => {}
    }
    if let Some(PutParams { space, stack }) = asked.put {
        let place = place_named(&space).ok_or_else(|| refused(format!("No box {space}")))?;
        match stack {
            Some(id) => {
                if let Err(why) = fits(&bench, to_hand, place, id) {
                    return Err(refused(format!("{space} doesn't take {id}: {why}")));
                }
                drop_in(&mut bench, to_hand, place, id);
            }
            None => super::spaces::put(&mut bench, place, None),
        }
    }
    if let Some((from, to)) = asked.swap {
        let boxed = |name: &str| match place_named(name) {
            Some(Place::Input(step, n)) => Ok((step, n)),
            _ => Err(refused(format!("No box {name}"))),
        };
        let boxes = (boxed(&from)?, boxed(&to)?);
        if let Err(why) = swap_fits(&bench, boxes) {
            return Err(refused(format!("{from} can't go to {to}: {why}")));
        }
        swap_boxes(&mut bench, boxes);
    }
    if let Some(count) = asked.count {
        bench.count = count.max(1);
    }
    if let Some(blank) = asked.rive_into {
        bench.rive_into = blank;
    }
    if let Some(toast) = asked.toast {
        bench.toast = toast;
    }
    let checked = bench.check(&carried.0, &shop.0, &sheet.0.skills);
    let makes = match &checked {
        Ok(checked) => product_item(checked, &carried.0, shop.0.today)
            .map_or("nothing".to_owned(), |(item, n)| product_name((&item, n))),
        Err(why) => unready_words(*why).to_owned(),
    };
    let steps: Vec<Value> = (bench.steps.iter())
        .map(|station| {
            json!({
                "tool": station.tool,
                "inputs": (station.inputs.0.iter())
                    .map(|input| json!({"stack": input.id, "as": format!("{:?}", input.kind)}))
                    .collect::<Vec<Value>>(),
            })
        })
        .collect();
    let wood = |items: &mut dyn Iterator<Item = &shared::item::Item>| -> Vec<Value> {
        items
            .filter(|item| wood_of(item).is_some())
            .map(|item| json!({"id": item.id, "name": item.name()}))
            .collect()
    };
    let carried_wood = wood(&mut carried.0.items.iter().map(|placed| &placed.item));
    Ok(json!({
        "open": bench.is_open(),
        "plan": bench.draft.as_ref().map(|(draft, name)| json!({"kind": format!("{:?}", draft.kind), "name": name})),
        "plans": plans.listed.len(),
        "steps": steps,
        "finish": bench.all(Kind::Finish),
        "count": bench.count,
        "rive_into": bench.rive_into,
        "toast": bench.toast,
        "workbench": shop.0.workbench(),
        "fire": shop.0.fire,
        "carried_wood": carried_wood,
        "lying_wood": wood(&mut shop.0.lying.iter()),
        "carried_finishes": (carried.0.items.iter())
            .filter(|placed| super::limits::kind_of(&carried.0, &shop.0, placed.item.id) == Ok(Kind::Finish))
            .map(|placed| json!({"id": placed.item.id, "name": placed.item.name()}))
            .collect::<Vec<Value>>(),
        "makes": makes,
        "chance": checked.as_ref().ok().and_then(|c| match c {
            shared::woodwork::WoodChecked::Make(made) => Some(made.planned.chance),
            shared::woodwork::WoodChecked::Process(_) => None,
        }),
        "most_runs": bench.most_runs((&carried.0, &shop.0, &sheet.0.skills), checked.as_ref().ok()),
        "running": bench.running.as_ref().map(|running| running.started),
        "made": bench.made.as_ref().map(|item| format!("{:?} {}", item.quality, item.name())),
    }))
}

/// A box by its widget id's name.
fn place_named(name: &str) -> Option<Place> {
    if name == "draft" {
        return Some(Place::Draft);
    }
    let (kind, at) = name.split_once('.')?;
    let at: usize = at.parse().ok()?;
    (kind == "input").then_some(Place::Input(at / 100, at % 100))
}

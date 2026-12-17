//! `client.repair {open?}`: the Repair panel as shown (durability plan PR
//! 6): `open`, `tab`, `rows` (each item's `id`, `name`, `now`, `ceiling`,
//! `effectiveness`), `chosen` and its `details` (tools needed with the
//! quality found or null, what it uses, seconds, `to`, `refused`), after
//! opening it (`open: true`, as the Repair ability does). Tabs, choosing
//! and Repair go by `client.ui.press` on `repair/tabs`, `repair/choose.<row>`
//! and `repair/go`. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::OpenRepair;
use super::panel::RepairPanel;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.repair", repair);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RepairParams {
    open: bool,
}

fn repair(
    In(request): In<Option<Value>>,
    panel: Res<RepairPanel>,
    mut open: MessageWriter<OpenRepair>,
) -> BrpResult {
    let asked: RepairParams = params(request)?;
    if asked.open && panel.document.is_none() {
        open.write(OpenRepair::default());
    }
    let rows: Vec<Value> = (panel.rows.iter())
        .map(|row| {
            json!({
                "id": row.id,
                "name": row.name,
                "now": row.condition.now,
                "ceiling": row.condition.ceiling,
                "effectiveness": row.condition.effectiveness(),
            })
        })
        .collect();
    let details = panel.details.as_ref().map(|details| {
        let tools: Vec<Value> = (details.tools.iter())
            .map(|(need, quality)| json!({ "tool": format!("{need:?}"), "found": format!("{quality:?}") }))
            .collect();
        json!({
            "item": details.item,
            "method": format!("{:?}", details.method),
            "tools": tools,
            "uses": details.uses.map(|(material, grams)| format!("{grams} g of {}", material.word())),
            "seconds": details.seconds,
            "to": details.to,
            "refused": details.refused.map(|why| format!("{why:?}")),
        })
    });
    Ok(json!({
        "open": panel.document.is_some(),
        "tab": format!("{:?}", panel.tab),
        "rows": rows,
        "chosen": panel.chosen,
        "details": details,
    }))
}

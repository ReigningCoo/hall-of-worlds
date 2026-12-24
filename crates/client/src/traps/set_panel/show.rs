//! The requester up while open, its dropdowns from what is carried and the
//! player's own traps on this level.

use bevy::prelude::*;
use shared::trap::{KnownTrap, LINK_CELLS};

use super::SetPanel;
use crate::common::MapPosition;
use crate::dom::Dom;
use crate::inventory::Carried;
use crate::player::Player;
use crate::traps::known::KnownTraps;

const NOTHING: &str = "You carry no trap or trigger to set.";
const PICK: &str = "What to set? It catches only creatures, never other players.";
/// The "after" dropdown's first choice.
const BY_ITSELF: &str = "Nothing: it goes off by itself";

pub(in crate::traps) fn show_panel(
    mut panel: ResMut<SetPanel>,
    (carried, known): (Res<Carried>, Res<KnownTraps>),
    player: Single<&MapPosition, With<Player>>,
    mut dom: Dom,
    mut was_open: Local<bool>,
) {
    // Only as it opens: choosing changes the resource too.
    let opened = panel.open && !*was_open;
    *was_open = panel.open;
    if opened || (panel.open && (carried.is_changed() || known.is_changed())) {
        let choices = carried.0.carried_traps();
        if choices != panel.choices || opened {
            let options: Vec<_> = (choices.iter().enumerate())
                .map(|(at, c)| {
                    (
                        at.to_string(),
                        format!("{} ({:?})", c.piece.name(), c.quality),
                    )
                })
                .collect();
            if !options.is_empty() {
                dom.set_options("set_trap/what", options);
                dom.set("set_trap/what", "value", "0");
            }
            let none = choices.is_empty();
            dom.set_text("set_trap/words", if none { NOTHING } else { PICK });
            dom.set_flag("set_trap/what", "hidden", none);
            dom.set_flag("set_trap/place", "disabled", none);
            panel.chosen = 0;
            panel.choices = choices;
        }
        let own: Vec<&KnownTrap> = (known.0.iter()).filter(|t| t.own).collect();
        let afters: Vec<_> = own.iter().map(|t| t.id).collect();
        if afters != panel.afters || opened {
            let at = (player.x, player.y);
            let options = std::iter::once(("0".to_owned(), BY_ITSELF.to_owned())).chain(
                own.iter()
                    .enumerate()
                    .map(|(i, t)| ((i + 1).to_string(), named(t, at))),
            );
            dom.set_options("set_trap/after", options);
            // The own trap the menu of choices' Link chose, else nothing.
            let linked = panel
                .link
                .and_then(|id| afters.iter().position(|&a| a == id));
            let after = linked.map_or(0, |at| at + 1);
            dom.set("set_trap/after", "value", &after.to_string());
            let none = afters.is_empty();
            dom.set_flag("set_trap/after", "hidden", none);
            dom.set_flag("set_trap/after_words", "hidden", none);
            panel.after = after;
            panel.afters = afters;
        }
    }
    if panel.is_changed() {
        dom.set_flag("set_trap/asking", "hidden", !panel.open);
    }
}

/// One own trap in words, by where it is from the player: "Snare, 3 cells
/// north-east", and whether it is too far to link to from here.
fn named(trap: &KnownTrap, (px, py): (i64, i64)) -> String {
    let name = trap.piece.map_or("Trap", |piece| piece.name());
    let (x, y) = trap.at.cell();
    let (dx, dy) = (i64::from(x) - px, i64::from(y) - py);
    let away = dx.abs().max(dy.abs());
    let way = match (dx.signum(), dy.signum()) {
        (0, -1) => "north",
        (1, -1) => "north-east",
        (1, 0) => "east",
        (1, 1) => "south-east",
        (0, 1) => "south",
        (-1, 1) => "south-west",
        (-1, 0) => "west",
        (-1, -1) => "north-west",
        _ => return format!("{name}, here"),
    };
    let far = if away > i64::from(LINK_CELLS) + 1 {
        " (far)"
    } else {
        ""
    };
    match away {
        1 => format!("{name}, 1 cell {way}{far}"),
        _ => format!("{name}, {away} cells {way}{far}"),
    }
}

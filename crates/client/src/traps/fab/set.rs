//! Set Trap here on ground that can be walked to, and Link on one of the
//! player's own traps, in the menu of choices: both open Set Trap's panel
//! (`set_panel/`) to choose what to set; Set Trap here with the place already
//! chosen (Choose Place sets it there, walking beside it first), Link with
//! the own trap already chosen to follow. Greyed with nothing to set.

use bevy::prelude::*;
use shared::ability::Ability;

use super::super::known::KnownTraps;
use super::super::set_panel::SetPanel;
use crate::character::CharacterSheet;
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, fab_slot,
};
use crate::inventory::Carried;

const SET: &str = "trap.set_here";
const LINK: &str = "trap.link";

/// Offers Set Trap here on walkable ground, Link on an own trap.
pub(in crate::traps) fn offer_set(
    mut menu: ResMut<FabMenu>,
    (known, carried, sheet): (Res<KnownTraps>, Res<Carried>, Res<CharacterSheet>),
) {
    let Some(target) = menu.target() else {
        return;
    };
    let ground = target.thing == FabThing::Ground && target.has(FabCategory::Walkable);
    let own = (target.cell)
        .filter(|_| target.has(FabCategory::Safety))
        .and_then(|(x, y)| known.at(x, y))
        .is_some_and(|trap| trap.own);
    if !ground && !own {
        return;
    }
    let state = if !Ability::SetTrap.can_use(&carried.0, &sheet.0) {
        FabState::Unable("You can't set traps yet".to_owned())
    } else if carried.0.carried_traps().is_empty() {
        FabState::Unable("No trap or trigger carried".to_owned())
    } else {
        FabState::Ready
    };
    if ground {
        let icon = FabIcon::Icon("lorc/wolf-trap");
        let item = FabItem::new(SET, icon, "Set Trap here", fab_slot::SET_TRAP);
        menu.offer(item.with_state(state.clone()));
    }
    if own {
        let icon = FabIcon::Icon("lorc/linked-rings");
        let item = FabItem::new(LINK, icon, "Link", fab_slot::LINK);
        menu.offer(item.with_state(state));
    }
}

/// Set Trap here or Link picked: Set Trap's panel, with the place or the
/// trap to follow.
pub(in crate::traps) fn set_chosen(
    mut chosen: MessageReader<FabChosen>,
    known: Res<KnownTraps>,
    mut panel: ResMut<SetPanel>,
) {
    for chosen in chosen.read() {
        let Some((x, y)) = chosen.target.cell else {
            continue;
        };
        match chosen.key.as_str() {
            SET => {
                panel.here = Some((x, y));
                panel.link = None;
            }
            LINK => {
                let Some(trap) = known.at(x, y).filter(|trap| trap.own) else {
                    continue;
                };
                panel.link = Some(trap.id);
                panel.here = None;
            }
            _ => continue,
        }
        panel.open = true;
    }
}

//! What the open menu looks like this frame, as plain data: drawn again only
//! when it changes.

use bevy::prelude::*;

use super::geometry::{BUTTON, OUTER_RING, RING, place};
use super::state::Using;
use crate::common::{FabIcon, FabItem};

/// How long the pointer rests on an item before its tooltip shows.
const TIP_REST: f32 = 0.4;

/// One round button.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    /// Its middle, in interface pixels.
    pub at: Vec2,
    pub icon: FabIcon,
    pub grey: bool,
    pub hovered: bool,
    /// The first ring behind an open submenu.
    pub faded: bool,
}

/// The tooltip beside an item, outside the ring along its direction.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    /// Where its near side starts, in interface pixels.
    pub at: Vec2,
    /// It reaches right from `at` (else left).
    pub rightwards: bool,
    pub words: String,
}

/// The whole menu.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub centre: Vec2,
    /// Where it was opened, if the menu was pushed away from it.
    pub point: Option<Vec2>,
    pub buttons: Vec<Button>,
    /// In the centre: the target, or the item pointed at.
    pub label: String,
    pub tip: Option<Tip>,
}

/// The menu for these items, about a target called `name`.
pub fn shown(using: &Using, items: &[FabItem], name: &str) -> Shown {
    let (first, outer) = using.rings(items);
    let hovered = using.hovered.as_deref();
    let mut buttons = Vec::new();
    let mut tip = None;
    let mut label = name.to_owned();
    let rings = [(Some(&first), RING), (outer.as_ref(), OUTER_RING)];
    for (ring, radius) in rings {
        let Some(ring) = ring else { continue };
        for (place_index, &i) in ring.items.iter().enumerate() {
            let item = &items[i];
            let angle = ring.angles[place_index];
            let lit = hovered == Some(item.key.as_str());
            let open = using.submenu.as_deref() == Some(item.key.as_str());
            buttons.push(Button {
                at: place(using.centre, radius, angle),
                icon: item.icon.clone(),
                grey: item.state.is_grey(),
                hovered: lit || open,
                faded: radius == RING && outer.is_some() && !open,
            });
            if !lit {
                continue;
            }
            label = item.label.clone();
            // An open submenu stands where the tip would: its own centre
            // label names the group already.
            if using.hovered_for >= TIP_REST && !open {
                let words = match item.state.reason() {
                    Some(why) => format!("{}: {why}", item.label),
                    None => item.label.clone(),
                };
                tip = Some(Tip {
                    at: place(using.centre, radius + BUTTON / 2.0 + 8.0, angle),
                    rightwards: angle.sin() >= -1e-3,
                    words,
                });
            }
        }
    }
    let pushed = using.point.distance(using.centre) > 1.0;
    Shown {
        centre: using.centre,
        point: pushed.then_some(using.point),
        buttons,
        label,
        tip,
    }
}

//! How the open menu is being used: by a held press or a click, what the
//! pointer is on, and the submenu open.

use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::geometry::{Zone, zone};
use super::layout::{Ring, first_ring, submenu};
use crate::common::FabItem;

/// How the menu was opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// The right button or a finger is still down: letting go picks.
    #[default]
    Held,
    /// It stays open: a click or tap picks.
    Clicked,
}

/// The open menu's own state (`common::FabMenu` holds what it is about).
#[derive(Resource, Default, Debug)]
pub struct Using {
    pub mode: Mode,
    /// Held by a finger, rather than the mouse.
    pub finger: bool,
    /// Where that finger was last, in interface pixels: once lifted it is
    /// nowhere, unless it was a tap.
    pub finger_at: Vec2,
    /// Where it was opened, in interface pixels.
    pub point: Vec2,
    /// Where its centre is, pushed in from the edges (`draw` keeps it).
    pub centre: Vec2,
    /// The item pointed at, by key, and for how long.
    pub hovered: Option<String>,
    pub hovered_for: f32,
    /// The group whose submenu is open, by key.
    pub submenu: Option<String>,
    /// How long it has been open (for growing in).
    pub open_for: f32,
    /// The level it was opened on: changing level closes it.
    pub level: Option<(u32, LevelKind)>,
}

impl Using {
    /// Freshly opened at `point`.
    pub fn opened(point: Vec2, finger: bool) -> Self {
        Self {
            point,
            centre: point,
            finger,
            finger_at: point,
            ..default()
        }
    }

    /// The first ring and the open submenu, for these items.
    pub fn rings(&self, items: &[FabItem]) -> (Ring, Option<Ring>) {
        let first = first_ring(items);
        let outer = self.submenu.as_deref().and_then(|group| {
            let place = first.place_of(items, group)?;
            Some(submenu(items, group, first.angles[place]))
        });
        (first, outer)
    }

    /// The item under the pointer at `at`, by key, and the zone it is in.
    pub fn under(&self, items: &[FabItem], at: Vec2) -> (Zone, Option<String>) {
        let (first, outer) = self.rings(items);
        let found = zone(
            self.centre,
            at,
            &first.angles,
            outer.as_ref().map(|r| r.angles.as_slice()),
        );
        let key = match found {
            Zone::Inner(n) => Some(items[first.items[n]].key.clone()),
            Zone::Outer(n) => outer.map(|r| items[r.items[n]].key.clone()),
            Zone::Centre | Zone::Outside => None,
        };
        (found, key)
    }

    /// The ring keys 1 to 0 pick from: the submenu if open, else the first.
    pub fn keyed_ring(&self, items: &[FabItem]) -> Vec<String> {
        let (first, outer) = self.rings(items);
        let ring = outer.unwrap_or(first);
        ring.items.iter().map(|&i| items[i].key.clone()).collect()
    }
}

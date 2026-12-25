//! The open menu of choices and what comes out of it.

use bevy::prelude::*;

use super::{FabItem, FabTarget};

/// The order the menu's work goes in, in `Update`: `fab_menu` empties the
/// items (`Clear`), finders fill in what a new menu is about (`Find`: the
/// cell there, categories), `fab_menu` drops things nothing was found for
/// (`Settle`), owners offer items (`Answer`, every frame while open, so
/// greying follows reach), and `fab_menu` shows them (`Show`). `Use` is before
/// them, in `PreUpdate`: the open menu takes its presses and keys. A panel
/// closed by Esc reads it after that, as the menu is in front of every panel.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FabSystems {
    Use,
    Clear,
    Find,
    Settle,
    Answer,
    Show,
}

/// A menu opened at a point.
#[derive(Clone, Debug, PartialEq)]
pub struct FabOpen {
    /// Every thing at the point, topmost first (the sky, a token, a bag, the
    /// map's place, the ground).
    pub things: Vec<FabTarget>,
    /// Which of them the menu is about ("Also here" switches it).
    pub chosen: usize,
    /// Just opened: finders fill in what they found this frame.
    pub fresh: bool,
}

/// The menu of choices, while open, and what is offered in it this frame.
#[derive(Resource, Default, Debug)]
pub struct FabMenu {
    pub open: Option<FabOpen>,
    pub items: Vec<FabItem>,
}

impl FabMenu {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// What the menu is about.
    pub fn target(&self) -> Option<&FabTarget> {
        let open = self.open.as_ref()?;
        open.things.get(open.chosen)
    }

    /// Offers an item for the target (`FabSystems::Answer`).
    pub fn offer(&mut self, item: FabItem) {
        self.items.push(item);
    }

    /// A menu just opened, for finders to fill in (`FabSystems::Find`). Not
    /// one about an item, which is about nothing on the map
    /// (`fresh_item_mut`).
    pub fn fresh_mut(&mut self) -> Option<&mut FabOpen> {
        let about_item = |open: &FabOpen| open.things.iter().any(|t| t.item.is_some());
        self.open
            .as_mut()
            .filter(|open| open.fresh && !about_item(open))
    }

    /// A menu just opened on an item, for its copy to be filled in
    /// (`FabSystems::Find`).
    pub fn fresh_item_mut(&mut self) -> Option<&mut FabTarget> {
        let open = self.open.as_mut().filter(|open| open.fresh)?;
        open.things.iter_mut().find(|t| t.item.is_some())
    }
}

/// An item was picked: for the module owning its `key`. `walk` says it was
/// out of reach, so the owner walks into reach first and then does it.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct FabChosen {
    pub key: String,
    pub target: FabTarget,
    pub walk: bool,
}

/// The menu opened at this point (window logical pixels): `target` targets a
/// creature there at once, or clears the target on nothing.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct FabOpened(pub Vec2);

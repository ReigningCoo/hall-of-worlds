//! Every thing at the point the menu opens at, topmost first, by the hover
//! box's order: the sky, a token, a bag, the map's place, then the ground.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::protocol::LevelKind;

use crate::common::{
    CurrentDungeon, FabCategory, FabTarget, FabThing, HoverName, HoveredBag, HoveredInSky,
    HoveredOnMap, Other,
};
use crate::view3d::HoveredToken;

/// What the other modules found under the pointer.
#[derive(SystemParam)]
pub struct Under<'w, 's> {
    token: Res<'w, HoveredToken>,
    others: Query<'w, 's, &'static Other>,
    names: Query<'w, 's, &'static HoverName>,
    bag: Res<'w, HoveredBag>,
    place: Res<'w, HoveredOnMap>,
    sky: Res<'w, HoveredInSky>,
    dungeon: Res<'w, CurrentDungeon>,
}

impl Under<'_, '_> {
    /// The level the player is on.
    pub fn level(&self) -> Option<(u32, LevelKind)> {
        self.dungeon
            .info
            .as_ref()
            .map(|info| (info.index, info.kind))
    }
}

/// A named thing.
fn named(thing: FabThing, name: &str, at: Vec2) -> FabTarget {
    let mut target = FabTarget::new(thing, name, at);
    target.categories.add(FabCategory::Named);
    target
}

/// Every thing at `at` (window pixels). The ground always comes last, with no
/// categories yet: `dungeon_map` finds whether it can be walked to, and
/// things nothing was found for are dropped (`settle`).
pub fn things_here(at: Vec2, under: &Under) -> Vec<FabTarget> {
    let mut things = Vec::new();
    if let Some(name) = &under.sky.0 {
        things.push(named(FabThing::Sky, name, at));
    }
    if let Some(token) = under.token.0 {
        let name = under.names.get(token).map(|n| n.0.clone()).ok();
        match under.others.get(token) {
            Ok(other) => {
                let name = name.unwrap_or_else(|| "Someone".to_owned());
                let mut target = named(FabThing::Creature(other.id), &name, at);
                target.categories.add(FabCategory::Creature);
                things.push(target);
            }
            Err(_) => {
                if let Some(name) = name {
                    things.push(named(FabThing::Token(token), &name, at));
                }
            }
        }
    }
    if let Some(spot) = under.bag.0 {
        things.push(named(FabThing::Bag(spot), "Bag", at));
    }
    if let Some(name) = &under.place.0 {
        things.push(named(FabThing::Place, name, at));
    }
    things.push(FabTarget::new(FabThing::Ground, "Ground", at));
    things
}

/// Things nothing was found for go, once the finders have had their frame,
/// and an item is named by its copy (gone with none); with nothing left, the
/// menu closes.
pub fn settle(
    mut menu: ResMut<crate::common::FabMenu>,
    sheet: Res<crate::character::CharacterSheet>,
    wording: Res<crate::common::Wording>,
) {
    let Some(open) = menu.open.as_mut().filter(|open| open.fresh) else {
        return;
    };
    open.fresh = false;
    open.things.retain_mut(|thing| match thing.item.is_some() {
        true => super::item::name_item(thing, &sheet, &wording),
        false => !thing.categories.is_empty(),
    });
    if open.things.is_empty() {
        menu.open = None;
    }
}

//! The world map in the menu of choices (`common::FabMenu`): finds what a
//! menu opened on it is about (the land's point, a poi or World Gate, one of
//! the player's own marks) and offers Travel to it. Enter is `site`'s, Mark ▸
//! and Remove Mark `map_marks`'.

use bevy::prelude::*;

use super::marks::MarkToken;
use super::point_under::PointUnder;
use crate::common::{
    CurrentWorld, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabOpen, FabPart, FabSystems,
    FabTarget, FabThing, GameView, MapPosition, Portal, fab_slot, poi_name,
};
use crate::player::TravelTo;
use crate::view3d::HoveredToken;

const TRAVEL: &str = "world.travel";

pub(super) fn add(app: &mut App) {
    app.add_systems(
        Update,
        (
            // Only there: the world and its terrain exist only then.
            find.in_set(FabSystems::Find)
                .run_if(in_state(GameView::WorldMap)),
            offer_travel.in_set(FabSystems::Answer),
            travel_there,
        ),
    );
}

/// A menu just opened on the world map: the point of the land there, the
/// poi or World Gate under the pointer (its token has no name of its own, so
/// `fab_menu` leaves it out), and a mark's id.
fn find(
    mut menu: ResMut<FabMenu>,
    mut under: PointUnder,
    hovered: Res<HoveredToken>,
    world: Res<CurrentWorld>,
    portals: Query<(&MapPosition, &Portal)>,
    marks: Query<(&MapPosition, &MarkToken)>,
) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    let Some(at) = open.things.first().map(|thing| thing.at) else {
        return;
    };
    let land = under.point(at);
    for thing in &mut open.things {
        match thing.thing {
            FabThing::Ground => {
                let Some(point) = land else { continue };
                thing.name = "Land".to_owned();
                thing.cell = Some(point);
                thing.categories.add(FabCategory::Land);
            }
            FabThing::Token(token) => {
                if let Ok((place, mark)) = marks.get(token) {
                    thing.cell = Some((place.x, place.y));
                    thing.part = FabPart::Mark(mark.id);
                    thing.categories.add(FabCategory::OwnMark);
                }
            }
            _ => {}
        }
    }
    if let Some((token, (place, portal))) =
        (hovered.0).and_then(|token| Some((token, portals.get(token).ok()?)))
    {
        let name = match portal {
            Portal::Poi(poi) => poi_name(poi, world.pois.name_of(poi.chunk)),
            Portal::Gate(_) => "World Gate".to_owned(),
        };
        add_portal(open, token, name, (place.x, place.y), at);
    }
}

/// A poi or World Gate goes first, after anything in the sky.
fn add_portal(open: &mut FabOpen, token: Entity, name: String, point: (i64, i64), at: Vec2) {
    if (open.things.iter()).any(|thing| thing.thing == FabThing::Token(token)) {
        return;
    }
    let mut target = FabTarget::new(FabThing::Token(token), name, at);
    target.cell = Some(point);
    target.categories.add(FabCategory::Named);
    target.categories.add(FabCategory::Portal);
    let index = (open.things.iter())
        .position(|thing| thing.thing != FabThing::Sky)
        .unwrap_or(open.things.len());
    open.things.insert(index, target);
}

/// Travel to a poi or World Gate, Travel here on the land and on a mark.
fn offer_travel(mut menu: ResMut<FabMenu>) {
    let Some(target) = menu.target() else {
        return;
    };
    let label = if target.has(FabCategory::Portal) {
        "Travel"
    } else if target.has(FabCategory::Land) || target.has(FabCategory::OwnMark) {
        "Travel here"
    } else {
        return;
    };
    let icon = FabIcon::Icon("skoll/footsteps");
    menu.offer(FabItem::new(TRAVEL, icon, label, fab_slot::TRAVEL));
}

/// Travel goes to the point, without entering.
fn travel_there(mut chosen: MessageReader<FabChosen>, mut travel: MessageWriter<TravelTo>) {
    for chosen in chosen.read().filter(|c| c.key == TRAVEL) {
        if let Some((x, y)) = chosen.target.cell {
            travel.write(TravelTo { x, y });
        }
    }
}

//! The Hall of Worlds behind the startup menu and the screens before playing
//! (`front`): one big picture (`tools/art/`). It is loaded once the first
//! frames are done, so that starting waits for nothing, fades in when it is
//! there, and is let go of on Play, as its 20 MB are wanted then.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageLoaderSettings;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::front::AtFront;
use super::{BACKGROUND, LoadingScreen};
use crate::common::{LoadingStep, Preferences, interface_area};

mod ends;
mod place;
mod stars;
use ends::{End, end};
use place::HallPlace;

const PICTURE: &str = "title/hall.jpg";
/// Seconds the Hall takes to come out of the dark.
const FADE: f32 = 0.6;

/// Everything of the Hall: the whole window, black, cutting off the floor that
/// doesn't fit.
#[derive(Component)]
pub(super) struct Hall;

/// The picture itself, larger than the window on most.
#[derive(Component)]
pub(super) struct HallPicture;

/// What the Hall comes out of: the screen's own colour over it, thinning to
/// nothing once the picture is loaded. Holds how far that has come, 0 to 1.
#[derive(Component, Default)]
pub(super) struct Dark(f32);

fn all_of_it() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        overflow: Overflow::clip(),
        ..default()
    }
}

/// Brings the Hall when the front is on show, and lets go of it (and so of its
/// picture, which nothing else holds) when it no longer is.
pub(super) fn bring_hall(
    front: Res<AtFront>,
    step: Res<LoadingStep>,
    screen: Single<Entity, With<LoadingScreen>>,
    hall: Query<Entity, With<Hall>>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    if !front.0 {
        for hall in &hall {
            commands.entity(hall).despawn();
        }
        return;
    }
    if !hall.is_empty() || *step == LoadingStep::Starting {
        return;
    }
    let picture = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            // Only on the graphics card: no second copy in main memory.
            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
        })
        .load(PICTURE);
    let absolute = || Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    // Behind the name and the bar, which are the screen's other children.
    let hall = (Hall, BackgroundColor(Color::BLACK), ZIndex(-1), all_of_it());
    commands.entity(*screen).with_child((
        hall,
        children![
            (stars::stars(&mut images), all_of_it()),
            (
                HallPicture,
                ImageNode::new(picture).with_mode(NodeImageMode::Stretch),
                absolute(),
            ),
            (end(End::Left), absolute()),
            (end(End::Right), absolute()),
            (Dark::default(), BackgroundColor(BACKGROUND), all_of_it()),
        ],
    ));
}

/// Puts the picture where it goes in the window, whenever that changes.
pub(super) fn fit_hall(
    window: Single<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    new: Query<(), Added<HallPicture>>,
    mut picture: Query<&mut Node, (With<HallPicture>, Without<End>)>,
    mut ends: Query<(&End, &mut Node), Without<HallPicture>>,
    mut last: Local<Vec2>,
) {
    let size = interface_area(&window, &ui_scale);
    if size.min_element() < 1.0 || *last == size && new.is_empty() {
        return;
    }
    let Ok(mut node) = picture.single_mut() else {
        return;
    };
    *last = size;
    let place = HallPlace::in_window(size);
    (node.left, node.top) = (px(place.left), px(0));
    (node.width, node.height) = (px(place.size.x), px(place.size.y));
    for (end, mut node) in &mut ends {
        end.fit(&place, &mut node);
    }
}

/// Thins the dark over the Hall once its picture is there: at once with Reduce
/// Motion.
pub(super) fn light_hall(
    time: Res<Time>,
    preferences: Res<Preferences>,
    assets: Res<AssetServer>,
    picture: Query<&ImageNode, With<HallPicture>>,
    mut dark: Query<(&mut Dark, &mut BackgroundColor)>,
) {
    let (Ok(picture), Ok((mut dark, mut colour))) = (picture.single(), dark.single_mut()) else {
        return;
    };
    if dark.0 >= 1.0 || !assets.is_loaded(&picture.image) {
        return;
    }
    dark.0 = match preferences.graphics.reduce_motion {
        true => 1.0,
        false => (dark.0 + time.delta_secs() / FADE).min(1.0),
    };
    colour.0 = BACKGROUND.with_alpha(1.0 - dark.0);
}

#[cfg(test)]
mod tests;

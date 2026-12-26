//! The game's name: a picture in 3D gold (`tools/art/`), on the loading screen
//! and at the top of the startup menu.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::front::AtFront;
use crate::common::interface_area;
use crate::dom::Dom;

/// Built into the program, rather than loaded, to be there on the first frame.
/// The browser's own page shows the same file (`index.html`).
const NAME_PICTURE: &[u8] = include_bytes!("../../assets/title/name.png");
/// The picture's size (`tools/art/scripts/title_pictures.py`).
const NAME_SHAPE: Vec2 = Vec2::new(1200.0, 110.0);

/// How wide the name is, in shares of the window's width and height, whichever
/// is less: on squarer windows it stays clear of the Hall's biggest arch.
/// `index.html` has the same.
const WIDTH_SHARE: f32 = 0.58;
const WIDTH_BY_HEIGHT: f32 = 0.95;
/// Where its middle is, down the window, with the Hall behind it.
const MIDDLE_SHARE: f32 = 0.115;

/// The soft dark patch behind it, over the Hall's far gates: how dark, and how
/// far it spreads and softens in heights of the name.
const PATCH_ALPHA: f32 = 0.8;
const PATCH_SPREAD: f32 = 0.1;
const PATCH_BLUR: f32 = 0.6;

#[derive(Component)]
pub(super) struct Name;

/// The picture, unpacked before the first frame.
#[derive(Resource)]
pub(super) struct NamePicture(Handle<Image>);

impl FromWorld for NamePicture {
    fn from_world(world: &mut World) -> Self {
        let picture = unpack();
        Self(world.resource_mut::<Assets<Image>>().add(picture))
    }
}

fn unpack() -> Image {
    Image::from_buffer(
        NAME_PICTURE,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("the name's picture is a PNG")
}

/// The name's size in a window (or interface) of this size.
fn name_size(window: Vec2) -> Vec2 {
    let width = (window.x * WIDTH_SHARE).min(window.y * WIDTH_BY_HEIGHT);
    Vec2::new(width, width * NAME_SHAPE.y / NAME_SHAPE.x)
}

/// The name's place: at the front it keeps to the top of the window.
fn name_node(window: Vec2, at_front: bool) -> Node {
    let size = name_size(window);
    let top = match at_front {
        true => px(window.y * MIDDLE_SHARE - size.y / 2.0),
        false => Val::Auto,
    };
    Node {
        width: px(size.x),
        height: px(size.y),
        margin: UiRect::top(top),
        ..default()
    }
}

/// The soft dark patch behind the name, only at the front, over the Hall.
fn patch(window: Vec2, at_front: bool) -> BoxShadow {
    let height = name_size(window).y;
    let (spread, blur) = (height * PATCH_SPREAD, height * PATCH_BLUR);
    let alpha = if at_front { PATCH_ALPHA } else { 0.0 };
    let colour = Color::BLACK.with_alpha(alpha);
    BoxShadow::new(colour, px(0), px(0), px(spread), px(blur))
}

/// The name in a window of this size, for the screen's place for it.
pub(super) fn name(picture: &NamePicture, window: Vec2, at_front: bool) -> impl Bundle {
    (
        Name,
        ImageNode::new(picture.0.clone()).with_mode(NodeImageMode::Stretch),
        patch(window, at_front),
        name_node(window, at_front),
    )
}

/// Keeps the name's share of the window, whatever size the interface is, and
/// its place.
pub(super) fn fit_name(
    window: Single<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    front: Res<AtFront>,
    mut shown: Query<(&mut Node, &mut BoxShadow), With<Name>>,
    mut dom: Dom,
    mut last: Local<Option<(Vec2, bool)>>,
) {
    let size = interface_area(&window, &ui_scale);
    // Minimised: nothing to fit.
    if *last == Some((size, front.0)) || size.min_element() < 1.0 {
        return;
    }
    // (Not before it is built: it is made the right size then.)
    let Ok((mut node, mut shadow)) = shown.single_mut() else {
        return;
    };
    *last = Some((size, front.0));
    *node = name_node(size, front.0);
    *shadow = patch(size, front.0);
    let valign = if front.0 { "top" } else { "middle" };
    dom.set("loading/screen", "valign", valign);
}

#[cfg(test)]
mod tests;

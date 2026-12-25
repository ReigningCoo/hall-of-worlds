//! The pictures on the panel's buttons: hands, runes as they can be changed or
//! not, and planets by their names in runes.

use bevy::prelude::*;
use shared::hall::GateCode;
use shared::protocol::BeyondNews;
use shared::world::WorldSeed;

use super::pictures::{PanelPicture, PanelPictures, RuneLook};
use super::press::numbered;
use super::show::Shown;
use super::state::{More, Open, Panel};
use super::words::can_change;
use crate::widgets::UiId;

/// The picture a button has now.
#[derive(Component)]
pub(super) struct Painted(PanelPicture);

/// The buttons by their ids, what each has inside, and its picture now.
type Buttons<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static UiId,
        &'static Children,
        Option<&'static Painted>,
    ),
>;

pub(super) fn paint(
    panel: Res<Panel>,
    new: Query<(), Added<UiId>>,
    buttons: Buttons,
    mut drawn: Query<(&mut ImageNode, &mut Node)>,
    mut pictures: ResMut<PanelPictures>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    if !panel.is_changed() && new.is_empty() {
        return;
    }
    let Some((open, shown)) =
        (panel.0.as_ref()).and_then(|open| Some((open, open.shown.as_ref()?)))
    else {
        return;
    };
    for (button, id, inside, painted) in &buttons {
        let (form, name) = id.parts();
        if form != "astrolabe" {
            continue;
        }
        let Some(picture) = picture_of(open, shown, name, id.index()) else {
            continue;
        };
        if painted.is_some_and(|painted| painted.0 == picture) {
            continue;
        }
        let Some(child) = inside.iter().find(|&child| drawn.contains(child)) else {
            continue;
        };
        if let Ok((mut image, mut node)) = drawn.get_mut(child) {
            image.image = pictures.of(picture, &mut images);
            // All of the button, whose padding is for plainer pictures.
            if !matches!(picture, PanelPicture::Name(_)) {
                node.position_type = PositionType::Absolute;
                (node.left, node.top) = (px(0), px(0));
            }
            commands.entity(button).try_insert(Painted(picture));
        }
    }
}

fn picture_of(open: &Open, shown: &Shown, name: &str, row: Option<usize>) -> Option<PanelPicture> {
    match name {
        "back" => return Some(PanelPicture::Hand { left: true }),
        "on" => return Some(PanelPicture::Hand { left: false }),
        "planet" => {
            let seed = WorldSeed::new(open.planet(row?)?.into());
            return GateCode::of_planet(seed).map(PanelPicture::Name);
        }
        _ => {}
    }
    if let Some(at) = numbered(name, "rune") {
        let rune = *shown.code.0.get(at)?;
        let changing = matches!(shown.more, More::Runes { at: chosen, .. } if chosen == at);
        return Some(PanelPicture::Rune(rune, look(shown, rune, changing)));
    }
    if let Some(at) = numbered(name, "place") {
        let More::Longer(longer) = shown.more else {
            return None;
        };
        let look = match shown.answer {
            Some(BeyondNews::Answers) => RuneLook::Glowing,
            _ => RuneLook::Known,
        };
        let rune = *longer.0.get(at)?;
        return Some(rune.map_or(PanelPicture::Empty, |rune| PanelPicture::Rune(rune, look)));
    }
    let rune = numbered(name, "pick")? as u8;
    Some(PanelPicture::Rune(rune, RuneLook::Glowing))
}

/// How a rune of the address looks.
fn look(shown: &Shown, rune: u8, changing: bool) -> RuneLook {
    if changing {
        RuneLook::Changing
    } else if can_change(shown.known, rune) {
        RuneLook::Glowing
    } else if shown.known.knows(rune) {
        RuneLook::Known
    } else {
        RuneLook::Unknown
    }
}

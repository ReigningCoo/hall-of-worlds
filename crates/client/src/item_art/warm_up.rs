//! The warm-up: a picture of each kind of look drawn while the game loads, so the
//! graphics card's programs for them are ready before the first panel full of
//! pictures. One at a time, and only once Play is pressed, behind "Connecting...":
//! asking for them all in the first frames made a dozen programs at once, which in
//! a browser holds the page still while each is compiled, and on a browser that has
//! never run this build each takes seconds, which froze the startup menu.

use bevy::prelude::*;
use std::collections::VecDeque;

use super::Batch;
use super::drawing::StillCompiling;
use super::samples::warm_up_looks;
use super::{ItemPictures, Look};
use crate::common::{LoadingStep, Session};

/// The looks still to ask for, with their pixels.
#[derive(Resource, Default)]
pub(super) struct WarmUp(pub(super) VecDeque<(Look, u32)>);

/// Lines the looks up while starting.
pub(super) fn plan_warm_up(mut commands: Commands) {
    commands.insert_resource(WarmUp(warm_up_looks().into()));
}

/// Asks for the next look once Play is pressed (runs that skip the menu are
/// playing from the start) and the last one has been drawn, with no program
/// still being made.
pub(super) fn warm_up_next(
    step: Res<LoadingStep>,
    session: Res<Session>,
    compiling: Res<StillCompiling>,
    batches: Query<(), With<Batch>>,
    mut warm_up: ResMut<WarmUp>,
    mut pictures: ResMut<ItemPictures>,
    mut images: ResMut<Assets<Image>>,
) {
    let drawing = !batches.is_empty();
    if warm_up.0.is_empty() || !may_ask(*step, *session, compiling.0, drawing, &pictures) {
        return;
    }
    if let Some((look, pixels)) = warm_up.0.pop_front() {
        pictures.picture(look, pixels, &mut images);
    }
}

/// Whether the next look may be asked for now.
fn may_ask(
    step: LoadingStep,
    session: Session,
    compiling: usize,
    drawing: bool,
    pictures: &ItemPictures,
) -> bool {
    step != LoadingStep::Starting
        && session.is_playing()
        && compiling == 0
        && !drawing
        && pictures.waiting.is_empty()
}

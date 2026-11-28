//! Documents spawned on `Startup` are built a few a frame afterwards, so the
//! first frame builds only what it shows (the loading screen) and no one
//! frame builds every screen. Changes by id to a document not yet built wait
//! for it (`change::apply_changes`). See `docs/context/client/dom.md`.

use bevy::platform::time::Instant;
use bevy::prelude::*;

use super::build::{BuildWith, NewDocument, build_document};
use super::parts::Document;

/// On a document spawned on `Startup` that the first frame shows, so it is
/// built at once (the loading screen).
#[derive(Component, Clone, Copy, Debug)]
pub struct BuildAtOnce;

/// On a document waiting its turn to be built. While any wait, the loading
/// screen stays on `Starting`.
#[derive(Component, Clone, Copy, Debug)]
pub struct BuildLater;

/// Whether documents spawned on `Startup` wait (on; other modules' tests of
/// their markup turn it off, to build theirs in the first frame).
#[derive(Resource, Clone, Copy, Debug)]
pub(crate) struct StartupDocumentsLater(pub bool);

impl Default for StartupDocumentsLater {
    fn default() -> Self {
        Self(true)
    }
}

/// How many wait to be built this frame: doubling while the game's own work
/// in a frame (`First` to `Last`, not drawing, nor a browser holding back a
/// hidden page) is quick, halving while it is slow, so a browser's heavy
/// frames build one or two and a quick start builds them all in a few frames.
#[derive(Resource, Debug)]
pub(super) struct Pace {
    count: usize,
    /// When this frame's work began, and how long the last one's took.
    began: Option<Instant>,
    work: f32,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            count: 1,
            began: None,
            work: 0.0,
        }
    }
}

/// Frames whose work is quicker than this build twice as many the next;
/// slower than `SLOW`, half as many.
const QUICK: f32 = 1.0 / 30.0;
const SLOW: f32 = 1.0 / 10.0;
const MOST_A_FRAME: usize = 16;

impl Pace {
    fn after(count: usize, work: f32) -> usize {
        if work < QUICK {
            (count * 2).min(MOST_A_FRAME)
        } else if work > SLOW {
            (count / 2).max(1)
        } else {
            count
        }
    }
}

/// `First`: the frame's work begins.
pub(super) fn begin_work(mut pace: ResMut<Pace>, waiting: Query<(), With<BuildLater>>) {
    if !waiting.is_empty() {
        pace.began = Some(Instant::now());
    }
}

/// `Last`: how long the frame's work took.
pub(super) fn end_work(mut pace: ResMut<Pace>) {
    if let Some(began) = pace.began.take() {
        pace.work = began.elapsed().as_secs_f32();
    }
}

/// `PostStartup`: every document spawned on `Startup` and not wanted at once
/// waits its turn.
pub(super) fn leave_for_later(
    documents: Query<Entity, (With<Document>, Without<BuildAtOnce>)>,
    later: Res<StartupDocumentsLater>,
    mut commands: Commands,
) {
    if !later.0 {
        return;
    }
    for document in &documents {
        commands.entity(document).insert(BuildLater);
    }
}

/// Builds the next few waiting, in the order spawned, from the second
/// frame: the first builds only what it shows.
pub(super) fn build_later(
    mut with: BuildWith,
    waiting: Query<NewDocument, With<BuildLater>>,
    mut pace: ResMut<Pace>,
    mut first_done: Local<bool>,
) {
    if !std::mem::replace(&mut *first_done, true) || waiting.is_empty() {
        return;
    }
    pace.count = Pace::after(pace.count, pace.work);
    let mut next: Vec<_> = waiting.iter().collect();
    next.sort_by_key(|(root, ..)| *root);
    for document in next.into_iter().take(pace.count) {
        with.commands.entity(document.0).remove::<BuildLater>();
        build_document(&mut with, document);
    }
}

#[cfg(test)]
mod tests;

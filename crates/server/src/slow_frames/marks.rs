//! Timestamps along each server frame, so a slow frame's warning can say
//! where the time went: the server's own `Update` (and its slowest group of
//! systems), Bevy's other schedules, or between frames (the run loop
//! sleeping, or the thread waiting for a core). Only a few `Instant`s a
//! frame: no system is timed on its own.

use std::time::{Duration, Instant};

use bevy::prelude::*;

/// One finished frame, from `First` to the end of `Last`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    /// From the start of `First` to the end of `Last`.
    pub(crate) work: Duration,
    /// The server's own `Update` chain.
    pub(crate) update: Duration,
    /// The slowest group in `Update`, and its time.
    pub(crate) slowest: (&'static str, Duration),
    /// When `Last` ended.
    pub(crate) end: Instant,
}

/// This frame's marks so far and the last finished frame.
#[derive(Resource, Default)]
pub(crate) struct FrameMarks {
    start: Option<Instant>,
    mark: Option<Instant>,
    update: Duration,
    slowest: (&'static str, Duration),
    /// The frame before this one, once one has finished.
    pub(crate) last: Option<Frame>,
}

impl FrameMarks {
    /// When this frame started (`First`).
    pub(crate) fn start(&self) -> Option<Instant> {
        self.start
    }
}

/// At the start of `First`, before Bevy's time.
pub(crate) fn begin_frame(mut marks: ResMut<FrameMarks>) {
    marks.start = Some(Instant::now());
}

/// First in `Update`'s chain.
pub(crate) fn open_update(mut marks: ResMut<FrameMarks>) {
    marks.mark = Some(Instant::now());
    marks.update = Duration::ZERO;
    marks.slowest = ("", Duration::ZERO);
}

/// A system closing the group of `Update` systems before it, named `name`.
pub(crate) fn close_group(name: &'static str) -> impl FnMut(ResMut<FrameMarks>) {
    move |mut marks: ResMut<FrameMarks>| {
        let now = Instant::now();
        let Some(mark) = marks.mark else {
            return;
        };
        let took = now - mark;
        marks.update += took;
        if took >= marks.slowest.1 {
            marks.slowest = (name, took);
        }
        marks.mark = Some(now);
    }
}

/// At the end of `Last`: the frame is kept as the last one.
pub(crate) fn end_frame(mut marks: ResMut<FrameMarks>) {
    let end = Instant::now();
    if let Some(start) = marks.start {
        marks.last = Some(Frame {
            work: end - start,
            update: marks.update,
            slowest: marks.slowest,
            end,
        });
    }
    marks.mark = None;
    marks.update = Duration::ZERO;
    marks.slowest = ("", Duration::ZERO);
}

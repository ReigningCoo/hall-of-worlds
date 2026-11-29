//! The bars open, in stack order, and taking what modules ask.

use bevy::prelude::*;
use shared::id::Id;

use super::markup::spawn_bar;
use crate::common::{ProgressAsk, ProgressFill};

/// One bar.
pub(super) struct Bar {
    pub key: String,
    /// Its document's own id, for its ids (`progress#<id>/bar`).
    pub id: Id,
    pub document: Entity,
    pub text: String,
    pub fill: ProgressFill,
    /// When it began to fade out, in `Time` seconds.
    pub going: Option<f64>,
    /// Where its top shows now, in interface pixels (`None`: not placed yet).
    pub top: Option<f32>,
    /// What was last set on it: its share, its words.
    pub shown_share: Option<f32>,
    pub shown_text: Option<String>,
}

impl Bar {
    /// How full it is at `now`.
    pub fn share(&self, now: f64) -> f32 {
        match self.fill {
            ProgressFill::Timed { started, ends } if ends > started => {
                ((now - started) / (ends - started)).clamp(0.0, 1.0) as f32
            }
            ProgressFill::Timed { .. } => 1.0,
            ProgressFill::Share(share) => share.clamp(0.0, 1.0),
        }
    }
}

/// Every bar open or fading, top first.
#[derive(Resource, Default)]
pub(super) struct Bars {
    pub open: Vec<Bar>,
    /// How many bars have been opened, for each new one's id.
    opened: u64,
}

impl Bars {
    pub fn by_key(&mut self, key: &str) -> Option<&mut Bar> {
        self.open.iter_mut().find(|bar| bar.key == key)
    }

    /// Takes one ask at `now`; a new bar's document is spawned by `spawn`.
    pub fn take(&mut self, ask: ProgressAsk, now: f64, spawn: impl FnOnce(Id) -> Entity) {
        match ask {
            ProgressAsk::Open { key, text, fill } => match self.by_key(&key) {
                Some(bar) => {
                    (bar.text, bar.fill, bar.going) = (text, fill, None);
                }
                None => {
                    self.opened += 1;
                    let id = Id::stand_in(self.opened);
                    self.open.push(Bar {
                        key,
                        id,
                        document: spawn(id),
                        text,
                        fill,
                        going: None,
                        top: None,
                        shown_share: None,
                        shown_text: None,
                    });
                }
            },
            ProgressAsk::Fill { key, share } => {
                if let Some(bar) = self.by_key(&key).filter(|bar| bar.going.is_none()) {
                    bar.fill = ProgressFill::Share(share);
                }
            }
            ProgressAsk::Finish(key) => {
                if let Some(bar) = self.by_key(&key).filter(|bar| bar.going.is_none()) {
                    (bar.fill, bar.going) = (ProgressFill::Share(1.0), Some(now));
                }
            }
            ProgressAsk::Cancel(key) => {
                if let Some(bar) = self.by_key(&key).filter(|bar| bar.going.is_none()) {
                    bar.fill = ProgressFill::Share(bar.share(now));
                    bar.going = Some(now);
                }
            }
        }
    }
}

pub(super) fn take_asks(
    mut asks: MessageReader<ProgressAsk>,
    time: Res<Time>,
    mut bars: ResMut<Bars>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    for ask in asks.read() {
        bars.take(ask.clone(), now, |id| spawn_bar(&mut commands, id));
    }
}

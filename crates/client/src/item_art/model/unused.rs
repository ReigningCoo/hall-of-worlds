//! Dropping the models nothing shows any more, and with them their meshes on the
//! graphics card. Everything showing a model holds a clone of its `TokenModel`, so one
//! only `CreatureModels` holds is on no creature, body or change of shape.

use std::sync::Arc;
use std::time::Duration;

use bevy::prelude::*;

use super::CreatureModels;
use crate::common::TokenModel;

/// How long a model nothing shows is kept, so someone who steps out of sight and back
/// isn't built again.
const KEPT_FOR: Duration = Duration::from_secs(60);

/// How often to look for models nothing shows.
pub(in crate::item_art) const LOOK_EVERY: Duration = Duration::from_secs(5);

/// A model, and since when nothing has shown it.
pub(super) struct Kept {
    pub(super) model: TokenModel,
    unused: Option<Duration>,
}

impl Kept {
    pub(super) fn new(model: TokenModel) -> Self {
        Self {
            model,
            unused: None,
        }
    }
}

impl CreatureModels {
    /// Forgets the models nothing has shown for `KEPT_FOR`, at `now`. Their meshes and
    /// materials go with the last handles to them.
    pub(super) fn drop_unused(&mut self, now: Duration) {
        self.built.retain(|_, kept| {
            // An `Arc` counts its clones: the one kept here is the last.
            if Arc::strong_count(&kept.model.0) > 1 {
                kept.unused = None;
                return true;
            }
            let since = *kept.unused.get_or_insert(now);
            now.saturating_sub(since) < KEPT_FOR
        });
    }
}

/// Every `LOOK_EVERY`: drops the models nothing has shown for a while.
pub(in crate::item_art) fn drop_unused_models(
    time: Res<Time<Real>>,
    mut models: ResMut<CreatureModels>,
) {
    models.drop_unused(time.elapsed());
}

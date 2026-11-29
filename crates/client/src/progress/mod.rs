//! Progress bars: the one standard way for any module to show something
//! taking a while ("Changing clothes", "Picking Sage"). Bars stack downward
//! from the top middle, under the bar of timed effects, each with words over
//! it saying what is being done; a finished one fades out over a second and
//! those below slide up. Modules ask through `common::ProgressAsk`.
//! See `docs/context/client/progress.md`.

mod bars;
#[cfg(feature = "debug-api")]
mod debug_api;
mod fade;
mod markup;
mod show;

use bevy::prelude::*;

use crate::common::{ProgressAsk, ProgressStack};
use crate::dom::BuildDocuments;

/// Progress bars.
pub struct ProgressPlugin;

impl Plugin for ProgressPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bars::Bars>()
            .init_resource::<ProgressStack>()
            .add_message::<ProgressAsk>()
            .add_systems(
                PostUpdate,
                (bars::take_asks, show::show_bars)
                    .chain()
                    .before(BuildDocuments),
            )
            .add_systems(PostUpdate, fade::fade_bars.after(BuildDocuments));
        #[cfg(feature = "debug-api")]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod tests;

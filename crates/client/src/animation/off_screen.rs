//! Which models nothing draws: `apply::animate` goes on with their walks and
//! actions, so they are right when they come into view, but doesn't write
//! them into their joints, which would have every joint placed again.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

/// Reads what the camera and the lights drew of each model last frame.
#[derive(SystemParam)]
pub(super) struct OffScreen<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    pieces: Query<'w, 's, (&'static InheritedVisibility, &'static ViewVisibility), With<Mesh3d>>,
}

impl OffScreen<'_, '_> {
    /// Whether the model on this anchor is outside every view, its shadow
    /// too. Not one that is hidden (`Visibility`) or only just built: it may
    /// be shown this very frame, and must then stand as it should.
    pub(super) fn has(&self, anchor: Entity) -> bool {
        let Ok(children) = self.children.get(anchor) else {
            return false;
        };
        let mut pieces = children
            .into_iter()
            .filter_map(|&piece| self.pieces.get(piece).ok())
            .peekable();
        pieces.peek().is_some() && pieces.all(|(shown, drawn)| shown.get() && !drawn.get())
    }
}

#[cfg(test)]
mod tests;

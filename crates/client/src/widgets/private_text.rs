//! Words that are only to be seen, never told: the account's email address.

use bevy::prelude::*;

/// On a `Text` whose words the debug API never answers with
/// (`client.ui.list`, `client.ui.get`).
#[derive(Component, Clone, Copy, Debug)]
pub struct PrivateText;

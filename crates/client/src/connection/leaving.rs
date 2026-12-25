//! What is over when a connection ends, another character is played or the
//! player goes back to the startup menu, told as events the modules that keep
//! something observe: so each says once, where it adds its resources, when
//! they are forgotten (`ForgetOn`), whatever way it came about. Observers run
//! between systems, before any module reads the new character's messages.
//! Connecting again as the same character sends only `ConnectionGone` and
//! `Welcomed`.

use bevy::ecs::component::Mutable;
use bevy::prelude::*;

/// The connection has ended, however it did: lost, refused, logged out, or to
/// log in as another user. Nothing asked of the server will be answered, and
/// what it was timing has stopped.
#[derive(Event, Clone, Copy, Debug)]
pub struct ConnectionGone;

/// Another character is being played than the last one (`CurrentCharacter`),
/// on this server or another: what was kept for the last one goes. Not sent
/// for the first of the run, with nothing to forget.
#[derive(Event, Clone, Copy, Debug)]
pub struct OtherCharacter;

/// The server has welcomed the player: joining, connecting again, moved to
/// another world, or another character. Sent once `DebugTools` and
/// `ServerClock` are the new ones', before the `Welcome` is read elsewhere.
#[derive(Event, Clone, Copy, Debug)]
pub struct Welcomed;

/// Back at the startup menu.
#[derive(Event, Clone, Copy, Debug)]
pub struct BackAtStart;

/// A resource kept with an open panel, whose document goes with it.
pub trait KeepsPanel: Resource<Mutability = Mutable> + Default {
    /// The open panel's document, if it is open.
    fn document(&self) -> Option<Entity>;
}

/// Saying what is forgotten when.
pub trait ForgetOn {
    /// `T` starts afresh on the event `E`.
    fn forget_on<E: Event, T: Resource<Mutability = Mutable> + Default>(&mut self) -> &mut Self;

    /// `T` starts afresh on playing another character, its panel closed.
    fn forget_panel<T: KeepsPanel>(&mut self) -> &mut Self;
}

impl ForgetOn for App {
    fn forget_on<E: Event, T: Resource<Mutability = Mutable> + Default>(&mut self) -> &mut Self {
        self.add_observer(forget::<E, T>)
    }

    fn forget_panel<T: KeepsPanel>(&mut self) -> &mut Self {
        self.add_observer(close_and_forget::<T>)
    }
}

fn forget<E: Event, T: Resource<Mutability = Mutable> + Default>(_: On<E>, mut kept: ResMut<T>) {
    *kept = T::default();
}

fn close_and_forget<T: KeepsPanel>(
    _: On<OtherCharacter>,
    mut kept: ResMut<T>,
    mut commands: Commands,
) {
    if let Some(document) = kept.document() {
        commands.entity(document).try_despawn();
    }
    *kept = T::default();
}

#[cfg(test)]
mod tests;

//! The notes the synthesizer has been asked for and not yet told to let go,
//! so that those still held can be started again when the music comes back
//! from silence (`decoder`), the drone above all: it is started once a tune.

use super::stream::MusicEvent;

/// Every note on with no note off since, in the order they came.
#[derive(Default)]
pub(super) struct Held(Vec<MusicEvent>);

impl Held {
    /// Takes in an event on its way to the synthesizer.
    pub fn follow(&mut self, event: &MusicEvent) {
        match (event.command, event.data1, event.data2) {
            (0x90, key, 1..) => {
                self.let_go(event.channel, key);
                self.0.push(*event);
            }
            (0x80, key, _) | (0x90, key, 0) => self.let_go(event.channel, key),
            // All sound off, all notes off.
            (0xB0, 120 | 123, _) => self.0.retain(|held| held.channel != event.channel),
            _ => {}
        }
    }

    pub fn notes(&self) -> &[MusicEvent] {
        &self.0
    }

    fn let_go(&mut self, channel: u8, key: u8) {
        self.0
            .retain(|held| (held.channel, held.data1) != (channel, key));
    }
}

#[cfg(test)]
mod tests;

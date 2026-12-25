//! A value going steadily from one to another by the shaders' own clock
//! (`assets/shaders/ease.wesl`), so a material using it is written when it
//! sets off and when it arrives, never every frame.

use bevy::prelude::*;

/// Bevy's shader clock starts again this often, in seconds.
const HOUR: f32 = 3600.0;

/// `now` is always `Time::elapsed_secs_wrapped`, as the shaders' is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ease {
    from: f32,
    to: f32,
    start: f32,
    length: f32,
}

/// How long ago `start` was.
pub(super) fn since(start: f32, now: f32) -> f32 {
    (now - start).rem_euclid(HOUR)
}

impl Ease {
    /// Staying at `value`.
    pub(super) fn still(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: 0.0,
            length: 0.0,
        }
    }

    /// From wherever it is now to `to`, in `length` seconds. Unchanged if it
    /// is going there already.
    pub(super) fn towards(self, to: f32, now: f32, length: f32) -> Self {
        if self.to == to {
            return self;
        }
        Self {
            from: self.at(now),
            to,
            start: now,
            length,
        }
    }

    pub(super) fn at(&self, now: f32) -> f32 {
        if self.length <= 0.0 {
            return self.to;
        }
        let along = (since(self.start, now) / self.length).min(1.0);
        self.from + (self.to - self.from) * along
    }

    /// Whether it stays at `value`.
    pub(super) fn stays_at(&self, value: f32) -> bool {
        *self == Self::still(value)
    }

    /// Itself, or still once it has arrived.
    pub(super) fn settled(self, now: f32) -> Self {
        if self.length > 0.0 && since(self.start, now) >= self.length {
            Self::still(self.to)
        } else {
            self
        }
    }

    /// As the shaders take it.
    pub(super) fn uniform(&self) -> Vec4 {
        Vec4::new(self.from, self.to, self.start, self.length)
    }
}

#[cfg(test)]
mod tests;

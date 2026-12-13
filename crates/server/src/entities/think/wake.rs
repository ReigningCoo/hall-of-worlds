//! `Wake`: what makes a mob think before its timer is up.

/// Something that makes a mob think at once (the budget allowing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wake {
    /// Someone more is in view, or someone came nearer (`Glance`).
    Sensed,
    /// It was harmed.
    Harmed,
    /// It heard an alarm call or a noise, or saw its band or an ally harmed.
    Alarm,
    /// The one it had in its sights is gone: dead, or out of the level.
    TargetGone,
    /// It can't shoot any more: out of ammunition, or its sidearm drawn.
    AmmoOut,
    /// What it was doing is done or changed in its turn.
    Done,
}

impl Wake {
    /// What it is called in Inspect.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Sensed => "sensed someone",
            Self::Harmed => "harmed",
            Self::Alarm => "alarm",
            Self::TargetGone => "target gone",
            Self::AmmoOut => "ammunition out",
            Self::Done => "done",
        }
    }
}

impl super::super::Mob {
    /// Something to think about at once. Harmed, it also thinks of drinking
    /// and casting at its next turn, whenever it last did.
    pub(in crate::entities) fn wake(&mut self, why: Wake) {
        self.think.wake(why);
        if why == Wake::Harmed {
            self.fight.cast.next_think = 0;
            self.fight.drink.next_think = 0;
        }
    }
}

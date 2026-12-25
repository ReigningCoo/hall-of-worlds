//! Following a run through the server's answers, for every crafting panel:
//! it goes on while runs land with more left, and ends when the last one
//! lands, when it is called off (moving, harm, Stop or Esc), when it comes
//! to nothing (`Landed::Fizzled`: what it works on changed meanwhile), when
//! the server never starts it, or with the session or the player's life. Ending without the
//! player asking is said in a notice.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::ability::Ability;
use shared::protocol::{ClientMessage, Landed, ServerMessage};

use super::Running;
use super::made_plan::Plan;
use crate::common::TimeFree;
use crate::connection::{FromServer, ToServer};
use crate::notices::Notify;

/// What a notice says when a run ends without the player asking.
pub const STOPPED: &str = "The work stopped: something it needs is no longer there.";

/// What the server says of the player's own runs.
#[derive(SystemParam)]
pub struct RunNews<'w, 's> {
    from_server: MessageReader<'w, 's, FromServer>,
    time: Res<'w, Time>,
    notify: MessageWriter<'w, Notify>,
    free: Res<'w, TimeFree>,
    to_server: MessageWriter<'w, ToServer>,
}

impl RunNews<'_, '_> {
    /// `running`, a run of `ability`, after what the server has said since:
    /// `None` if nothing changed, else what it is now (nothing once over).
    /// `landed` is given each run that lands with what it made (what one
    /// makes, where the server doesn't say), and says how many are left if it
    /// was this craft's.
    pub fn follow<P: Clone + Plan>(
        &mut self,
        running: Option<&Running<P>>,
        ability: Ability,
        mut landed: impl FnMut(&Landed, Option<&P>) -> Option<u32>,
    ) -> Option<Option<Running<P>>> {
        let now = self.time.elapsed_secs_f64();
        let Some(mut run) = running.cloned() else {
            // Said before a run is asked for: none of its business.
            self.from_server.clear();
            return None;
        };
        let mut changed = false;
        for FromServer(message) in self.from_server.read() {
            match step(&mut run, message, (ability, now), &mut landed) {
                Step::Nothing => {}
                Step::On => changed = true,
                Step::Over => return Some(None),
                Step::Stopped => return Some(self.stopped()),
            }
        }
        if run.given_up(now, self.free.0) {
            // Nor may it begin later, unseen.
            (self.to_server).write(ToServer(ClientMessage::WithdrawAbility));
            return Some(self.stopped());
        }
        changed.then_some(Some(run))
    }

    fn stopped<P>(&mut self) -> Option<Running<P>> {
        self.notify.write(Notify(STOPPED.to_owned()));
        None
    }
}

/// What one message does to a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Nothing,
    On,
    /// Its last run landed, it was called off, or the session is a new one.
    Over,
    /// It came to nothing.
    Stopped,
}

pub(super) fn step<P: Plan>(
    run: &mut Running<P>,
    message: &ServerMessage,
    (ability, now): (Ability, f64),
    landed: &mut impl FnMut(&Landed, Option<&P>) -> Option<u32>,
) -> Step {
    match message {
        ServerMessage::Welcome { .. } | ServerMessage::Killed { .. } => Step::Over,
        ServerMessage::AbilityStarted {
            who: None,
            ability: started,
            ..
        } if *started == ability => {
            run.started = true;
            Step::On
        }
        // Said just before its run lands.
        ServerMessage::Made(item) => match P::made(item) {
            Some(made) => {
                run.planned = Some(made);
                Step::On
            }
            None => Step::Nothing,
        },
        ServerMessage::AbilityLanded {
            who: None,
            landed: how,
            ..
        } => match how {
            Landed::Cancelled => Step::Over,
            Landed::Fizzled if run.started => Step::Stopped,
            _ => match landed(how, run.planned.as_ref()) {
                None => Step::Nothing,
                Some(0) => Step::Over,
                Some(_) => {
                    // The next run is asked for by the server itself.
                    (run.started, run.asked) = (false, now);
                    Step::On
                }
            },
        },
        _ => Step::Nothing,
    }
}

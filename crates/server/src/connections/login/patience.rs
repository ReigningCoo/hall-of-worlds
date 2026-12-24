//! How long a client may take before it is playing, and how often it may try
//! to log in. Generous for people (reading the login screen, a provider's
//! website, making a character), while a connection nobody is using is let go.
//! Never for the embedded server's own player.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::ServerMessage;

use super::super::{Client, Phase};

const MINUTE: u64 = 60 * ACTION_TICKS_PER_SECOND as u64;

/// How long a client may take to say hello.
const GREET_WITHIN: u64 = MINUTE;

/// How long it may do nothing on the login screen.
const CHOOSE_LOGIN_WITHIN: u64 = 5 * MINUTE;

/// How long a login on a provider's website may take: the player's 10 minutes
/// there (`oidc::pending`), the receipt's 60 seconds, and some to spare.
const LOG_IN_WITHIN: u64 = 13 * MINUTE;

/// How long it may do nothing while choosing or making a character.
const CHOOSE_CHARACTER_WITHIN: u64 = 60 * MINUTE;

/// How often one connection may try to log in.
const MOST_TRIES: u8 = 20;

/// How far a client has got with logging in.
#[derive(Default)]
pub(crate) struct LoginUnderWay {
    /// The login it began on a provider's website, by its state (`oidc`).
    pub(super) state: Option<String>,
    /// When it connected or was last heard, in action ticks; `None` until its
    /// first tick.
    heard: Option<u64>,
    tries: u8,
}

impl LoginUnderWay {
    /// Something was heard from it, or its login on a website ended.
    pub(crate) fn heard(&mut self, now: u64) {
        self.heard = Some(now);
    }
}

impl Client {
    /// Counts a try at logging in: `false` if it has had too many and should go.
    pub(super) fn may_try_login(&mut self) -> bool {
        self.login.tries = self.login.tries.saturating_add(1);
        let may = self.login.tries <= MOST_TRIES;
        if !may {
            info!("A client was let go: too many tries at logging in");
            let reason = "too many tries at logging in: connect again later";
            self.link.send(&ServerMessage::Refused(reason.into()));
        }
        may
    }

    /// Whether a client not playing yet may stay at tick `now`; told why if not.
    pub(in crate::connections) fn may_wait(&mut self, now: u64) -> bool {
        let within = match self.phase {
            _ if self.host => return true,
            Phase::Joining | Phase::Playing => return true,
            Phase::Greeting => GREET_WITHIN,
            Phase::LoggingIn if self.login.state.is_some() => LOG_IN_WITHIN,
            Phase::LoggingIn => CHOOSE_LOGIN_WITHIN,
            Phase::Choosing => CHOOSE_CHARACTER_WITHIN,
        };
        let heard = *self.login.heard.get_or_insert(now);
        if now.saturating_sub(heard) < within {
            return true;
        }
        info!("A client was let go: {:?} for too long", self.phase);
        let reason = "nothing was done for too long before playing: connect again";
        self.link.send(&ServerMessage::Refused(reason.into()));
        false
    }
}

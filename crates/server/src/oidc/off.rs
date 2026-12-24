//! `Logins` without the `listen` feature: no port for providers to send players
//! back to, so nobody logs in through one. It can never be made (`Infallible`),
//! so the server never has it as a resource, and its methods, kept so the
//! game's login code builds the same, are never called.

use std::convert::Infallible;

use bevy::prelude::*;
use shared::protocol::{ComeBack, LoginMethod, LoginReceipt};

use super::{Begun, Finished, Membership, TurnedDown};
use crate::accounts::{AccountId, DiscordKey, EmailKey};

/// Stands in for the networked server's `Logins`.
#[derive(Resource, Clone)]
pub struct Logins(Infallible);

impl Logins {
    pub fn discord_only(&self) -> bool {
        match self.0 {}
    }

    pub fn requires_member(&self) -> bool {
        match self.0 {}
    }

    pub(crate) fn ask_member(&self, _user: u64) {
        match self.0 {}
    }

    pub(crate) fn member_answers(&self) -> Vec<(u64, Membership)> {
        match self.0 {}
    }

    pub(crate) fn methods(&self) -> Vec<LoginMethod> {
        match self.0 {}
    }

    pub(crate) fn address(&self) -> &str {
        match self.0 {}
    }

    pub(crate) fn begin(&self, _name: &str, _back: ComeBack) -> Result<Begun, String> {
        match self.0 {}
    }

    pub(crate) fn has_discord(&self) -> bool {
        match self.0 {}
    }

    pub(crate) fn begin_link(&self, _account: AccountId, _back: ComeBack) -> Result<Begun, String> {
        match self.0 {}
    }

    pub(crate) fn forget(&self, _state: &str) {
        match self.0 {}
    }

    pub(crate) fn redeem(&self, _receipt: &LoginReceipt, _state: &str) -> Option<Finished> {
        match self.0 {}
    }

    pub(crate) fn turned_down(&self) -> Vec<TurnedDown> {
        match self.0 {}
    }

    pub(crate) fn email_key(&self, _email: &str) -> EmailKey {
        match self.0 {}
    }

    pub(crate) fn discord_key(&self, _user: u64) -> DiscordKey {
        match self.0 {}
    }
}

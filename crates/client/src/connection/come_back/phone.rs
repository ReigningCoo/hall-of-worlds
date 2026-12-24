//! The phone apps have no way back yet: `barred` keeps providers from being
//! offered, so nothing is ever opened.

use shared::protocol::{ComeBack, LoginReceipt};

pub(super) enum Way {}

impl Way {
    pub(super) fn open() -> Result<(Self, ComeBack), String> {
        Err("logging in with an account isn't possible in this app yet".into())
    }

    pub(super) fn expect(&mut self, _state: &str) {
        match *self {}
    }

    pub(super) fn receipt(&self) -> Option<LoginReceipt> {
        match *self {}
    }
}

//! On phones: the server's page opens the app's own address
//! (`shared::protocol::APP_SCHEME`) with the receipt, which the device hands
//! to the game (`common`'s `browser/app_address.rs`). Any app or page can open
//! such an address, so only one with the login's own state counts.

use shared::protocol::{ComeBack, LoginReceipt};

use super::receipt_in::receipt_in_app_address;
use crate::common::browser::app_address::take_app_addresses;

#[derive(Default)]
pub(super) struct Way {
    /// The login's state, once the server has given it.
    state: Option<String>,
}

impl Way {
    pub(super) fn open() -> Result<(Self, ComeBack), String> {
        // Whatever came before is not for this login.
        take_app_addresses();
        Ok((Self::default(), ComeBack::App))
    }

    pub(super) fn expect(&mut self, state: &str) {
        self.state = Some(state.to_owned());
    }

    pub(super) fn receipt(&self) -> Option<LoginReceipt> {
        let state = self.state.as_deref()?;
        let addresses = take_app_addresses();
        addresses
            .iter()
            .find_map(|address| receipt_in_app_address(address, state))
    }
}

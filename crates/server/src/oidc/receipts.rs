//! Logins finished on a provider's website, each waiting under its receipt
//! for the game that began it (`ClientMessage::FinishLogin`): the browser
//! takes the receipt to the game on its own device (`callback`), so a login
//! is only finished there.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use shared::protocol::LoginReceipt;

use super::Finished;
use super::pending::random_bytes;

/// How long the game has to finish a login with its receipt.
pub(super) const FINISH_WITHIN: Duration = Duration::from_secs(60);

/// The logins waiting to be finished, by receipt, and since when.
#[derive(Default)]
pub(super) struct Receipts(HashMap<LoginReceipt, (Finished, Instant)>);

impl Receipts {
    /// Keeps a login for its game, under a new receipt. Ones that ran out are
    /// forgotten. An error if secure randomness fails.
    pub(super) fn keep(
        &mut self,
        finished: Finished,
        now: Instant,
    ) -> Result<LoginReceipt, String> {
        self.0
            .retain(|_, (_, since)| now.duration_since(*since) < FINISH_WITHIN);
        let receipt = LoginReceipt(random_bytes()?);
        self.0.insert(receipt, (finished, now));
        Ok(receipt)
    }

    /// The login with this receipt, if it was begun with `state` and hasn't
    /// run out. A receipt is only good once, whoever brings it.
    pub(super) fn take(
        &mut self,
        receipt: &LoginReceipt,
        state: &str,
        now: Instant,
    ) -> Option<Finished> {
        let (finished, since) = self.0.remove(receipt)?;
        let good = finished.state == state && now.duration_since(since) < FINISH_WITHIN;
        good.then_some(finished)
    }

    /// Forgets the login begun with `state`: its player gave up on it.
    pub(super) fn forget(&mut self, state: &str) {
        self.0.retain(|_, (finished, _)| finished.state != state);
    }
}

#[cfg(test)]
mod tests;

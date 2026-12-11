//! `/claim <code>`: a networked server with no Owner claimed by the code it
//! made (`roles::claim`). Anything but the right code is answered as an
//! unknown command, so nobody learns whether a claim is open. The code is
//! never told back or logged.

use bevy::prelude::*;
use shared::chat::SystemLine;

use super::ask::tell;
use crate::accounts::Accounts;
use crate::connections::Client;
use crate::storage::now;

/// Tries the claim: the speaker becomes the Owner at once (`refresh_roles`
/// tells them, once messages are read) and is told so. `false` if gone.
pub(super) fn claim(client: &mut Client, code: &str, accounts: &mut Accounts) -> bool {
    let Some(account) = client.account else {
        return tell(client, SystemLine::UnknownCommand);
    };
    let guest = match accounts.account(&account) {
        Ok(save) => save.guest,
        Err(error) => return client.refuse_for_saves(&error),
    };
    let line = match accounts.roles.try_claim(account, guest, code, now()) {
        None => SystemLine::UnknownCommand,
        Some(Ok(())) => {
            info!("Account {} claimed the server: it is the Owner", account.0);
            SystemLine::Claimed
        }
        Some(Err(_)) if guest => SystemLine::ClaimGuest,
        Some(Err(error)) => {
            warn!("Account {} couldn't claim the server: {error}", account.0);
            SystemLine::UnknownCommand
        }
    };
    tell(client, line)
}

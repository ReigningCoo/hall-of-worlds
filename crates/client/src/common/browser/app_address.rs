//! Phones: the addresses that opened the app
//! (`shared::protocol::APP_SCHEME`), which is how a login on a provider's
//! page comes back (`connection`'s `come_back`). They wait here from whichever
//! thread the device gives them on. Any app or page can open one, so few and
//! only short ones are kept, and whoever takes them checks them. They hold a
//! login's receipt: never log one.

use std::sync::Mutex;

/// The most that wait to be taken.
const MOST: usize = 8;

/// The longest that is kept, in bytes: more than a login's needs.
const LONGEST: usize = 1024;

static CAME: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// This address opened the app.
pub(crate) fn app_opened_at(address: String) {
    let mut came = CAME.lock().expect("never poisoned");
    if address.len() <= LONGEST {
        // The oldest makes way, as nobody took it.
        if came.len() == MOST {
            came.remove(0);
        }
        came.push(address);
    }
}

/// The addresses that opened the app since last asked, oldest first.
pub(crate) fn take_app_addresses() -> Vec<String> {
    std::mem::take(&mut *CAME.lock().expect("never poisoned"))
}

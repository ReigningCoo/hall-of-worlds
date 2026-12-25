//! Guests who have only just come: kept in memory until they make a character,
//! so that someone who looks at the server and leaves is never saved.

use super::{AccountId, Accounts, LoginKey, LoginSave};
use crate::saves::{Save, SaveKey};

impl Accounts {
    /// Leads this login to a new guest's account, which `save` writes down
    /// with it the first time there is something to keep.
    pub(super) fn add_new_guest(&mut self, key: &LoginKey, id: AccountId) {
        let hash = key.hash();
        self.logins.insert(hash.clone(), id);
        self.new_guests.insert(id, hash);
    }

    /// Writes down the login of a new guest, now that they are being saved.
    pub(super) fn save_new_guest(&mut self, id: &AccountId) {
        if let Some(hash) = self.new_guests.remove(id)
            && let Some(queue) = &self.queue
        {
            let save = LoginSave {
                account: *id,
                expires: None,
            };
            queue.save(SaveKey::Login(hash), Save::Login(save));
        }
    }

    /// Forgets the new guests nobody is connected as.
    pub(crate) fn forget_new_guests(&mut self, connected: impl Fn(AccountId) -> bool) {
        let gone = self.new_guests.extract_if(.., |id, _| !connected(*id));
        for (id, hash) in gone {
            self.logins.remove(&hash);
            self.loaded.remove(&id);
        }
    }
}

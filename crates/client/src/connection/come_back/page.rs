//! In a browser: the server's page, opened in another tab, keeps the receipt
//! in this address's local storage, under the login's own key. It is read and
//! taken away here.

use shared::protocol::{ComeBack, LoginReceipt, receipt_key};

#[derive(Default)]
pub(super) struct Way {
    /// Where the receipt will be, once the login's state is known.
    key: Option<String>,
}

impl Way {
    pub(super) fn open() -> Result<(Self, ComeBack), String> {
        storage().ok_or("this browser keeps no local storage for the game")?;
        Ok((Self::default(), ComeBack::Page))
    }

    pub(super) fn expect(&mut self, state: &str) {
        self.key = Some(receipt_key(state));
    }

    pub(super) fn receipt(&self) -> Option<LoginReceipt> {
        let key = self.key.as_deref()?;
        let storage = storage()?;
        let text = storage.get_item(key).ok().flatten()?;
        let _ = storage.remove_item(key);
        LoginReceipt::from_hex(&text)
    }
}

impl Drop for Way {
    /// One that comes too late is nobody's.
    fn drop(&mut self) {
        if let Some((key, storage)) = self.key.take().zip(storage()) {
            let _ = storage.remove_item(&key);
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

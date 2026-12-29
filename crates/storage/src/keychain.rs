//! Where the key lives between two runs of the app.

use keyring::{Entry, Error};

use crate::key::Key;

/// The name of the key inside the service, as Keychain Access shows it.
const ACCOUNT: &str = "database";

/// The keychain is locked, or the user or the system refused access.
///
/// It is not the same as having no key: asking for the recovery code would not help.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the keychain is locked or refused access")]
pub struct KeychainUnavailable;

/// Lets the tests keep their keys out of the real keychain.
pub trait KeyStore {
    fn load(&self) -> Result<Option<Key>, KeychainUnavailable>;
    /// Replaces the key that was there.
    fn save(&self, key: &Key) -> Result<(), KeychainUnavailable>;
}

/// The login keychain of macOS. It may show a system question, so never use it from `render`.
pub struct Keychain {
    service: String,
}

impl Keychain {
    /// `service` separates the real key from the ones used in development.
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    fn entry(&self) -> Result<Entry, KeychainUnavailable> {
        Entry::new(&self.service, ACCOUNT).map_err(|_| KeychainUnavailable)
    }
}

// The library's errors are dropped on purpose: some of them carry the stored bytes.
impl KeyStore for Keychain {
    fn load(&self) -> Result<Option<Key>, KeychainUnavailable> {
        match self.entry()?.get_secret() {
            // Anything that is not 32 bytes is not a key, so it counts as having none.
            Ok(bytes) => Ok(Key::from_bytes(&bytes)),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(KeychainUnavailable),
        }
    }

    fn save(&self, key: &Key) -> Result<(), KeychainUnavailable> {
        self.entry()?
            .set_secret(key.as_bytes())
            .map_err(|_| KeychainUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run it by hand: `cargo nextest run -p storage --run-ignored only real_keychain`.
    #[test]
    #[ignore = "writes to the real keychain, under a test name that it deletes"]
    fn the_real_keychain_keeps_the_key() {
        let keychain = Keychain::new("aduo-storage-manual-test");
        let entry = keychain.entry().unwrap();
        let _ = entry.delete_credential();
        assert_eq!(keychain.load(), Ok(None));

        let (first, second) = (Key::random().unwrap(), Key::random().unwrap());
        keychain.save(&first).unwrap();
        let loaded_first = keychain.load();
        keychain.save(&second).unwrap();
        let loaded_second = keychain.load();
        entry.delete_credential().unwrap();

        assert_eq!(loaded_first, Ok(Some(first)));
        assert_eq!(loaded_second, Ok(Some(second)));
        assert_eq!(keychain.load(), Ok(None));
    }
}

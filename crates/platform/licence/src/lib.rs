/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.539071
+ Revised: 	2026/12/28 18:44:21.757908
*/

//! The licence, through Clavren, Breren's licence server: which server, product and token keys this
//! build trusts, and what each answer means for the person.
//!
//! The client crate activates, keeps the offline token and checks. What the screen writes is in
//! `bromar-language`, and what stays locked is decided in `bromar-ui-shared`.

mod notice;
#[cfg(feature = "test-support")]
pub mod test_support;

pub use clavren_client::{
    Background, Client, Config, Outcome, TRIAL_WARNING, Temporary, is_virtual_machine,
};
pub use jiff::Timestamp;
pub use notice::{Day, Notice, can_check, failed, notice};

use clavren_client::clock::SystemClock;
use clavren_client::store::{FileStore, Protector};
use clavren_client::transport::HttpTransport;
use clavren_client::trusted_keys;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const SERVER: &str = "https://clavren.breren.com";
/// The product code on the server.
pub const PRODUCT: &str = "bromar";
/// Where to ask for help with a licence.
pub const SUPPORT: &str = "ran.hash@proton.me";
/// The server's public keys: the one in use and the next, so that it can change without locking
/// anyone out.
pub const TOKEN_KEYS: &[(&str, &str)] = &[
    ("v1", "j3nwtuQyGUnpr2MY888Pjx4OM92Zk5hVjNbG1vAamug"),
    ("v2", "ZHQ5452QCdy6syIlT7OfwNQLyPRKw_JB6DWQRkZUe2s"),
];
const FILE: &str = "licence.dat";

/// How the client introduces this program. Without a key it asks for one; the trial, which this
/// computer gets only once, is added with [`Config::with_trial`].
///
/// # Panics
/// Never: a test reads the same keys.
#[must_use]
pub fn config() -> Config {
    let keys = trusted_keys(TOKEN_KEYS).expect("a test reads these same keys");
    Config::new(PRODUCT, keys, env!("CARGO_PKG_VERSION"))
}

/// The client of the person signed in, with its state in the usual place, or in another folder for
/// trying things out.
#[must_use]
pub fn client(config: Config, folder: Option<&Path>) -> Arc<Client> {
    let file = folder.map_or_else(usual_folder, Path::to_owned).join(FILE);
    let store = FileStore::new(file, protector());
    let transport = HttpTransport::new(SERVER);
    Arc::new(Client::new(config, Box::new(store), Box::new(transport), Box::new(SystemClock)))
}

/// Beside the licences of Breren's other programs.
fn usual_folder() -> PathBuf {
    let base = std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    base.join("Breren").join(PRODUCT)
}

#[cfg(windows)]
fn protector() -> Box<dyn Protector> {
    Box::new(clavren_client::Dpapi::new(PRODUCT))
}

#[cfg(not(windows))]
fn protector() -> Box<dyn Protector> {
    Box::new(unprotected::Refusing)
}

/// Bromar is released for Windows only. Elsewhere nothing protects the state yet, and it must never
/// lie in a plain file, so a key cannot be activated there.
#[cfg(not(windows))]
mod unprotected {
    use clavren_client::store::{Protector, StoreError};
    use std::io::{Error, ErrorKind};

    pub struct Refusing;

    impl Protector for Refusing {
        fn protect(&self, _plain: &[u8]) -> Result<Vec<u8>, StoreError> {
            Err(StoreError::Protect(Error::from(ErrorKind::Unsupported)))
        }

        fn unprotect(&self, _protected: &[u8]) -> Result<Vec<u8>, StoreError> {
            Err(StoreError::Unprotect(Error::from(ErrorKind::Unsupported)))
        }
    }
}

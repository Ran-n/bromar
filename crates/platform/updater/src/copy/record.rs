/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:36:59.999900
+ Revised: 	2026/12/28 00:49:49.158324
*/

//! The installed-app record in the Windows registry, as the updater reads and writes it.

use std::path::PathBuf;

use crate::registration::{InstallRecord, RecordValues, UNINSTALL_KEY};
use crate::system::{RecordFields, UninstallEntry};

/// Inno Setup's uninstall entry: the per-user one, or the all-users one the administrator's helper
/// reads.
pub struct WindowsRecord(UninstallEntry);

impl WindowsRecord {
    /// The installer's record for this user, or in a debug build the `BROMAR_UPDATE_RECORD`
    /// override.
    pub fn per_user() -> Self {
        let key = crate::debug::value(crate::debug::RECORD_VAR);
        Self(UninstallEntry::new(key.as_deref().unwrap_or(UNINSTALL_KEY)))
    }

    pub fn all_users() -> Self {
        Self(UninstallEntry::all_users(UNINSTALL_KEY))
    }
}

impl InstallRecord for WindowsRecord {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        self.0.install_location().map_err(|error| error.to_string())
    }

    fn version(&self) -> Result<Option<String>, String> {
        self.0.display_version().map_err(|error| error.to_string())
    }

    fn write(&self, values: &RecordValues) -> Result<(), String> {
        let fields = RecordFields {
            display_name: &values.display_name,
            version: &values.display_version,
            major: values.major,
            minor: values.minor,
        };
        self.0.write(&fields).map_err(|error| error.to_string())
    }
}

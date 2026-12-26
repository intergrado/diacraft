//! A run with settings of its own leaves the Mac's preference store of the app as it found it.
//!
//! AppKit writes the store (`~/Library/Preferences/app.diacraft.plist`: the last folder and size of the Open and Save panels and the like) in the app's domain,
//! whatever `DIACRAFT_CONFIG_DIR` says, and Apple gives no public way to stop it. So a run with that variable reads the store when it starts and puts back what
//! changed when it ends ([`Kept`]). `docs/architecture.md`, "The person's settings", says what is left and how a person protects the store.

// Only the Mac's store reads an export. The tests read one on every system.
#[cfg(any(target_os = "macos", test))]
mod export;
mod kept;
#[cfg(target_os = "macos")]
mod mac_store;

pub use kept::{Kept, Store, Values};
#[cfg(target_os = "macos")]
pub use mac_store::{MacStore, keep_for_this_run};

use std::ffi::OsString;

/// The preference domain a run is to leave as it found it: `bundle`, the identifier of the app's bundle, when `DIACRAFT_CONFIG_DIR` is set, to any value,
/// the empty one too. `None` without the variable, and for a program outside a bundle, which writes no store of the app.
pub fn domain_to_keep(env: &dyn Fn(&str) -> Option<OsString>, bundle: Option<&str>) -> Option<String> {
    env("DIACRAFT_CONFIG_DIR")?;
    bundle.filter(|id| !id.is_empty()).map(str::to_owned)
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/mac_defaults/tests.rs"]
mod tests;

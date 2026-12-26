//! The Mac's preference store of one domain, read and written with the system's `defaults` tool.
//!
//! Apple asks that the store be changed from outside the app with that tool, and writing a value from the program needs `unsafe` code.

use std::process::{Command, Stdio};

use diacraft_engine::shown;
use objc2_foundation::{NSBundle, NSUserDefaults};

use super::export::values_of;
use super::{Kept, Store, Values, domain_to_keep};

/// The system's tool for preference stores, by its full path, so that no other program of that name is run.
const DEFAULTS: &str = "/usr/bin/defaults";

/// The longest an error of the tool is shown, in characters.
const SHOWN_ERROR: usize = 200;

/// The preference store of one domain.
pub struct MacStore {
    domain: String,
}

impl MacStore {
    /// The store of `domain`, an app's bundle identifier.
    pub fn of(domain: &str) -> Self {
        Self { domain: domain.to_owned() }
    }

    /// Runs `defaults` with `verb`, the domain and `rest`, and gives what it prints.
    fn defaults(&self, verb: &str, rest: &[&str]) -> Result<Vec<u8>, String> {
        let output = Command::new(DEFAULTS)
            .arg(verb)
            .arg(&self.domain)
            .args(rest)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("defaults could not be run: {}", shown(&e.to_string(), SHOWN_ERROR)))?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        Err(format!("defaults {verb} failed: {}", shown(String::from_utf8_lossy(&output.stderr).trim_end(), SHOWN_ERROR)))
    }
}

impl Store for MacStore {
    fn values(&self) -> Result<Values, String> {
        // What this program has written is in the store once this returns, so that the tool reads it.
        NSUserDefaults::standardUserDefaults().synchronize();
        values_of(&self.defaults("export", &["-"])?)
    }

    fn write(&self, key: &str, value: &str) -> Result<(), String> {
        self.defaults("write", &[key, value]).map(|_| ())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        self.defaults("delete", &[key]).map(|_| ())
    }
}

/// Reads the app's preference store when this run has settings of its own: what changes is put back when the value is dropped, at the end of the run. `None`
/// when the run keeps none, and when the store cannot be read, which the log says.
pub fn keep_for_this_run() -> Option<Kept<MacStore>> {
    let bundle = NSBundle::mainBundle().bundleIdentifier().map(|id| id.to_string());
    let domain = domain_to_keep(&|name| std::env::var_os(name), bundle.as_deref())?;
    match Kept::of(MacStore::of(&domain)) {
        Ok(kept) => {
            log::info!("the app's preference store is put back when DiaCraft closes");
            Some(kept)
        }
        Err(why) => {
            log::warn!("the app's preference store cannot be read, so this run may change it: {why}");
            None
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/mac_defaults/mac_store/tests.rs"]
mod tests;

//! The language the person's settings name, read without opening a profile.

use std::fs;

use craft_settings::{Location, Probe, Settings, SettingsStore};
use serde::{Deserialize, Serialize};

use super::{read_text, settings_place};
use crate::{MAX_CONFIG_BYTES, too_many_keys};

/// The settings as far as `[interface] language`; every other key of the file is left out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct InterfaceOnly {
    interface: Interface,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Interface {
    language: String,
}

impl Settings for InterfaceOnly {
    const APP_ID: &'static str = "diacraft";
    const SCHEMA_VERSION: u32 = crate::SCHEMA_VERSION;
}

/// The `[interface] language` of the settings at `location`, read with nothing written: no folder is made, and a file that is broken is left where it is. `None` under
/// `DIACRAFT_NO_PREFS`, with no file, with one that is not a regular file, is past the bytes settings may take, is not text or has too many keys, and with no such
/// key.
pub fn interface_language(location: Location, probe: Probe) -> Option<String> {
    let path = settings_place(&location, &probe)?.dir?.join("config.toml");
    let meta = fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_CONFIG_BYTES as u64 {
        return None;
    }
    let text = read_text(&path)?.ok()?;
    if too_many_keys(&text).is_some() {
        return None;
    }
    let (read, _) = SettingsStore::<InterfaceOnly>::read(&craft_settings::OpenOptions::new(location).probe(probe));
    Some(read.interface.language).filter(|language| !language.is_empty())
}

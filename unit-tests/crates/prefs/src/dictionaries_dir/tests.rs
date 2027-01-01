//! The folder of the dictionaries a person adds, with a probe of the test's own: no file system, no environment.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use craft_settings::{Location, Probe};

use super::dictionaries_dir;
use crate::disk::{NO_PREFS, location_for};

fn absolute(path: &str) -> String {
    if cfg!(windows) { format!("C:{}", path.replace('/', "\\")) } else { path.to_owned() }
}

fn probe(env: &[(&str, &str)]) -> Probe {
    let env: HashMap<String, OsString> = env.iter().map(|(k, v)| ((*k).to_owned(), OsString::from(v))).collect();
    Probe {
        env: Box::new(move |key: &str| env.get(key).cloned()),
        platform_config_dir: Some(PathBuf::from(absolute("/home/u/.config"))),
        ..Probe::default()
    }
}

fn dir(env: &[(&str, &str)]) -> Option<PathBuf> {
    let probe = probe(env);
    let location = location_for(&|key| (probe.env)(key));
    let data = absolute("/home/u/.local/share/diacraft");
    dictionaries_dir(&location, &probe, Some(Path::new(&data)))
}

#[test]
fn a_run_on_the_platforms_folders_keeps_them_in_the_data_folder() {
    assert_eq!(dir(&[]), Some(PathBuf::from(absolute("/home/u/.local/share/diacraft/dictionaries"))));
}

#[test]
fn a_named_settings_folder_holds_them_beside_the_settings() {
    let config = absolute("/tmp/c");
    assert_eq!(dir(&[("DIACRAFT_CONFIG_DIR", config.as_str())]), Some(PathBuf::from(config.as_str()).join("dictionaries")));
}

#[test]
fn a_run_that_keeps_nothing_has_none() {
    assert_eq!(dir(&[(NO_PREFS, "1")]), None);
    assert_eq!(dir(&[("DIACRAFT_CONFIG_DIR", "")]), None);
    let data = absolute("/d");
    assert_eq!(dictionaries_dir(&Location::Memory, &probe(&[]), Some(Path::new(&data))), None);
}

#[test]
fn a_platform_that_names_no_data_folder_has_none() {
    let probe = probe(&[]);
    assert_eq!(dictionaries_dir(&Location::Auto, &probe, None), None);
    assert_eq!(dictionaries_dir(&Location::Auto, &probe, Some(Path::new("relative"))), None);
}

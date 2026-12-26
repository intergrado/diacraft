//! The language the help is written in, and the rows of its words, which are all of the catalogs this program carries.

use std::path::PathBuf;

use diacraft_engine::prefs::{Probe, interface_language, location_for};
use diacraft_i18n::{Catalogs, ENGLISH_CODE, chosen_language, help_catalog, offered_codes, show_help_in, system_languages};

// `CATALOGS`: the rows of the context `cli` of each catalog, written by `build.rs`.
include!(concat!(env!("OUT_DIR"), "/help_catalogs.rs"));

/// Chooses the language of the help of `--help`, `--version` and a mistake that prints the page; `flag` is what `--lang` gave.
pub fn speak(flag: Option<&str>) {
    let code = chosen_language(flag, variable().as_deref(), setting, system_languages, &offered_codes());
    show(code);
}

/// Chooses the language of the completion scripts and the manual pages: English unless `DIACRAFT_LANG` asks for another, for packages hold them and a build of one commit
/// is the same on every machine.
pub fn speak_for_files() {
    if let Some(variable) = variable().filter(|value| !value.trim().is_empty()) {
        show(chosen_language(None, Some(&variable), || None, system_languages, &offered_codes()));
    }
}

fn variable() -> Option<String> {
    std::env::var_os("DIACRAFT_LANG").and_then(|value| value.into_string().ok())
}

/// The person's setting, read with nothing written.
fn setting() -> Option<String> {
    let probe = Probe::default();
    let location = location_for(&|key| (probe.env)(key));
    interface_language(location, probe)
}

/// Looks the words of the help up in `code` from now on: its rows built in, and over them those of the folder `DIACRAFT_I18N_DIR` names.
fn show(code: &str) {
    if code == ENGLISH_CODE {
        return;
    }
    let built_in = CATALOGS.iter().find(|(held, _)| *held == code).map_or("", |(_, rows)| *rows);
    let folder = std::env::var_os("DIACRAFT_I18N_DIR").filter(|dir| !dir.is_empty()).map(PathBuf::from);
    let rows = help_catalog(built_in, folder.as_deref(), code);
    show_help_in(Box::leak(Box::new(Catalogs::from_owned(code, &rows))), code);
}

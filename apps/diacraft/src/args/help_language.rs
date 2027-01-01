//! The page of `diacraft --help` in the language the person asks for.

use std::io::IsTerminal as _;
use std::path::Path;

use diacraft_engine::prefs::{Probe, interface_language, location_for};
use diacraft_i18n::{catalogs, chosen_language, help_is_translated, help_text, offered_codes, show_help_in, system_languages, use_folder};
use diacraft_usage::{Look, render, width_for};

use super::usage::PAGE;

/// The page as `diacraft --help` prints it; `flag` is what `--lang` gave. In English it is the page as written. In another language it is broken at the terminal's
/// width, or at 100 columns for anything else, and has no paint.
pub fn page(flag: Option<&str>) -> String {
    if let Some(dir) = std::env::var_os("DIACRAFT_I18N_DIR").filter(|dir| !dir.is_empty()) {
        // What is wrong with the folder is for the log of a window, and a run that only prints its help has none.
        let _ = use_folder(Path::new(&dir));
    }
    let variable = std::env::var_os("DIACRAFT_LANG").and_then(|value| value.into_string().ok());
    let code = chosen_language(flag, variable.as_deref(), setting, system_languages, &offered_codes());
    show_help_in(catalogs(), code);
    let width = help_is_translated().then(|| width_for(terminal_width()));
    render(PAGE, Look { width, colour: false }, help_text)
}

/// The person's setting, read with nothing written.
fn setting() -> Option<String> {
    let probe = Probe::default();
    let location = location_for(&|key| (probe.env)(key));
    interface_language(location, probe)
}

fn terminal_width() -> Option<usize> {
    let stdout = std::io::stdout();
    stdout.is_terminal().then(|| terminal_size::terminal_size_of(&stdout).map(|(width, _)| usize::from(width.0))).flatten()
}

//! Which starts take part, where they meet, and what a start hands over.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use diacraft_ui_egui::{DocumentOpens, HandedOver};

use super::{Transport, request};
use crate::args::Options;
use crate::graphics::FAULT_ENV;
use crate::logging::{log_dir_in, prefs_enabled_with};

/// The variables that hold for one start, as an option does, unless they are empty. A start that hands its file over would leave them unused.
const FOR_ONE_START: [&str; 2] = ["DIACRAFT_I18N_DIR", FAULT_ENV];

/// Where the starts of one person meet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The person's settings folder: the lock is there, and the file that says where the window listens.
    pub folder: PathBuf,
    pub transport: Transport,
    /// The screen this start's window would open on.
    pub screen: String,
}

/// What a start is told besides its command line.
#[derive(Clone, Copy)]
pub struct Surroundings<'a> {
    /// The variables of the process.
    pub env: &'a dyn Fn(&str) -> Option<OsString>,
    /// The folder of the program, which may hold the `portable` file.
    pub exe_dir: Option<&'a Path>,
}

/// Where the start `options` asks for meets the others, or why it takes no part: it is to have a process of its own, or no place that is this person's alone.
pub(super) fn place(options: &Options, around: &Surroundings<'_>) -> Result<Place, String> {
    if let Some(why) = own_process(options, around) {
        return Err(why);
    }
    let settings = |exe_dir: Option<&Path>| log_dir_in(std::env::consts::OS, around.env, exe_dir);
    let logs = settings(around.exe_dir).ok_or("there is no settings folder")?;
    if settings(None).as_ref() != Some(&logs) {
        return Err("the file named portable gives it settings of its own".to_owned());
    }
    let folder = logs.parent().ok_or("there is no settings folder")?.to_path_buf();
    Ok(Place { folder, transport: Transport::of_system(around)?, screen: screen(around) })
}

/// Why the start is to have a process of its own, whatever runs.
fn own_process(options: &Options, around: &Surroundings<'_>) -> Option<String> {
    let set = |name: &str| (around.env)(name).is_some();
    let reasons = [
        (options.new_window, "--new-window asks for a window of its own"),
        (options.control_port.is_some(), "a program drives it (--control or DIACRAFT_CONTROL_PORT)"),
        (options.reset_graphics, "--reset-graphics holds for one start"),
        (options.language.is_some(), "--lang or DIACRAFT_LANG holds for one start"),
        (options.non_unicode_file.is_some(), "the file's name is not valid Unicode"),
        (set("DIACRAFT_CONFIG_DIR"), "DIACRAFT_CONFIG_DIR gives it settings of its own"),
        (!prefs_enabled_with(around.env), "DIACRAFT_NO_PREFS keeps it from writing anything"),
    ];
    let named = reasons.iter().find(|(holds, _)| *holds).map(|(_, why)| (*why).to_owned());
    let given = |name: &&&str| (around.env)(name).is_some_and(|value| !value.is_empty());
    named.or_else(|| FOR_ONE_START.iter().find(given).map(|name| format!("{name} holds for one start")))
}

/// The screen the start's window would open on. A person may be at two of one computer, over a network for example.
fn screen(around: &Surroundings<'_>) -> String {
    let variable = |name: &str| (around.env)(name).map(|value| value.to_string_lossy().into_owned()).unwrap_or_default();
    if cfg!(windows) { String::new() } else { format!("{} {}", variable("WAYLAND_DISPLAY"), variable("DISPLAY")) }
}

/// The file the start names, as the window that runs is to be told of it, with the activation token the desktop gave this start (Wayland). Another process has another current folder, so
/// the path is made absolute. An error: the file cannot be handed over, and this start is to open it itself.
pub(super) fn files(options: &Options, around: &Surroundings<'_>) -> Result<HandedOver, String> {
    let Some(file) = &options.path else { return Ok(HandedOver::default()) };
    let path = std::path::absolute(file).map_err(|e| format!("the file's place cannot be told: {e}"))?;
    if path.to_str().is_none() || !DocumentOpens::takes(&path) {
        return Err("the file's path cannot be handed over".to_owned());
    }
    let activation = (around.env)("XDG_ACTIVATION_TOKEN").and_then(|token| token.into_string().ok()).filter(|token| request::is_activation(token));
    Ok(HandedOver { paths: vec![path], activation })
}

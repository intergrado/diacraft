//! The command line: `diacraft [--control <port> [--automation-open-links]] [--lang <code>] [--new-window] [--reset-graphics] [--version] [--help] [FILE]`.
//!
//! Every option is checked before a window opens, and a mistake stops the start: nothing is ignored, since a mistyped option that started
//! the app without its control channel would look like a channel that does not answer. `FILE` is one drawing, after `--` if its name begins
//! with a dash; the window opens it on a thread and says plainly if it cannot, a name that is not valid Unicode included.
//!
//! `docs/control-protocol.md` gives `--control`, the automation roots and `--automation-open-links`, and `docs/localization-parity.md` gives
//! `--lang`. The root flags and `--automation-open-links` need `--control`, but the root variables are left unused by a start with no channel,
//! so a person who sets them for every start is not stopped. `--reset-graphics` forgets the adapters earlier starts left out ([`crate::marker`]).
//! `--new-window` keeps a start from handing its file to the window that runs (`single_instance`).

pub mod help_language;
pub mod usage;

use std::ffi::OsString;

use diacraft_engine::file_access::{READ_ENV, READ_FLAG, RootRequest, WRITE_ENV, WRITE_FLAG};
use diacraft_engine::shown;

/// The most characters of an argument an error echoes.
const MOST_SHOWN: usize = 64;

/// The flag that lets `window.followLink` open an address.
pub const OPEN_LINKS_FLAG: &str = "--automation-open-links";

/// What to do, as the command line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Start the app.
    Run(Options),
    /// Print the version and exit.
    Version,
    /// Print the page of [`usage`] and exit.
    Help,
}

/// What a start of the app is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// The port of the control server, if one was asked for.
    pub control_port: Option<u16>,
    /// The drawing to open, if one was named.
    pub path: Option<String>,
    /// The drawing that was named when its name is not valid Unicode, as the system gave it; `path` is then `None`. The window is given this name and says that it cannot open
    /// the file, and why.
    pub non_unicode_file: Option<OsString>,
    /// The folders the control channel may read and write: the flags' (or, for a kind that has none, the environment's). Empty: any path the person can reach.
    pub roots: RootRequest,
    /// `--reset-graphics`: forget the adapters earlier starts left out before this start tests any.
    pub reset_graphics: bool,
    /// `--new-window`: the file is not handed to a window that is open already.
    pub new_window: bool,
    /// `--automation-open-links`: `window.followLink` may open an address.
    pub open_links: bool,
    /// The language to start the window in (`--lang`, else `DIACRAFT_LANG`): `auto` or an offered code, which may have the region of the numbers after it (`en-de`);
    /// `None` leaves the person's setting.
    pub language: Option<String>,
}

/// The environment variables the command line reads (`DIACRAFT_CONTROL_PORT`, `DIACRAFT_AUTOMATION_READ_ROOT`, `DIACRAFT_AUTOMATION_WRITE_ROOT`, `DIACRAFT_LANG`);
/// `None`: not set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Environment {
    pub control_port: Option<OsString>,
    pub read_roots: Option<OsString>,
    pub write_roots: Option<OsString>,
    pub language: Option<OsString>,
}

impl Environment {
    /// The variables of this process.
    pub fn of_process() -> Environment {
        Environment {
            control_port: std::env::var_os("DIACRAFT_CONTROL_PORT"),
            read_roots: std::env::var_os(READ_ENV),
            write_roots: std::env::var_os(WRITE_ENV),
            language: std::env::var_os("DIACRAFT_LANG"),
        }
    }
}

/// Reads the command line (without the program name) and the `DIACRAFT_CONTROL_PORT` variable: [`parse_with`] with no other variable set.
pub fn parse(args: impl IntoIterator<Item = String>, env_port: Option<OsString>) -> Result<Action, String> {
    parse_with(args, Environment { control_port: env_port, ..Environment::default() })
}

/// Reads the command line (without the program name) and the variables in `env`. An argument that is not valid Unicode is never read as the nearest text, which would name
/// another file or folder: as `FILE` it is kept as it is ([`Options::non_unicode_file`]), and anywhere else it is a mistake.
///
/// `--version` and `--help` win over everything else, even a bad port or an option that does not exist, and a
/// bad environment value does not stop them or a `--control` that replaces it. They win before a `--` only: after it they are the names of files.
pub fn parse_with<A: Into<OsString>>(args: impl IntoIterator<Item = A>, env: Environment) -> Result<Action, String> {
    // An argument that is not Unicode stands in the line as its nearest text, and is noted with its place: no such text is used as a name.
    let mut not_unicode = Vec::new();
    let args: Vec<String> = args
        .into_iter()
        .enumerate()
        .map(|(at, arg)| {
            arg.into().into_string().unwrap_or_else(|arg| {
                let lossy = arg.to_string_lossy().into_owned();
                not_unicode.push((at, arg));
                lossy
            })
        })
        .collect();
    // `--` ends the options: after it `--version` and `--help` are the names of files (`diacraft -- --help` opens a drawing named `--help`), so they are looked for before it only.
    let options = args.split(|a| a == "--").next().unwrap_or_default();
    if let Some(action) = scan(options) {
        return Ok(action);
    }
    let mut options = Options {
        control_port: None,
        path: None,
        non_unicode_file: None,
        roots: RootRequest::default(),
        reset_graphics: false,
        new_window: false,
        open_links: false,
        language: None,
    };
    let file_at = arguments(&args, &mut options)?;
    for (at, arg) in not_unicode {
        if file_at != Some(at) {
            return Err(format!("the argument `{}` is not valid Unicode; see --help", shown(&arg.to_string_lossy(), MOST_SHOWN)));
        }
        options.path = None;
        options.non_unicode_file = Some(arg);
    }
    options.control_port = env_port(&env, options.control_port)?;
    // The flags are the control channel's: with none, a flag asks for what the program does not do, and nothing is ignored. The variables are not asked for by this start.
    needs_control(options.control_port, &options.roots, options.open_links)?;
    options.roots = options.roots.with_environment(env.read_roots.as_deref(), env.write_roots.as_deref());
    options.language = env_language(&env, options.language)?;
    Ok(Action::Run(options))
}

fn scan(options: &[String]) -> Option<Action> {
    if options.iter().any(|a| a == "--version") {
        return Some(Action::Version);
    }
    if options.iter().any(|a| a == "--help" || a == "-h") {
        return Some(Action::Help);
    }
    None
}

/// What `--lang` gave before a `--` that ends the options, looked at alone, for the help: `--help` wins over every mistake, a `--lang` with no usable value too.
pub fn lang_option(args: &[OsString]) -> Option<String> {
    let mut found = None;
    let mut rest = args.iter().filter_map(|arg| arg.to_str()).take_while(|arg| *arg != "--");
    while let Some(arg) = rest.next() {
        let value = if arg == "--lang" { rest.next() } else { arg.strip_prefix("--lang=") };
        if let Some(value) = value.filter(|value| !value.starts_with('-')) {
            found = Some(value.to_owned());
        }
    }
    found
}

/// Takes the options out of `args` → where `FILE` stands among them, if one was named.
fn arguments(args: &[String], options: &mut Options) -> Result<Option<usize>, String> {
    let mut only_files = false;
    let mut file_at = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        // A name that does not begin with a dash is the file; so is anything after `--`.
        if only_files || !arg.starts_with('-') || arg == "-" {
            if options.path.replace(arg.clone()).is_some() {
                return Err(format!("only one file can be opened, but a second was given: `{}`; see --help", shown(arg, MOST_SHOWN)));
            }
            file_at = Some(args.len() - rest.len() - 1);
            continue;
        }
        if arg == "--" {
            only_files = true;
            continue;
        }
        if arg == "--reset-graphics" {
            options.reset_graphics = true;
            continue;
        }
        if arg == "--new-window" {
            options.new_window = true;
            continue;
        }
        if arg == OPEN_LINKS_FLAG {
            options.open_links = true;
            continue;
        }
        if options.roots.flag(arg, &mut rest)? {
            continue;
        }
        if let Some(value) = language_flag(arg, &mut rest) {
            if options.language.is_some() {
                return Err("--lang was given twice".to_owned());
            }
            options.language = Some(language_code("--lang", value)?);
            continue;
        }
        let value = match arg.strip_prefix("--control") {
            Some("") => Some(rest.next().map(String::as_str)),
            Some(tail) => tail.strip_prefix('=').map(Some),
            None => None,
        };
        match value {
            Some(value) => {
                if options.control_port.is_some() {
                    return Err("--control was given twice".to_owned());
                }
                options.control_port = Some(port("--control", value)?);
            }
            None => return Err(format!("unknown argument `{}`; see --help", shown(arg, MOST_SHOWN))),
        }
    }
    Ok(file_at)
}

fn env_port(env: &Environment, given: Option<u16>) -> Result<Option<u16>, String> {
    if given.is_some() {
        return Ok(given);
    }
    Ok(match env.control_port.as_ref().filter(|v| !v.is_empty()) {
        Some(value) => Some(port("DIACRAFT_CONTROL_PORT", Some(&value.to_string_lossy()))?),
        None => None,
    })
}

fn env_language(env: &Environment, given: Option<String>) -> Result<Option<String>, String> {
    if given.is_some() {
        return Ok(given);
    }
    Ok(match env.language.as_ref().filter(|v| !v.is_empty()) {
        Some(value) => Some(language_code("DIACRAFT_LANG", Some(&value.to_string_lossy()))?),
        None => None,
    })
}

fn needs_control(control_port: Option<u16>, roots: &RootRequest, open_links: bool) -> Result<(), String> {
    if control_port.is_none() && !roots.is_empty() {
        return Err(format!(
            "{READ_FLAG} and {WRITE_FLAG} keep the control channel to folders, and there is no control channel: give --control <port> (or set DIACRAFT_CONTROL_PORT)"
        ));
    }
    if control_port.is_none() && open_links {
        return Err(format!(
            "{OPEN_LINKS_FLAG} lets a program on the control channel open web and mail addresses, and there is no control channel: give --control <port> (or set DIACRAFT_CONTROL_PORT)"
        ));
    }
    Ok(())
}

/// The value of `--lang <code>` or `--lang=<code>` at `arg`: `None` when `arg` is not that flag, `Some(None)` when nothing follows it.
fn language_flag<'a>(arg: &'a str, rest: &mut std::slice::Iter<'a, String>) -> Option<Option<&'a str>> {
    match arg.strip_prefix("--lang") {
        Some("") => Some(rest.next().map(String::as_str)),
        Some(tail) => tail.strip_prefix('=').map(Some),
        None => None,
    }
}

/// `auto` or the code of a language the program is offered in, with or without a region after it (`en-DE`), in lower case.
fn language_code(what: &str, value: Option<&str>) -> Result<String, String> {
    let offered = diacraft_i18n::catalogs().offered().iter().map(|info| info.code).collect::<Vec<_>>().join(", ");
    let Some(text) = value else {
        return Err(format!("{what} needs a language: auto or one of {offered}"));
    };
    let code = text.trim().to_ascii_lowercase();
    if code == diacraft_i18n::AUTO || diacraft_i18n::catalogs().lang(&code).is_some() || diacraft_i18n::asked_region(&code).is_some() {
        Ok(code)
    } else {
        Err(format!("{what}: `{}` is not a language DiaCraft is offered in: use auto or one of {offered}", shown(text, MOST_SHOWN)))
    }
}

/// Whether the window shows its splash popup when it starts: not when `DIACRAFT_NO_SPLASH` is set, whatever it holds (as `DIACRAFT_NO_PREFS` is). The
/// splash uses up the first click, so a script that drives a window with clicks sets it. The control channel does not turn it off by itself.
pub fn splash_enabled_with(env: &dyn Fn(&str) -> Option<OsString>) -> bool {
    env("DIACRAFT_NO_SPLASH").is_none()
}

/// [`splash_enabled_with`] for this process's environment.
pub fn splash_enabled() -> bool {
    splash_enabled_with(&|key| std::env::var_os(key))
}

/// A port from 1 to 65535, written in decimal digits and nothing else.
fn port(what: &str, value: Option<&str>) -> Result<u16, String> {
    let Some(text) = value else {
        return Err(format!("{what} needs a port: a number from 1 to 65535"));
    };
    let digits = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    match text.parse::<u16>() {
        Ok(port) if digits && port >= 1 => Ok(port),
        // Arguments and variables are the caller's: a terminal escape in one must not reach the terminal as one.
        _ => Err(format!("{what}: `{}` is not a port: it must be a number from 1 to 65535", shown(text, MOST_SHOWN))),
    }
}

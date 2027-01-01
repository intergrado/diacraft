//! Reading a person's folder of catalogs, to see a correction before it is built in.

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::active::install;
use crate::caps::cap_catalog;
use crate::catalogs::Catalogs;
use crate::limits::{MAX_CATALOG_BYTES, MAX_HELP_FILES, MAX_LOCALES};

/// The file a language's catalog is in, inside the language's folder.
pub(crate) const CATALOG_FILE: &str = "diacraft.tsv";

/// The folder, inside a language's folder, that holds its Help catalogs: `<topic id>.tsv`.
const HELP_FOLDER: &str = "help";

/// The Help catalogs the last [`use_folder`] read.
static HELP: Mutex<Vec<HelpFile>> = Mutex::new(Vec::new());

/// One Help catalog of a person's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelpFile {
    /// The language, in lower case (`de`).
    pub code: String,
    /// The topic's id, the file's name without `.tsv`.
    pub topic: String,
    /// The file's text.
    pub text: String,
}

/// Reads `dir`, which holds a folder for each language with a `diacraft.tsv` in it (`de/diacraft.tsv`), and looks texts up in the built-in catalogs with those rows over them,
/// and reads the Help catalogs beside it (`de/help/<topic id>.tsv`) of the languages whose Help is translated ([`folder_help`] gives them back),
/// from now on. English is shown until the window says another language. It returns what was wrong, in words for the log: a folder that cannot be read, a catalog past
/// [`MAX_CATALOG_BYTES`] (never read whole), a row left out, a language this program does not offer. None of it stops anything: a catalog that is not used leaves the built-in
/// one as it was. At most [`MAX_LOCALES`] folders are looked at. It is how a person sees a correction before it is built in.
pub fn use_folder(dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => return vec![format!("the folder {} cannot be read: {e}", dir.display())],
    };
    let mut found = Vec::new();
    for entry in entries.flatten().take(MAX_LOCALES) {
        let Some(code) = entry.file_name().to_str().map(str::to_ascii_lowercase) else {
            problems.push("a folder whose name is not text is left out".to_owned());
            continue;
        };
        let path = entry.path().join(CATALOG_FILE);
        if !path.is_file() {
            continue;
        }
        match read_catalog(&path) {
            Ok(text) => {
                let (text, left_out) = cap_catalog(&text);
                problems.extend(left_out.into_iter().map(|p| format!("{code}: {p}")));
                found.push((code, text));
            }
            Err(problem) => problems.push(format!("{code}: {problem}")),
        }
    }
    found.sort();
    let (catalogs, more) = Catalogs::overlaid(&found);
    problems.extend(more);
    let has_help = |code: &str| catalogs.offered().iter().any(|info| info.code == code && info.help);
    let (help, more) = help_files(dir, has_help);
    problems.extend(more);
    *HELP.lock().unwrap_or_else(PoisonError::into_inner) = help;
    install(catalogs);
    problems
}

/// The Help catalogs the last [`use_folder`] read: none before one.
pub fn folder_help() -> Vec<HelpFile> {
    HELP.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The Help catalogs of the folder `dir`, for the languages `has_help` says are translated, and what was wrong, in words for the log. At most [`MAX_HELP_FILES`] files are
/// read, each no further than [`MAX_CATALOG_BYTES`].
pub fn help_files(dir: &Path, has_help: impl Fn(&str) -> bool) -> (Vec<HelpFile>, Vec<String>) {
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for (code, folder) in language_folders(dir) {
        if !has_help(&code) {
            continue;
        }
        for (topic, path) in help_paths(&folder.join(HELP_FOLDER)) {
            if files.len() >= MAX_HELP_FILES {
                problems.push(format!("{code}: more than {MAX_HELP_FILES} Help catalogs; the rest are not used"));
                return (files, problems);
            }
            match read_catalog(&path) {
                Ok(text) => files.push(HelpFile { code: code.clone(), topic, text }),
                Err(problem) => problems.push(format!("{code}: {HELP_FOLDER}/{topic}.tsv: {problem}")),
            }
        }
    }
    (files, problems)
}

/// The folders of the languages in `dir`, by code in lower case, in code order: at most [`MAX_LOCALES`].
fn language_folders(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut folders: Vec<(String, PathBuf)> = entries
        .flatten()
        .take(MAX_LOCALES)
        .filter_map(|entry| entry.file_name().to_str().map(|code| (code.to_ascii_lowercase(), entry.path())))
        .collect();
    folders.sort();
    folders
}

/// The `.tsv` files of a Help folder, by the topic id they name, in order: at most [`MAX_HELP_FILES`] and one more, so that the caller says the rest are left out.
fn help_paths(folder: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut paths: Vec<(String, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "tsv") && path.is_file())
        .filter_map(|path| path.file_stem().and_then(|stem| stem.to_str()).map(|stem| (stem.to_owned(), path.clone())))
        .take(MAX_HELP_FILES.saturating_add(1))
        .collect();
    paths.sort();
    paths
}

/// The text of a catalog file, read no further than [`MAX_CATALOG_BYTES`] and one byte: a file past it is refused without being read whole.
pub(crate) fn read_catalog(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("cannot be opened: {e}"))?;
    let mut text = String::new();
    file.take(MAX_CATALOG_BYTES as u64 + 1).read_to_string(&mut text).map_err(|e| format!("cannot be read as text: {e}"))?;
    if text.len() > MAX_CATALOG_BYTES {
        return Err(format!("the catalog is past the {MAX_CATALOG_BYTES} bytes a catalog may have; it is not used"));
    }
    Ok(text)
}

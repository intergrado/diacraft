//! The translations of the help: the catalogs of `i18n/help/<code>/`, held to the rules that the program and a page hold a translation to.

pub mod language;
pub mod pieces;
pub mod rules;
pub mod window_words;

use std::collections::BTreeMap;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use diacraft_help::{MAX_CATALOG_BYTES, Topic};

use language::Language;

/// The folder of the help catalogs, one folder for each language.
pub const CATALOGS: &str = "i18n/help";

/// The most entries of a folder of catalogs that are looked at.
const MOST_ENTRIES: usize = 4_096;

/// What is wrong with the help catalogs of the repository at `root`, one line each as `file:line: what`: a folder that is no language, a file that names no
/// topic, a row that the reader leaves out, a translation that `translate` skips, and a title or a description of a width that a result of a search does not show
/// whole. A row whose English is in no topic is not wrong: the English of a topic changes all the time, and `cargo xtask i18n report` names it.
pub fn problems(root: &Path) -> Result<Vec<String>, String> {
    let base = root.join(CATALOGS);
    if !base.is_dir() {
        return Ok(Vec::new());
    }
    let topics = pieces::topics(root)?;
    let languages = Language::all(root)?;
    let mut out = Vec::new();
    for path in entries(&base)? {
        let code = file_name(&path);
        let at = format!("{CATALOGS}/{code}");
        if !path.is_dir() {
            out.push(format!("{at}: a catalog is in the folder of its language, `{CATALOGS}/<code>/<topic id>.tsv`"));
        } else if !languages.iter().any(|language| language.code == code) {
            out.push(format!("{at}: `{code}` is no language of i18n/languages.toml"));
        } else {
            language_problems(&path, &at, &topics, &mut out)?;
        }
    }
    Ok(out)
}

/// The text of the catalog of `topic` in the language `code`, when the repository has one.
pub fn catalog(root: &Path, code: &str, topic: &str) -> Result<Option<String>, String> {
    let path = root.join(CATALOGS).join(code).join(format!("{topic}.tsv"));
    match fs::File::open(&path) {
        Ok(file) => read(&path, file).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The names of the pages the help makes from the published topics.
pub fn published_pages(root: &Path) -> Result<std::collections::BTreeSet<String>, String> {
    Ok(pieces::topics(root)?.values().filter(|topic| topic.header.site.publish).map(page_name).collect())
}

/// The names, from the folder of the language, of the pages the help makes for it: those of the published topics that it has a catalog for.
pub fn page_names(root: &Path, code: &str) -> Result<std::collections::BTreeSet<String>, String> {
    let folder = root.join(CATALOGS).join(code);
    if !folder.is_dir() {
        return Ok(std::collections::BTreeSet::new());
    }
    let topics = pieces::topics(root)?;
    let mut names = std::collections::BTreeSet::new();
    for path in entries(&folder)? {
        let stem = file_name(&path);
        let Some(topic) = stem.strip_suffix(".tsv").and_then(|id| topics.get(id)) else { continue };
        if topic.header.site.publish {
            names.insert(page_name(topic));
        }
    }
    Ok(names)
}

/// The page of a published topic, from the site's folder.
fn page_name(topic: &Topic) -> String {
    format!("{}.html", topic.header.site.path_or_default(&topic.header.id))
}

/// The problems of the files of one language's folder.
fn language_problems(folder: &Path, at: &str, topics: &BTreeMap<String, Topic>, out: &mut Vec<String>) -> Result<(), String> {
    for path in entries(folder)? {
        let name = file_name(&path);
        let file = format!("{at}/{name}");
        let Some(topic) = name.strip_suffix(".tsv").and_then(|id| topics.get(id)) else {
            out.push(format!("{file}:1: no topic is named by this file, so nothing reads it"));
            continue;
        };
        let opened = fs::File::open(&path).map_err(|e| format!("{file}: {e}"))?;
        let text = read(&path, opened)?;
        out.extend(rules::problems(topic, &text).into_iter().map(|(line, why)| format!("{file}:{line}: {why}")));
    }
    Ok(())
}

/// The text of `file`, refused past the most bytes a catalog may have.
fn read(path: &Path, file: fs::File) -> Result<String, String> {
    let mut text = String::new();
    file.take(MAX_CATALOG_BYTES as u64 + 1).read_to_string(&mut text).map_err(|e| format!("{}: {e}", path.display()))?;
    if text.len() > MAX_CATALOG_BYTES {
        return Err(format!("{}: over {MAX_CATALOG_BYTES} bytes", path.display()));
    }
    Ok(text)
}

/// The entries of the folder `at`, in the order of their names.
fn entries(at: &Path) -> Result<Vec<PathBuf>, String> {
    let found = fs::read_dir(at).map_err(|e| format!("{}: {e}", at.display()))?;
    let mut paths = Vec::new();
    for entry in found {
        if paths.len() >= MOST_ENTRIES {
            return Err(format!("{}: more than {MOST_ENTRIES} entries", at.display()));
        }
        paths.push(entry.map_err(|e| format!("{}: {e}", at.display()))?.path());
    }
    paths.sort();
    Ok(paths)
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

//! The window's command tables, read as text: `COMMAND_TABLES` of `commands.rs` names the rows of each area in the order the window lists its commands.
//!
//! The rows stand in the areas' files under `commands/`. The read fails in words on a list that names no file or no table, on a table no list names and on an area
//! with no table, so that no command can leave the pages without a word.

use std::collections::BTreeSet;
use std::path::Path;

use super::help::engine_commands;
use super::help::keys::{array, code, split};

/// The file that holds the list of the areas' tables.
const LIST_FILE: &str = "crates/ui-egui/src/commands.rs";
/// The folder of the areas' files.
const FOLDER: &str = "crates/ui-egui/src/commands";
/// The name of the list.
const LIST: &str = "COMMAND_TABLES";
/// How the file of an area ends a signature of a function that runs its commands.
const APPLIES: &str = "-> Result<Option<Value>> {";

/// One table of the window's commands.
#[derive(Debug)]
pub(crate) struct Table {
    /// The file it stands in, from the root of the repository, with `/`.
    pub(crate) rel: String,
    /// The text between its brackets.
    pub(crate) rows: String,
}

/// Every table of the window's commands under `root`, in the order of the list.
pub(crate) fn read(root: &Path) -> Result<Vec<Table>, String> {
    let list = file(root, LIST_FILE)?;
    let listed = array(&list, LIST).ok_or_else(|| format!("{LIST_FILE}: no `{LIST}` array"))?;
    let mut tables = Vec::new();
    let mut names = BTreeSet::new();
    for entry in split(listed) {
        let (rel, name) = place(code(entry))?;
        if !names.insert((rel.clone(), name.clone())) {
            return Err(format!("{LIST_FILE}: `{LIST}` lists `{name}` of {rel} twice"));
        }
        let text = file(root, &rel)?;
        let rows = array(&text, &name).ok_or_else(|| format!("{rel}: no `{name}` array, which `{LIST}` names"))?.to_owned();
        tables.push(Table { rel, rows });
    }
    complete(root, &names)?;
    Ok(tables)
}

/// The rows of every table, one after the other: what a scan that reads each row by itself takes.
pub(crate) fn rows(root: &Path) -> Result<String, String> {
    Ok(read(root)?.into_iter().map(|table| table.rows).collect::<Vec<_>>().join(",\n"))
}

/// Fails on a table that `names` does not hold and on an area with none.
fn complete(root: &Path, names: &BTreeSet<(String, String)>) -> Result<(), String> {
    for path in engine_commands::files_under(root, FOLDER, "the window's commands")? {
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let text = engine_commands::read(&path)?;
        if let Some(name) = declared(&text).find(|name| !names.contains(&(rel.clone(), (*name).to_owned()))) {
            return Err(format!("{rel}: the table `{name}` is listed by no `{LIST}` of {LIST_FILE}"));
        }
        if let Some(area) = area_of(&rel)
            && text.lines().any(|line| line.ends_with(APPLIES))
            && !names.iter().any(|(table, _)| *table == rel || table.starts_with(&format!("{FOLDER}/{area}/")))
        {
            return Err(format!("{rel}: the area `{area}` has no table of commands that `{LIST}` of {LIST_FILE} names"));
        }
    }
    Ok(())
}

/// The names of the tables a file declares (`const NAME: &[UiCommand]`).
fn declared(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|line| {
        let (before, after) = line.split_once("const ")?;
        if !(before.trim().is_empty() || before.trim_start().starts_with("pub")) {
            return None;
        }
        let (name, kind) = after.split_once(':')?;
        kind.trim_start().starts_with("&[UiCommand]").then_some(name.trim())
    })
}

/// The name of the area whose file is `rel`: a file directly in [`FOLDER`].
fn area_of(rel: &str) -> Option<&str> {
    rel.strip_prefix(FOLDER)?.strip_prefix('/')?.strip_suffix(".rs").filter(|name| !name.contains('/'))
}

/// The file and the name of the table an entry of the list stands for: `area::NAME` or `area::part::NAME`.
fn place(entry: &str) -> Result<(String, String), String> {
    let mut parts: Vec<&str> = entry.split("::").map(str::trim).collect();
    let named = |part: &&str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let name = parts.pop().filter(|name| named(name));
    match name {
        Some(name) if !parts.is_empty() && parts.iter().all(named) => Ok((format!("{FOLDER}/{}.rs", parts.join("/")), name.to_owned())),
        _ => Err(format!("{LIST_FILE}: `{LIST}` has an entry that is not a table of an area: `{entry}`")),
    }
}

/// The text of the file `rel`, with LF line ends.
fn file(root: &Path, rel: &str) -> Result<String, String> {
    Ok(engine_commands::read(&root.join(rel))?.replace("\r\n", "\n"))
}

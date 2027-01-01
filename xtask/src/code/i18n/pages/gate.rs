//! What stands in the way of a release of the help and of the website in a language: a piece with no row in its catalog, a row of no piece and a catalog that
//! names no topic and no page.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::Site;
use super::entries::{self, Area, COMMON};
use super::held::Held;
use super::order::Order;
use crate::pages::help::translated::language::Language;
use crate::pages::help::translated::pieces::{self, Piece, Row};
use crate::pages::help::whatsnew;

/// The most lines said of one language; the others are counted.
const MOST_LINES: usize = 40;

/// The most files of a language's catalogs of the website that are looked at.
const MOST_FILES: usize = 4_096;

/// The most characters of a piece's English that a line says.
const MOST_SHOWN: usize = 60;

/// The lines that a release is refused for, in the order of the languages: none when no language has the help translated or the website published.
pub fn problems(root: &Path, site: &Site<'_>) -> Result<Vec<String>, String> {
    let languages = Language::all(root)?;
    if !languages.iter().any(|language| language.help || language.published) {
        return Ok(Vec::new());
    }
    let pages = site()?;
    let entries = entries::all(root, site)?;
    let order = Order::new(root, &entries, &pages)?;
    let mut out = Vec::new();
    for language in &languages {
        let mut found = Vec::new();
        if language.help {
            help(root, &language.code, &order, &mut found)?;
        }
        if language.published {
            website(root, &language.code, &order, &mut found)?;
        }
        capped(&language.code, found, &mut out);
    }
    Ok(out)
}

/// The topics: every piece has a row and no row is left over; What's New has the words of the release of this version.
fn help(root: &Path, code: &str, order: &Order<'_>, out: &mut Vec<String>) -> Result<(), String> {
    let mut held = Held::new(root, code);
    for name in order.names(Area::Help) {
        let file = format!("{}/{code}/{name}.tsv", entries::folder(Area::Help));
        let differences = pieces::differences(&order.pieces(Area::Help, name), held.rows(Area::Help, name)?);
        for piece in differences.changed.iter().map(|(piece, _)| piece).chain(&differences.new) {
            out.push(format!("{file}: lacks \"{}\"", shown(&piece.english)));
        }
        for row in differences.changed.iter().map(|(_, row)| row).chain(&differences.stale) {
            out.push(format!("{file}:{}: a row of no piece: \"{}\"", row.line, shown(&row.english)));
        }
    }
    if let Some(topic) = order.topic(whatsnew::ID) {
        let rows = held.rows(Area::Help, whatsnew::ID)?;
        for piece in Order::current_release(topic).iter().filter(|piece| !has(rows, piece)) {
            out.push(format!("{}/{code}/{}.tsv: lacks \"{}\"", entries::folder(Area::Help), whatsnew::ID, shown(&piece.english)));
        }
    }
    Ok(())
}

/// The pages of the website and the shared catalog.
fn website(root: &Path, code: &str, order: &Order<'_>, out: &mut Vec<String>) -> Result<(), String> {
    let mut held = Held::new(root, code);
    let shared = held.rows(Area::Site, COMMON)?.to_vec();
    let names = order.names(Area::Site);
    for &name in &names {
        let file = format!("{}/{code}/{name}.tsv", entries::folder(Area::Site));
        let pieces = order.pieces(Area::Site, name);
        let rows = held.rows(Area::Site, name)?;
        for piece in pieces.iter().filter(|piece| order.wanted(Area::Site, name, piece)) {
            if !has(rows, piece) && !has(&shared, piece) {
                out.push(format!("{file}: lacks \"{}\"", shown(&piece.english)));
            }
        }
        let known: BTreeSet<(&str, &str)> = pieces.iter().map(|piece| (piece.context.as_str(), piece.english.as_str())).collect();
        for row in rows.iter().filter(|row| !known.contains(&(row.context.as_str(), row.english.as_str()))) {
            out.push(format!("{file}:{}: a row of no piece: \"{}\"", row.line, shown(&row.english)));
        }
    }
    let folder = root.join(entries::folder(Area::Site)).join(code);
    for name in catalogs(&folder)? {
        if !names.contains(name.as_str()) {
            out.push(format!("{}/{code}/{name}.tsv: no page is named by this file", entries::folder(Area::Site)));
        }
    }
    Ok(())
}

/// The catalogs under `folder`, by their names: the paths below it without the extension.
fn catalogs(folder: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    let mut seen = 0usize;
    while let Some(at) = folders.pop() {
        let found = match fs::read_dir(&at) {
            Ok(found) => found,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", at.display())),
        };
        for entry in found {
            seen += 1;
            if seen > MOST_FILES {
                return Err(format!("{}: more than {MOST_FILES} files", folder.display()));
            }
            let path = entry.map_err(|e| format!("{}: {e}", at.display()))?.path();
            if path.is_dir() {
                folders.push(path);
            } else if let Some(name) = path.strip_prefix(folder).ok().map(|below| below.to_string_lossy().replace('\\', "/"))
                && let Some(name) = name.strip_suffix(".tsv")
            {
                out.push(name.to_owned());
            }
        }
    }
    out.sort();
    Ok(out)
}

fn has(rows: &[Row], piece: &Piece) -> bool {
    rows.iter().any(|row| row.context == piece.context && row.english == piece.english)
}

fn shown(english: &str) -> String {
    let start: String = english.chars().take(MOST_SHOWN).collect();
    if start.len() == english.len() { start } else { format!("{start}…") }
}

/// The lines of one language, at most [`MOST_LINES`] of them and the number of the others.
fn capped(code: &str, mut found: Vec<String>, out: &mut Vec<String>) {
    let more = found.len().saturating_sub(MOST_LINES);
    found.truncate(MOST_LINES);
    out.append(&mut found);
    if more > 0 {
        out.push(format!("{code}: and {more} more: `cargo xtask i18n report` names them all"));
    }
}

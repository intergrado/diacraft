//! Every piece of the help and of the website that takes a translation, each once, in an order a sheet can number.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read as _;
use std::path::Path;

use super::{Site, SitePage};
use crate::pages::help::translated::pieces::{self, Row};
use crate::pages::help::{site::phrases, whatsnew};

/// The name of the catalog of the words that every page shares.
pub const COMMON: &str = "common";

/// Where a catalog is: with the topics, or with the pages of the website.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Help,
    Site,
}

/// A piece and the catalogs it belongs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub area: Area,
    /// The context of the row.
    pub context: String,
    /// What the piece is, as a sheet says it.
    pub kind: String,
    pub english: String,
    /// The catalogs, by the names of their files without the extension.
    pub files: Vec<String>,
}

/// The pieces of the topics (those of a topic the tool makes, What's New, are left out), then those of the pages of the website, then the phrases of the help's pages.
pub fn all(root: &Path, site: &Site<'_>) -> Result<Vec<Entry>, String> {
    let mut out = help(root)?;
    let pages = site()?;
    out.extend(site_entries(&pages));
    out.extend(phrases::PHRASES.iter().map(|english| Entry {
        area: Area::Site,
        context: phrases::CONTEXT.to_owned(),
        kind: "frame".to_owned(),
        english: (*english).to_owned(),
        files: vec![COMMON.to_owned()],
    }));
    Ok(out)
}

/// The rows of the catalog `file` of the language `code`; none when there is no such file.
pub fn held(root: &Path, code: &str, area: Area, file: &str) -> Result<Vec<Row>, String> {
    Ok(text(root, code, area, file)?.map(|text| pieces::rows(&text)).unwrap_or_default())
}

/// The folder of the catalogs of an area.
pub fn folder(area: Area) -> &'static str {
    match area {
        Area::Help => crate::pages::help::translated::CATALOGS,
        Area::Site => "i18n/site",
    }
}

/// The text of a catalog, refused past the most bytes a catalog may have; none when it is not there.
pub fn text(root: &Path, code: &str, area: Area, file: &str) -> Result<Option<String>, String> {
    let path = root.join(folder(area)).join(code).join(format!("{file}.tsv"));
    let opened = match fs::File::open(&path) {
        Ok(opened) => opened,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut text = String::new();
    let most = diacraft_help::MAX_CATALOG_BYTES;
    opened.take(most as u64 + 1).read_to_string(&mut text).map_err(|e| format!("{}: {e}", path.display()))?;
    if text.len() > most {
        return Err(format!("{}: over {most} bytes", path.display()));
    }
    Ok(Some(text))
}

/// The pieces of the topics, each once, with the topics that hold it.
fn help(root: &Path) -> Result<Vec<Entry>, String> {
    let mut found: Vec<Entry> = Vec::new();
    let mut at: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (id, topic) in pieces::topics(root)? {
        if id == whatsnew::ID {
            continue;
        }
        for piece in pieces::of(&topic) {
            let key = (piece.context.clone(), piece.english.clone());
            match at.get(&key).and_then(|&n| found.get_mut(n)) {
                Some(entry) => entry.files.push(id.clone()),
                None => {
                    at.insert(key, found.len());
                    found.push(Entry {
                        area: Area::Help,
                        context: piece.context.clone(),
                        kind: piece.context,
                        english: piece.english,
                        files: vec![id.clone()],
                    });
                }
            }
        }
    }
    Ok(found)
}

/// The pieces of the pages: a piece on two pages or more belongs in the shared catalog.
fn site_entries(pages: &[SitePage]) -> Vec<Entry> {
    let mut on: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
    for page in pages {
        for piece in &page.pieces {
            on.entry((piece.context, piece.english.as_str())).or_default().insert(page.name.as_str());
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for piece in pages.iter().flat_map(|page| &page.pieces) {
        let key = (piece.context, piece.english.as_str());
        if !seen.insert(key) {
            continue;
        }
        let held = on.get(&key);
        let file = match held.and_then(|held| held.first()) {
            Some(only) if held.is_some_and(|held| held.len() == 1) => (*only).to_owned(),
            _ => COMMON.to_owned(),
        };
        out.push(Entry {
            area: Area::Site,
            context: piece.context.to_owned(),
            kind: piece.kind.to_owned(),
            english: piece.english.clone(),
            files: vec![file],
        });
    }
    out
}

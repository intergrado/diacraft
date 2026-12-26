//! The words of the window in a language, from the catalog the program reads: what a page and a sheet name a control with.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read as _;
use std::path::Path;

use diacraft_help::tables::{split_tsv_row, unescape};

/// The list of the window's words.
const SOURCE: &str = "i18n/app/source.tsv";

/// The most bytes of one of the two files that are read.
const MOST_BYTES: u64 = 4 * 1024 * 1024;

/// One row of a language's catalog of the window: where the window says the English, and the word it says there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub context: String,
    pub word: String,
    /// The files that hold the English in that context, as the window's list names them: empty when the list has no such row.
    pub files: String,
}

/// The words of the window in one language, by their English.
#[derive(Clone, Debug, Default)]
pub struct WindowWords {
    words: BTreeMap<String, Vec<(u8, Place)>>,
}

impl WindowWords {
    /// The words of the language `code`: its rows of the English texts of the window's list. A language with no catalog has none.
    pub fn of(root: &Path, code: &str) -> Result<WindowWords, String> {
        let list = text_of(&root.join(SOURCE))?;
        let listed: Option<BTreeSet<String>> =
            list.as_deref().map(|list| rows_of(list).filter_map(|columns| columns.get(1).and_then(|english| unescape(english))).collect());
        let files: BTreeMap<(String, String), String> = list.as_deref().map(files_of).unwrap_or_default();
        let path = root.join("i18n/app/locales").join(code).join("diacraft.tsv");
        let Some(catalog) = text_of(&path)? else { return Ok(WindowWords::default()) };
        let mut words: BTreeMap<String, Vec<(u8, Place)>> = BTreeMap::new();
        for columns in rows_of(&catalog) {
            let [context, english, translation] = columns.as_slice() else { continue };
            let (Some(english), Some(word)) = (unescape(english), unescape(translation)) else { continue };
            if listed.as_ref().is_some_and(|listed| !listed.contains(&english)) {
                continue;
            }
            // The ribbon's word first, then the word with no context, then any other.
            let rank = match *context {
                "ribbon" => 0,
                "" => 1,
                _ => 2,
            };
            let files = files.get(&((*context).to_owned(), english.clone())).cloned().unwrap_or_default();
            words.entry(english).or_default().push((rank, Place { context: (*context).to_owned(), word, files }));
        }
        for places in words.values_mut() {
            places.sort_by_key(|(rank, _)| *rank);
        }
        Ok(WindowWords { words })
    }

    /// The window's word for the English text, when it has one: the ribbon's, else the one with no context.
    pub fn get(&self, english: &str) -> Option<&str> {
        self.words.get(english).and_then(|places| places.first()).map(|(_, place)| place.word.as_str())
    }

    /// Each word that the window has for the English text, the one of [`WindowWords::get`] first, with the places that say it.
    pub fn said(&self, english: &str) -> Vec<(&str, Vec<&Place>)> {
        let mut out: Vec<(&str, Vec<&Place>)> = Vec::new();
        for (_, place) in self.words.get(english).into_iter().flatten() {
            match out.iter_mut().find(|(word, _)| *word == place.word) {
                Some((_, places)) => places.push(place),
                None => out.push((&place.word, vec![place])),
            }
        }
        out
    }
}

/// The files of each row of the window's list, by its context and English.
fn files_of(list: &str) -> BTreeMap<(String, String), String> {
    rows_of(list)
        .filter_map(|columns| {
            let [context, english, files, ..] = columns.as_slice() else { return None };
            Some((((*context).to_owned(), unescape(english)?), unescape(files)?))
        })
        .collect()
}

/// The columns of the rows of a table, comments and blank lines left out.
fn rows_of(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).map(split_tsv_row)
}

/// The text of the file at `path`; none when it is not there.
fn text_of(path: &Path) -> Result<Option<String>, String> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut text = String::new();
    file.take(MOST_BYTES + 1).read_to_string(&mut text).map_err(|e| format!("{}: {e}", path.display()))?;
    if text.len() as u64 > MOST_BYTES {
        return Err(format!("{}: over {MOST_BYTES} bytes", path.display()));
    }
    Ok(Some(text))
}

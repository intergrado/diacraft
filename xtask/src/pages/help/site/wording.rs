//! The words a help page says beside its topic's, in the language of the page: the window's for its names, and the shared catalog's of the website for the
//! page's own. An English page says the English.

use std::collections::BTreeMap;
use std::path::Path;

use super::phrases;
use crate::pages::help::translated::pieces;
use crate::pages::help::translated::window_words::WindowWords;

/// The most bytes of a language's shared catalog that are read.
const MOST_BYTES: u64 = 2 * 1024 * 1024;

/// The words of one page.
#[derive(Clone, Debug, Default)]
pub struct Wording {
    /// Whether these are a language's words.
    own: bool,
    window: WindowWords,
    /// The translations of the shared catalog, by context and English.
    said: BTreeMap<(String, String), String>,
}

impl Wording {
    /// The words of the English pages.
    pub fn english() -> Wording {
        Wording::default()
    }

    /// The words of the pages of the language `code`: a word with no translation is said in English.
    pub fn of(root: &Path, code: &str) -> Result<Wording, String> {
        let path = root.join("i18n/site").join(code).join("common.tsv");
        let text = match std::fs::File::open(&path) {
            Ok(file) => read(&path, file)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let said = pieces::rows(&text).into_iter().map(|row| ((row.context, row.english), row.translation)).collect();
        Ok(Wording { own: true, window: WindowWords::of(root, code)?, said })
    }

    /// Whether the pages are the English ones.
    pub fn is_english(&self) -> bool {
        !self.own
    }

    /// The translation of the shared catalog's row of `context`, or the English.
    pub fn row<'a>(&'a self, context: &str, english: &'a str) -> &'a str {
        self.said.get(&(context.to_owned(), english.to_owned())).map_or(english, String::as_str)
    }

    /// A phrase of the help's pages ([`phrases`]).
    pub fn phrase<'a>(&'a self, english: &'a str) -> &'a str {
        self.row(phrases::CONTEXT, english)
    }

    /// The word the window has for `english`, or the English.
    pub fn window<'a>(&'a self, english: &'a str) -> &'a str {
        self.window.get(english).unwrap_or(english)
    }

    /// The keys of both platforms, as a command's link says them.
    pub fn both_keys(&self, pc: &str, mac: &str) -> String {
        self.phrase(phrases::BOTH_KEYS).replace("{pc}", pc).replace("{mac}", mac)
    }

    /// The key that only a Mac has.
    pub fn mac_keys(&self, mac: &str) -> String {
        self.phrase(phrases::MAC_KEYS).replace("{mac}", mac)
    }
}

fn read(path: &Path, file: std::fs::File) -> Result<String, String> {
    let mut text = String::new();
    std::io::Read::read_to_string(&mut std::io::Read::take(file, MOST_BYTES + 1), &mut text).map_err(|e| format!("{}: {e}", path.display()))?;
    if text.len() as u64 > MOST_BYTES {
        return Err(format!("{}: over {MOST_BYTES} bytes", path.display()));
    }
    Ok(text)
}

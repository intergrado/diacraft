//! A language's catalog as the commands rewrite it: the comment lines at its head, then its rows in the order the list writes them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::extract::{escape, unescape};
use super::{CATALOG, LOCALES};

/// The most bytes read of a catalog or of a file of translations: a larger file is not what it is named.
pub const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// A catalog, read for a rewrite.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    /// The comment and blank lines before the first row, each with its line end.
    pub head: String,
    /// The translation of each row, as a file writes it: with its escapes.
    pub rows: BTreeMap<Key, String>,
}

/// A row's key: the context and the English text, as they are read.
pub type Key = (String, String);

impl Catalog {
    /// Where the catalog of `code` is.
    pub fn path(root: &Path, code: &str) -> PathBuf {
        root.join(LOCALES).join(code).join(CATALOG)
    }

    /// The catalog of `code` under `root`: an empty one when the language has no file yet.
    pub fn read(root: &Path, code: &str) -> Result<Catalog, String> {
        let path = Self::path(root, code);
        if !path.exists() {
            return Ok(Catalog::default());
        }
        let text = read_bounded(&path)?;
        Catalog::parse(&text).map_err(|why| format!("{}: {why}", path.display()))
    }

    /// Reads catalog text. A line that a rewrite would lose or change is an error: a row that is not three columns or has an unknown escape, and a comment
    /// after the first row. Of a row given twice the first stays, as the programs read it.
    pub fn parse(text: &str) -> Result<Catalog, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut catalog = Catalog::default();
        for (at, line) in text.lines().enumerate() {
            let number = at.saturating_add(1);
            if line.is_empty() || line.starts_with('#') {
                if catalog.rows.is_empty() {
                    catalog.head.push_str(line);
                    catalog.head.push('\n');
                } else if line.starts_with('#') {
                    return Err(format!("line {number}: a comment after the first row, which a rewrite would lose"));
                }
                continue;
            }
            let columns: Vec<&str> = line.split('\t').collect();
            let [context, english, translation] = columns.as_slice() else {
                return Err(format!("line {number}: {} columns, not 3", columns.len()));
            };
            let key = |column: &str| unescape(column).map_err(|why| format!("line {number}: {why}"));
            catalog.rows.entry((key(context)?, key(english)?)).or_insert_with(|| (*translation).to_owned());
        }
        Ok(catalog)
    }

    /// The catalog as it is committed.
    pub fn text(&self) -> String {
        let mut out = self.head.clone();
        for ((context, english), translation) in &self.rows {
            out.push_str(&format!("{}\t{}\t{translation}\n", escape(context), escape(english)));
        }
        out
    }

    /// Writes the catalog of `code` under `root`, making its folder.
    pub fn write(&self, root: &Path, code: &str) -> Result<(), String> {
        let path = Self::path(root, code);
        let show = |why: std::io::Error| format!("{}: {why}", path.display());
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(show)?;
        }
        std::fs::write(&path, self.text()).map_err(show)
    }
}

/// The text of `path`, refused when it is larger than [`MAX_BYTES`].
pub fn read_bounded(path: &Path) -> Result<String, String> {
    let show = |why: std::io::Error| format!("{}: {why}", path.display());
    let file = std::fs::File::open(path).map_err(show)?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut std::io::Read::take(file, MAX_BYTES + 1), &mut text).map_err(show)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(format!("{}: larger than {MAX_BYTES} bytes", path.display()));
    }
    Ok(text)
}

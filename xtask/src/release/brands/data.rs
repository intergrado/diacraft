//! The data the scan of names reads line by line ([`Kind::Data`](super::Kind::Data)): the `.tsv` files of the crates and the apps outside their
//! tests, the window's words (`i18n/app/`: the list they are translated from, and a catalog and a glossary for each language), and the text of
//! the sample diagrams' scripts and of the icons' sources.

use std::path::Path;

use super::{COMPARED_NAMES, allowed_in, has_word, is_test_path, kind_of, without_allowed};

/// The folder of the window's words.
pub const WORDS: &str = "i18n/app/";

/// The fewest files of the window's words the scan reads in this repository: the list, and a catalog and a glossary for each of its seven languages.
pub const FEWEST_WORD_FILES: usize = 15;

/// The extensions of the text a sample diagram's script or an icon's source is written in; their pictures are not read.
const SHIPPED_TEXT: [&str; 3] = ["jsonl", "svg", "toml"];

/// The folder of the window's allowlist: a line of it is `path :: line`, a line of that file.
const ALLOW_LIST: &str = "i18n/app/lint-allow/";

/// Fails when `files` holds fewer files of the window's words that the scan reads than this repository has: a folder that moved would leave the scan
/// with nothing to read, and so nothing to report.
pub fn enough_words(files: &[String]) -> Result<(), String> {
    let read = files.iter().filter(|path| path.starts_with(WORDS) && kind_of(path).is_some()).count();
    if read < FEWEST_WORD_FILES {
        return Err(format!("brands: the scan reads only {read} files of the window's words under {WORDS}, fewer than {FEWEST_WORD_FILES}"));
    }
    Ok(())
}

/// `cargo xtask brands` on this repository: the floor of the files it reads and no list entry for a file that is gone, then [`super::run`].
pub fn run_with_floor(root: &Path) -> Result<(), String> {
    let files = crate::repo_files(root)?;
    enough_words(&files)?;
    super::gone::check(&files, &super::gone::LISTS)?;
    super::run(root)
}

/// Whether `path` is data the program or the project ships as text.
pub(super) fn is_data(path: &str) -> bool {
    let under = |tops: &[&str]| tops.iter().any(|top| path.starts_with(top));
    path.starts_with(WORDS)
        || path.ends_with(".tsv") && under(&["crates/", "apps/"]) && !is_test_path(path)
        || under(&["samples/", "assets/"]) && path.rsplit_once('.').is_some_and(|(_, extension)| SHIPPED_TEXT.contains(&extension))
}

/// The names `PRODUCT_USES` allows in the line `line` of `path`: those of the file, and, in a line of the window's allowlist, those of the file whose line it quotes, since that line holds them as a use there
/// already.
pub fn uses_of_line(path: &str, line: &str) -> Vec<&'static str> {
    let mut uses = allowed_in(path);
    if let Some((quoted, _)) = line.split_once(" :: ").filter(|_| path.starts_with(ALLOW_LIST)) {
        uses.extend(allowed_in(quoted));
    }
    uses
}

/// The hits `found` in the data file `path` of `text`, but those of a name of [`COMPARED_NAMES`] on a row of the window's words whose English text,
/// its second column, holds it (`Copy as draw.io Diagram`): a translation of the row keeps the name. And but those of a line of the window's allowlist that quotes a line whose file may hold the
/// name ([`uses_of_line`]).
pub(super) fn but_the_names_of_the_english(
    path: &str,
    text: &str,
    mut found: Vec<(usize, &'static str, String)>,
) -> Vec<(usize, &'static str, String)> {
    if path.starts_with(WORDS) {
        let rows: Vec<&str> = text.lines().collect();
        found.retain(|&(line, term, _)| {
            let row = line.checked_sub(1).and_then(|at| rows.get(at)).copied().unwrap_or_default();
            let english = row.split('\t').nth(1);
            let compared = COMPARED_NAMES.contains(&term) && english.is_some_and(|english| has_word(&english.to_ascii_lowercase(), term));
            let quoted = path.starts_with(ALLOW_LIST) && !has_word(&without_allowed(row, &uses_of_line(path, row)).to_ascii_lowercase(), term);
            !(compared || quoted)
        });
    }
    found
}

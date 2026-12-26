//! The words of the help pages of the programs, which a catalog keys by the context [`HELP_CONTEXT`] and the text on one line, and the language they are shown in.

use std::borrow::Cow;
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

use craft_i18n::Lang;

use crate::catalogs::Catalogs;
use crate::folder::{CATALOG_FILE, read_catalog};

// `HELP_ROWS`: the English of every row of the context `cli` of the list, written by `build.rs`.
include!(concat!(env!("OUT_DIR"), "/help_rows.rs"));

/// The context of the rows of the help pages.
pub const HELP_CONTEXT: &str = "cli";

/// The catalogs and the language the help is shown in, when that is not English.
static SHOWN: OnceLock<(&'static Catalogs, Lang)> = OnceLock::new();

/// `text` on one line: each run of blanks and line breaks is one blank, and none stands at either end. It is the English of a row of the help.
pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether `catalogs` holds enough of the help's rows in `lang` for the help to be shown in it: at least half. Fewer show English, whole.
pub fn shows_help(catalogs: &Catalogs, lang: Lang) -> bool {
    let held = HELP_ROWS.iter().filter(|english| catalogs.get(lang, HELP_CONTEXT, english).is_some()).count();
    held.saturating_mul(2) >= HELP_ROWS.len()
}

/// Shows the help in the language `code` of `catalogs` from now on, when it is one of theirs, not English and holds enough of the help ([`shows_help`]). The first call
/// that says so holds for the life of the program.
pub fn show_help_in(catalogs: &'static Catalogs, code: &str) {
    if let Some(lang) = catalogs.lang(code)
        && lang != Lang::EN
        && shows_help(catalogs, lang)
    {
        // A second call keeps the first: a program chooses its language once.
        let _ = SHOWN.set((catalogs, lang));
    }
}

/// Whether the help is shown in another language than English.
pub fn help_is_translated() -> bool {
    SHOWN.get().is_some()
}

/// The words of the piece of a help page whose English is `english`: the translation in the language [`show_help_in`] chose, or `english` itself.
pub fn help_text(_key: &'static str, english: &'static str) -> Cow<'static, str> {
    let found = SHOWN.get().and_then(|(catalogs, lang)| catalogs.get(*lang, HELP_CONTEXT, &one_line(english)).map(str::to_owned));
    found.map_or(Cow::Borrowed(english), Cow::Owned)
}

/// The rows of the help that a program reads for the language `code`: those of the context `cli` of `folder`'s catalog (`<code>/diacraft.tsv`, read no further than a
/// catalog may be long), and those of `built_in` that it has no row for. A folder or a file that cannot be read adds nothing.
pub fn help_catalog(built_in: &str, folder: Option<&Path>, code: &str) -> String {
    let own = folder
        .map(|folder| folder.join(code).join(CATALOG_FILE))
        .filter(|path| path.is_file())
        .and_then(|path| read_catalog(&path).ok())
        .unwrap_or_default();
    let mut rows = String::new();
    let mut held = HashSet::new();
    for line in own.lines().chain(built_in.lines()) {
        let mut columns = line.trim_end_matches('\r').split('\t');
        if columns.next() != Some(HELP_CONTEXT) {
            continue;
        }
        if let Some(english) = columns.next()
            && held.insert(english)
        {
            rows.push_str(line.trim_end_matches('\r'));
            rows.push('\n');
        }
    }
    rows
}

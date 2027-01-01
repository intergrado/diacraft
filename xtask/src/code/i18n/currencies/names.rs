//! The names of currencies that the window shows, one for each English name of its table, with the code whose name CLDR gives for it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::code::i18n::catalog::read_bounded;
use crate::code::i18n::source::{Token, tokens};

/// The window's table of names: `("EUR", "Euro")` or `("EUR", nc_!("currency", "Euro"))`.
pub const TABLE_FILE: &str = "crates/ui-egui/src/panes/external_data/currency_names.rs";

/// The codes that a newer code of the same name replaced: PLN and PLZ, RUB and RUR, YUM and YUN, RSD and CSD.
const REPLACED: [&str; 4] = ["PLZ", "RUR", "YUN", "CSD"];

/// The most codes a table may hold: the table of currencies has 192.
const MOST_CODES: usize = 1_000;

/// A name of the window's table.
pub struct Name {
    pub english: String,
    /// The code in use that has the name.
    pub code: String,
}

/// The names of the table of [`TABLE_FILE`], by English name.
pub fn read(root: &Path) -> Result<Vec<Name>, String> {
    let source = read_bounded(&root.join(TABLE_FILE))?;
    let table = pairs(&source).ok_or_else(|| format!("{TABLE_FILE}: no table `const NAMES` of (code, name) pairs"))?;
    in_use(table)
}

/// The (code, English name) pairs of the array `const NAMES`: the first and the last literal of each of its tuples.
fn pairs(source: &str) -> Option<Vec<(String, String)>> {
    let (tokens, _) = tokens(source);
    let name = tokens.windows(2).position(|pair| matches!(pair, [Token::Ident(c), Token::Ident(n)] if c == "const" && n == "NAMES"))?;
    let start = name + tokens.get(name..)?.iter().position(|token| *token == Token::Punct('='))?;
    let mut found = Vec::new();
    let mut texts: Vec<&str> = Vec::new();
    let mut depth = 0usize;
    for token in tokens.get(start..)?.iter().skip_while(|token| **token != Token::Punct('[')) {
        match token {
            Token::Punct('(' | '[' | '{') => depth = depth.saturating_add(1),
            Token::Punct(')' | ']' | '}') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(found);
                }
                if depth == 1 {
                    let [code, .., english] = texts.as_slice() else { return None };
                    found.push(((*code).to_owned(), (*english).to_owned()));
                    texts.clear();
                }
            }
            Token::Text { text, .. } => texts.push(text),
            Token::Punct(_) | Token::Ident(_) => {}
        }
        if found.len() > MOST_CODES {
            return None;
        }
    }
    None
}

/// One name for each English name: of two codes of one name, the code that was not replaced.
fn in_use(table: Vec<(String, String)>) -> Result<Vec<Name>, String> {
    let mut codes = BTreeSet::new();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for (code, english) in table {
        if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_uppercase()) || english.is_empty() || !codes.insert(code.clone()) {
            return Err(format!("{TABLE_FILE}: the row ({code}, {english}) is no code of three capitals with a name, or the code is given twice"));
        }
        let replaced = |code: &str| REPLACED.contains(&code);
        match names.get(&english) {
            None => {
                names.insert(english, code);
            }
            Some(held) if replaced(held) && !replaced(&code) => {
                names.insert(english, code);
            }
            Some(held) if replaced(&code) && !replaced(held) => {}
            Some(held) => return Err(format!("{TABLE_FILE}: {held} and {code} are both in use and share the name {english}")),
        }
    }
    Ok(names.into_iter().map(|(english, code)| Name { english, code }).collect())
}

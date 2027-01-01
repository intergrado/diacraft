//! The English rows of the window's list of words, held to American spelling.
//!
//! The words of the window, the reasons of the engine, the tips and the two help pages of the programs are rows of it. The words people type in a search are too, and hold
//! both spellings, and so are the items of the shapes' own menus, which stand as the shapes have them.

use std::collections::BTreeSet;

use super::{describe, of_line};
use crate::pages::docs_check::style::inline;

/// The contexts that are not judged: the words people type to find a control, and the items that a built-in shape brings to its menu, which its drawing holds.
const NOT_JUDGED: [&str; 2] = ["tip.words", "shape.menu"];

/// The findings of the list `list`, whose rows are a context, the English, the files that hold it and a note: each with its line in `path` and those files. `names` are the names
/// that pass, and so do the names of parameters (`` `glow_colour` ``) and of values (`{MAX_COLOURS}`).
pub fn problems(path: &str, list: &str, names: &BTreeSet<String>) -> Vec<String> {
    let mut found = Vec::new();
    for (n, line) in (1..).zip(list.lines()).filter(|(_, line)| !line.starts_with('#')) {
        let mut cells = line.split('\t');
        let (Some(context), Some(english)) = (cells.next(), cells.next()) else { continue };
        if !NOT_JUDGED.contains(&context) {
            let places = cells.next().unwrap_or_default();
            found.extend(of_line(n, &words_of(english), names).iter().map(|british| format!("{}, in {places}", describe(path, british))));
        }
    }
    found
}

/// The words of a row: with no code span and no name of a value, and with its line breaks and tabs as spaces.
fn words_of(english: &str) -> String {
    let text = inline::drop_code_spans(&english.replace("\\n", " ").replace("\\t", " "));
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        out.push(' ');
        // A brace that nothing closes opens no name.
        rest = after.split_once('}').map_or(after, |(_, next)| next);
    }
    out.push_str(rest);
    out
}

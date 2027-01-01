//! The reasons of one language's catalog, and whether a text can be matched with them in a bounded number of steps.

mod branching;

use std::borrow::Cow;
use std::sync::OnceLock;

use craft_i18n::catalog::unescape;

use crate::limits::{MAX_REASON_BYTES, MAX_REASON_STEPS};
use branching::Branching;

/// How the rows of the reasons begin: their contexts, with the tab after them.
const CONTEXTS: [&str; 2] = ["@msg\t", "@msgplural\t"];

/// The reasons of one language's catalog.
///
/// A text is matched with a row by trying each place where the row's words stand in it. A row with several places and a text that repeats the words between them have very many
/// ways, so a long text of a file or a program could hold the window up. The ways are counted before a text is matched.
pub(super) struct Messages {
    /// The code of the language.
    pub(super) code: String,
    /// The catalog's text, or its rows of the reasons alone.
    text: Cow<'static, str>,
    /// The rows with more than one way to match a text, read when the first reason is looked up.
    branching: OnceLock<Vec<Branching>>,
}

impl Messages {
    /// The reasons of a catalog built into the program.
    pub(super) fn built_in(code: &str, text: &'static str) -> Messages {
        Messages { code: code.to_owned(), text: Cow::Borrowed(text), branching: OnceLock::new() }
    }

    /// The reasons of a catalog read while the program runs.
    pub(super) fn read(code: &str, text: &str) -> Messages {
        let mut rows = String::new();
        for line in reason_rows(text) {
            rows.push_str(line);
            rows.push('\n');
        }
        Messages { code: code.to_owned(), text: Cow::Owned(rows), branching: OnceLock::new() }
    }

    /// The steps `text` takes to match with the rows, or more than [`MAX_REASON_STEPS`] when it takes more: a count of them stops there. A text past [`MAX_REASON_BYTES`] is
    /// looked up by an exact row alone, which takes none.
    pub(super) fn steps(&self, text: &str) -> usize {
        if text.len() > MAX_REASON_BYTES {
            return 0;
        }
        let branching =
            self.branching.get_or_init(|| reason_rows(&self.text).flat_map(templates_of).filter_map(|template| Branching::of(&template)).collect());
        together(branching.iter().map(|template| template.steps(text)))
    }
}

/// The sum of `counts`, or more than [`MAX_REASON_STEPS`] when it is more: the counting stops there.
fn together(counts: impl Iterator<Item = usize>) -> usize {
    let mut steps = 0_usize;
    for count in counts {
        steps = steps.saturating_add(count);
        if steps > MAX_REASON_STEPS {
            break;
        }
    }
    steps
}

/// The lines of catalog text that are rows of a reason.
fn reason_rows(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|line| CONTEXTS.iter().any(|context| line.starts_with(context)))
}

/// The English texts of a row: one, or the two forms of a count. A row whose English cannot be read has none: the lookups leave it out too.
fn templates_of(row: &str) -> Vec<String> {
    let source = row.split('\t').nth(1).and_then(|source| unescape(source).ok()).unwrap_or_default();
    if row.starts_with("@msgplural") { source.split('|').map(str::to_owned).collect() } else { vec![source] }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/i18n/src/catalogs/messages/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/i18n/src/catalogs/messages/kani_proofs.rs"]
mod kani_proofs;

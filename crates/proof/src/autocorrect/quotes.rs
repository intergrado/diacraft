//! The quotation marks that stand for the straight ones.

use diacraft_doc::lang::{Tag, quotes};

/// The space inside a French pair of guillemets.
const NO_BREAK_SPACE: char = '\u{a0}';

/// The marks that stand for `"` and `'` in one language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quotes {
    /// The marks for `"`: `“` and `”` in English.
    pub open: char,
    pub close: char,
    /// The marks for `'`: `‘` and `’` in English.
    pub open_inner: char,
    pub close_inner: char,
    /// The space after `open`, and the one before `close`: a no-break space in French.
    pub after_open: Option<char>,
    pub before_close: Option<char>,
}

impl Quotes {
    /// The marks of a language: the outer pair of CLDR for `"`, and for `'` its inner pair where that is a pair of single marks. A language whose inner pair is
    /// made of double marks (`“ ”` in Italian, the guillemets again in French) has `‘ ’` for `'`, so that the key of one stroke gives a mark of one stroke.
    pub fn of(language: &Tag) -> Quotes {
        let marks = quotes(language);
        let one = |mark: &str, other: char| mark.chars().next().unwrap_or(other);
        let (open_inner, close_inner) = (one(marks.open_inner, '‘'), one(marks.close_inner, '’'));
        let single = |c: char| matches!(c, '\u{2018}'..='\u{201b}' | '‹' | '›');
        let (open_inner, close_inner) = if single(open_inner) && single(close_inner) { (open_inner, close_inner) } else { ('‘', '’') };
        let space = (language.primary() == "fr").then_some(NO_BREAK_SPACE);
        Quotes { open: one(marks.open, '“'), close: one(marks.close, '”'), open_inner, close_inner, after_open: space, before_close: space }
    }

    /// The pair for `"` (`outer`) or for `'`.
    pub(super) fn pair(&self, outer: bool) -> (char, char) {
        if outer { (self.open, self.close) } else { (self.open_inner, self.close_inner) }
    }

    /// The opening mark with its space.
    pub(super) fn opening(&self, outer: bool) -> String {
        let space = if outer { self.after_open } else { None };
        std::iter::once(self.pair(outer).0).chain(space).collect()
    }

    /// The closing mark with its space.
    pub(super) fn closing(&self, outer: bool) -> String {
        let space = if outer { self.before_close } else { None };
        space.into_iter().chain(std::iter::once(self.pair(outer).1)).collect()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/quotes/tests.rs"]
mod tests;

//! What the rules ask of the language a text is typed in.

use diacraft_doc::lang::{ScriptKind, Tag, has_letter_case, is_no_language, is_right_to_left, parse, script_of_language};

use super::MAX_BEFORE_CHARS;
use super::characters::is_east_asian_or_right_to_left;

/// The language a text is typed in.
pub(super) struct Language {
    tag: Tag,
}

impl Language {
    /// The language of the tag `text`. `None` when it means no language, whose text is never corrected, or is no tag.
    pub(super) fn of(text: &str) -> Option<Language> {
        if is_no_language(text) {
            return None;
        }
        parse(text).ok().map(|tag| Language { tag })
    }

    pub(super) fn is_english(&self) -> bool {
        self.tag.primary() == "en"
    }

    /// The English of the United States, whose keyboard makes fractions.
    pub(super) fn is_american(&self) -> bool {
        self.is_english() && self.tag.region() == Some("US")
    }

    /// Dutch, where a word begins with the two capitals of `IJ`.
    pub(super) fn is_dutch(&self) -> bool {
        self.tag.primary() == "nl"
    }

    /// Turkish, Azerbaijani and Crimean Tatar, which pair `i` with `İ` and `ı` with `I`.
    pub(super) fn is_turkic(&self) -> bool {
        matches!(self.tag.primary(), "tr" | "az" | "crh")
    }

    /// German, French and Italian, which write `1'000` with a straight mark.
    pub(super) fn parts_thousands_with_a_mark(&self) -> bool {
        matches!(self.tag.primary(), "de" | "fr" | "it")
    }

    /// Whether the language is written with capitals: the rules of capitals act in no other.
    pub(super) fn has_capitals(&self) -> bool {
        has_letter_case(&self.tag)
    }

    /// Whether the replacement list alone acts on a text: its letters are all East Asian or right to left, or it has no letter and its language is written so.
    pub(super) fn takes_only_the_list(&self, text: &[char], after: &str) -> bool {
        let mut letters = text.iter().copied().chain(after.chars().take(MAX_BEFORE_CHARS)).filter(|c| c.is_alphabetic()).peekable();
        if letters.peek().is_none() {
            return is_right_to_left(&self.tag) || script_of_language(&self.tag) == Some(ScriptKind::Asian);
        }
        letters.all(is_east_asian_or_right_to_left)
    }
}

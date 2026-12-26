//! A word of a query, folded as a word of the display language and as an English one.

use super::american::american;
use super::{Casing, query_words, starts_word};

/// A word of a query, folded as a word of the display language and as an English one, in the spelling typed and in the American one.
///
/// The two foldings differ in Turkish and Azerbaijani alone: a typed `INSERT` is `ınsert` by their rule for the letters i, and the English word it means is `insert`. A typed
/// `colour` is also `color`, as Help and the window write it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryWord {
    own: String,
    /// The word by Unicode's default casing, when that is another.
    english: Option<String>,
    /// The English word in American spelling, when that is another.
    american: Option<String>,
}

impl QueryWord {
    /// The words of a query, as [`query_words`] cuts them. The casing changes letters into letters, so both foldings have the same words.
    pub fn of(query: &str, casing: Casing) -> Vec<QueryWord> {
        let mut english = match casing {
            Casing::Standard => Vec::new(),
            Casing::Turkic => query_words(query, Casing::Standard),
        }
        .into_iter();
        let both = |own: String| {
            let english = english.next().filter(|word| *word != own);
            let american = american(english.as_deref().unwrap_or(&own));
            QueryWord { own, english, american }
        };
        query_words(query, casing).into_iter().map(both).collect()
    }

    /// The word as each folding and spelling has it, that of the display language first.
    pub fn foldings(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.own.as_str()).chain(self.english.as_deref()).chain(self.american.as_deref())
    }

    /// Whether the word is the start of `word`, a folded word, as [`starts_word`] says.
    pub fn starts(&self, word: &str) -> bool {
        self.foldings().any(|typed| starts_word(word, typed))
    }
}

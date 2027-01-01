//! The reasons looked up last, each with its answer: a dialog asks for the same one in every frame.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use craft_i18n::Lang;

use crate::catalogs::Catalogs;
use crate::limits::{MAX_KEPT_REASONS, MAX_REASON_BYTES};

/// The answers of the language shown now.
static KEPT: Mutex<Kept> = Mutex::new(Kept::new());

/// Answers of one language of one set of catalogs, [`MAX_KEPT_REASONS`] at most.
struct Kept {
    /// Whose answers they are.
    of: Option<(&'static Catalogs, Lang)>,
    /// The answer to each English text, and when it was last asked for.
    answers: BTreeMap<String, (String, u64)>,
    /// The questions so far.
    asked: u64,
}

impl Kept {
    const fn new() -> Kept {
        Kept { of: None, answers: BTreeMap::new(), asked: 0 }
    }

    /// Lets go of the answers unless they are those of `language` in `catalogs`: the language was changed, other catalogs were installed or one was fetched.
    fn hold_for(&mut self, catalogs: &'static Catalogs, language: Lang) {
        if !self.of.is_some_and(|(held, of)| std::ptr::eq(held, catalogs) && of == language) {
            self.answers.clear();
            self.of = Some((catalogs, language));
        }
    }

    /// The answer to `english`, when it is kept.
    fn get(&mut self, english: &str) -> Option<String> {
        self.asked = self.asked.saturating_add(1);
        let (answer, asked) = self.answers.get_mut(english)?;
        *asked = self.asked;
        Some(answer.clone())
    }

    /// Keeps `answer` to `english`, in the place of the one that was not asked for the longest when there is no room.
    fn put(&mut self, english: &str, answer: &str) {
        if self.answers.len() >= MAX_KEPT_REASONS {
            let oldest = self.answers.iter().min_by_key(|(_, (_, asked))| *asked).map(|(english, _)| english.clone());
            if let Some(oldest) = oldest {
                self.answers.remove(&oldest);
            }
        }
        self.answers.insert(english.to_owned(), (answer.to_owned(), self.asked));
    }
}

/// `english`, a finished reason, in `language` of `catalogs`: the answer kept, or one looked up now. A text past [`MAX_REASON_BYTES`] is looked up each time.
pub(crate) fn answer(catalogs: &'static Catalogs, language: Lang, english: &str) -> String {
    if english.len() > MAX_REASON_BYTES {
        return catalogs.reason(language, english);
    }
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    kept.hold_for(catalogs, language);
    kept.get(english).unwrap_or_else(|| {
        let answer = catalogs.reason(language, english);
        kept.put(english, &answer);
        answer
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/i18n/src/kept/tests.rs"]
mod tests;

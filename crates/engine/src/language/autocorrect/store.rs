//! What a session keeps for AutoCorrect: the options, the replacement lists as the person's folder has them with what the commands changed, and what was read of them, so that
//! a key typed reads no file.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_prefs::AutoCorrectPrefs;
use diacraft_proof::autocorrect::{Exceptions, Replacements, Rules};

use super::AutoCorrectSetup;
use crate::shown;

/// The most languages whose parsed list is kept: a drawing names far fewer, and past this the lists are read again.
const MAX_PARSED: usize = 128;

/// What a session keeps for AutoCorrect.
#[derive(Default)]
pub(crate) struct AutoCorrectStore {
    /// The options and the person's own entries of the two exception lists.
    pub prefs: AutoCorrectPrefs,
    /// Whether a change is kept nowhere after the run.
    pub kept_nowhere: bool,
    /// The bytes of each list's file, by primary subtag: a language with none has the list DiaCraft carries for it.
    files: BTreeMap<String, Vec<u8>>,
    /// The lists whose file could not be read, by primary subtag, with why.
    unread: BTreeMap<String, String>,
    parsed: BTreeMap<String, Listed>,
    exceptions: Option<Arc<Exceptions>>,
}

/// A replacement list as a session holds it.
#[derive(Clone)]
pub(crate) struct Listed {
    pub list: Arc<Replacements>,
    /// Why the person's file cannot be read, in words: the list DiaCraft carries stands for it, and the file is not written.
    pub problem: Option<String>,
}

impl AutoCorrectStore {
    /// Takes the person's settings, in place of what was kept and read.
    pub fn set_up(&mut self, setup: AutoCorrectSetup) {
        self.prefs = setup.options;
        self.kept_nowhere = setup.kept_nowhere;
        self.files = setup.lists.into_iter().collect();
        self.unread = setup.unread.into_iter().collect();
        self.parsed.clear();
        self.exceptions = None;
    }

    /// The switches the rules act by.
    pub fn rules(&self) -> Rules {
        let p = &self.prefs;
        Rules {
            replace_text: p.replace_text,
            caps_lock: p.caps_lock,
            two_initial_capitals: p.two_initial_capitals,
            day_names: p.day_names,
            sentence_capitals: p.sentence_capitals,
            smart_quotes: p.smart_quotes,
            fractions: p.fractions,
            ordinals: p.ordinals,
            dashes: p.dashes,
            arrows_and_faces: p.arrows_and_faces,
        }
    }

    /// The replacement list of the language whose primary subtag is `language`.
    pub fn list(&mut self, language: &str) -> Listed {
        if let Some(listed) = self.parsed.get(language) {
            return listed.clone();
        }
        let listed = self.read(language);
        if let Some(why) = &listed.problem {
            log::warn!("the AutoCorrect list `{}` cannot be read, so the list of DiaCraft is used: {}", shown(language, 8), shown(why, 200));
        }
        if self.parsed.len() >= MAX_PARSED {
            self.parsed.clear();
        }
        self.parsed.insert(language.to_owned(), listed.clone());
        listed
    }

    /// The primary subtags of the languages with a list: English, which DiaCraft carries one for, and each the person has a file for.
    pub fn languages(&self) -> BTreeSet<String> {
        std::iter::once("en".to_owned()).chain(self.files.keys().chain(self.unread.keys()).cloned()).collect()
    }

    /// Whether the person has a file for `language`, readable or not.
    pub fn has_file(&self, language: &str) -> bool {
        self.files.contains_key(language) || self.unread.contains_key(language)
    }

    /// The count of the lists the person has files of.
    pub fn file_count(&self) -> usize {
        self.files.keys().filter(|language| !self.unread.contains_key(*language)).count().saturating_add(self.unread.len())
    }

    /// Puts `list` in the place of the person's list of `language`, which the change that was recorded writes to the file.
    pub fn keep(&mut self, language: &str, list: Replacements) {
        self.files.insert(language.to_owned(), list.write());
        self.parsed.insert(language.to_owned(), Listed { list: Arc::new(list), problem: None });
    }

    /// The exception lists: those DiaCraft carries with the person's own.
    pub fn exceptions(&mut self) -> Arc<Exceptions> {
        let own = &self.prefs.exceptions;
        Arc::clone(self.exceptions.get_or_insert_with(|| Arc::new(Exceptions::with(&own.initial_caps, &own.first_letter))))
    }

    /// Takes `next` as the options and the person's own exceptions.
    pub fn set_prefs(&mut self, next: AutoCorrectPrefs) {
        self.prefs = next;
        self.exceptions = None;
    }

    fn read(&self, language: &str) -> Listed {
        let standing = || Arc::new(Replacements::default_for(language));
        if let Some(why) = self.unread.get(language) {
            return Listed { list: standing(), problem: Some(why.clone()) };
        }
        match self.files.get(language).map(|bytes| Replacements::parse(bytes)) {
            Some(Ok(list)) => Listed { list: Arc::new(list), problem: None },
            Some(Err(why)) => Listed { list: standing(), problem: Some(why.to_string()) },
            None => Listed { list: standing(), problem: None },
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/language/autocorrect/store/tests.rs"]
mod tests;

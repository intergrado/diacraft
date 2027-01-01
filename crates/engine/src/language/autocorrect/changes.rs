//! The changes of the AutoCorrect settings a command makes: the session keeps them at once and the profile saves them.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_prefs::{AutoCorrectPrefs, FileKind, FileName, ProfileChange, SharedFileEdit};

use super::list_edit::ListEdit;
use super::setup::MAX_LISTS;
use super::store::Listed;
use crate::language::proof::Proofing;

/// The words a change is saved with in a run that keeps no settings.
const NOT_KEPT: &str = "this run keeps no settings, so nothing is written";

/// What a change of the settings did.
pub(crate) struct Written {
    /// Whether the settings changed.
    pub changed: bool,
    /// Why the change is not saved, in words; none when it is.
    pub unsaved: Option<String>,
}

impl Proofing {
    /// The options and the person's own exceptions.
    pub(crate) fn autocorrect_prefs(&self) -> &AutoCorrectPrefs {
        &self.autocorrect.prefs
    }

    /// The primary subtags of the languages with a replacement list.
    pub(crate) fn autocorrect_languages(&self) -> BTreeSet<String> {
        self.autocorrect.languages()
    }

    /// The replacement list of the language whose primary subtag is `language`.
    pub(crate) fn autocorrect_list(&mut self, language: &str) -> Listed {
        self.autocorrect.list(language)
    }

    /// Changes one row of the list of `edit.language`, in the session and in the person's file.
    ///
    /// # Errors
    ///
    /// The words for why nothing changes: the file cannot be read, a text or the list is past its limit, or there are as many lists as DiaCraft keeps.
    pub(crate) fn change_autocorrect_list(&mut self, edit: ListEdit) -> Result<Written, String> {
        let language = edit.language.clone();
        let listed = self.autocorrect.list(&language);
        if let Some(why) = listed.problem {
            return Err(format!("the AutoCorrect list of `{language}` cannot be read, so it is not written over: {why}"));
        }
        let mut next = (*listed.list).clone();
        if !edit.apply(&mut next).map_err(|why| why.to_string())? {
            return Ok(Written { changed: false, unsaved: None });
        }
        if !self.autocorrect.has_file(&language) && self.autocorrect.file_count() >= MAX_LISTS {
            return Err(format!("at most {MAX_LISTS} replacement lists are kept"));
        }
        let file = FileName::new(FileKind::AutoCorrect, &format!("{language}.tsv")).map_err(|why| why.to_string())?;
        let unsaved = self.save_autocorrect(ProfileChange::EditFile { file, edit: SharedFileEdit(Arc::new(edit)) });
        self.autocorrect.keep(&language, next);
        Ok(Written { changed: true, unsaved })
    }

    /// Takes `next` as the options and the person's own exceptions, and saves them.
    pub(crate) fn change_autocorrect_prefs(&mut self, next: AutoCorrectPrefs) -> Written {
        if next == self.autocorrect.prefs {
            return Written { changed: false, unsaved: None };
        }
        let unsaved = self.save_autocorrect(ProfileChange::AutoCorrect(Box::new(next.clone())));
        self.autocorrect.set_prefs(next);
        Written { changed: true, unsaved }
    }

    /// Records a change and says why it is not saved.
    fn save_autocorrect(&mut self, change: ProfileChange) -> Option<String> {
        let unsaved = self.record(change).err();
        if self.autocorrect.kept_nowhere { Some(NOT_KEPT.to_owned()) } else { unsaved }
    }
}

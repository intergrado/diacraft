//! The person's settings as a host gives them to a session.

use diacraft_prefs::{FileKind, Prefs, Profile, ProofingPrefs};
use std::path::PathBuf;

use crate::language::autocorrect::AutoCorrectSetup;

/// The person's settings as a host gives them to a session.
#[derive(Clone, Debug, Default)]
pub struct ProofingSetup {
    pub options: ProofingPrefs,
    /// The bytes of each custom dictionary file the person has, by its file name.
    pub files: Vec<(String, Vec<u8>)>,
    /// The listed dictionaries whose file could not be read, by file name, with why.
    pub unread: Vec<(String, String)>,
    /// The folder for the Hunspell pairs the person adds.
    pub person_dictionaries: Option<PathBuf>,
    /// The folder of the dictionary packs that ship with the program.
    pub shipped_dictionaries: Option<PathBuf>,
    /// The AutoCorrect options, exceptions and replacement lists.
    pub autocorrect: AutoCorrectSetup,
}

impl ProofingSetup {
    /// The options and the word lists of `profile`; a list that cannot be read is left out, and the person is told why when a command reads it. The folders are the
    /// host's to name.
    pub fn from_profile<T: Prefs>(profile: &Profile<T>) -> ProofingSetup {
        let options = profile.get().engine().proofing.clone();
        let mut listed = profile.list_files(FileKind::Dictionary).unwrap_or_default();
        listed.sort_by_key(|file| !options.dictionaries.iter().any(|entry| entry.file == file.file()));
        let (mut files, mut unread) = (Vec::new(), Vec::new());
        // At most the lists a person keeps and as many again that are no longer listed.
        for file in listed.into_iter().take(2 * diacraft_prefs::MAX_DICTIONARIES) {
            match profile.read_file(&file) {
                Ok(Some(bytes)) => files.push((file.file(), bytes)),
                // A file that is no longer listed is read by no command.
                Err(why) if options.dictionaries.iter().any(|entry| entry.file == file.file()) => unread.push((file.file(), why.to_string())),
                Ok(None) | Err(_) => {}
            }
        }
        let autocorrect = AutoCorrectSetup::from_profile(profile);
        ProofingSetup { options, files, unread, person_dictionaries: None, shipped_dictionaries: None, autocorrect }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/language/proof/state/proofing_setup/tests.rs"]
mod tests;

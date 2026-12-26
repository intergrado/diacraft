//! The person's AutoCorrect settings as a host gives them to a session.

use diacraft_prefs::{AutoCorrectPrefs, FileKind, Prefs, Profile};

/// The most replacement lists a person keeps.
pub(crate) const MAX_LISTS: usize = 64;

/// The person's AutoCorrect settings as a host gives them to a session.
#[derive(Clone, Debug, Default)]
pub struct AutoCorrectSetup {
    /// The options and the person's own entries of the two exception lists.
    pub options: AutoCorrectPrefs,
    /// The bytes of each replacement list the person has, by the primary subtag of its language.
    pub lists: Vec<(String, Vec<u8>)>,
    /// The lists whose file could not be read, by primary subtag, with why.
    pub unread: Vec<(String, String)>,
    /// Whether a change of the settings is kept nowhere after the run (`DIACRAFT_NO_PREFS`, a profile in memory), so that a command says it is not written.
    pub kept_nowhere: bool,
}

impl AutoCorrectSetup {
    /// The AutoCorrect settings of `profile`: its options and exception lists, and the bytes of the replacement lists in its folder. A list that cannot be read is named in
    /// `unread`, so that the default one is used and the file is not written over.
    pub fn from_profile<T: Prefs>(profile: &Profile<T>) -> AutoCorrectSetup {
        let options = profile.get().engine().autocorrect.clone();
        let (mut lists, mut unread) = (Vec::new(), Vec::new());
        for file in profile.list_files(FileKind::AutoCorrect).unwrap_or_default().into_iter().take(MAX_LISTS) {
            let language = file.stem().to_ascii_lowercase();
            match profile.read_file(&file) {
                Ok(Some(bytes)) => lists.push((language, bytes)),
                Ok(None) => {}
                Err(why) => unread.push((language, why.to_string())),
            }
        }
        AutoCorrectSetup { options, lists, unread, kept_nowhere: !profile.is_persistent() }
    }
}

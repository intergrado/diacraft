use super::*;
use diacraft_prefs::{DictionaryEntry, EnginePrefs, FileName, LocaleSource};

#[test]
fn a_listed_dictionary_is_taken_among_more_files_than_the_setup_keeps() {
    let mut profile = Profile::<EnginePrefs>::in_memory(LocaleSource::Fixed(None));
    for i in 0..64 {
        let file = FileName::new(FileKind::Dictionary, &format!("a{i:02}.dic")).unwrap();
        profile.write_file(&file, b"unlisted\n").unwrap();
    }
    let z = FileName::new(FileKind::Dictionary, "z.dic").unwrap();
    profile.write_file(&z, b"listed\n").unwrap();
    profile.update(|prefs| {
        prefs.proofing.dictionaries =
            vec![DictionaryEntry { name: "Z".to_owned(), file: "z.dic".to_owned(), language: "all".to_owned(), default: true }];
    });
    let setup = ProofingSetup::from_profile(&profile);
    let names: Vec<&str> = setup.files.iter().map(|(name, _)| name.as_str()).collect();
    assert!(setup.files.iter().any(|(name, bytes)| name == "z.dic" && bytes == b"listed\n"), "{names:?}");
}

/// A list on the person's list that cannot be opened is not silent: the command that reads it says why.
#[cfg(unix)]
#[test]
fn a_listed_dictionary_that_cannot_be_read_is_told_by_the_command_that_reads_it() {
    let dir = std::env::temp_dir().join(format!("diacraft-proofing-setup-{}", std::process::id()));
    let folder = dir.join("proofing").join("dictionaries");
    std::fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink(dir.join("gone.dic"), folder.join("away.dic")).unwrap();
    let (mut profile, _) = Profile::<EnginePrefs>::open(diacraft_prefs::Location::Dir(dir.clone()));
    profile.update(|prefs| {
        prefs.proofing.dictionaries =
            vec![DictionaryEntry { name: "Away".to_owned(), file: "away.dic".to_owned(), language: "all".to_owned(), default: true }];
    });
    let mut session = crate::Session::new();
    session.set_proofing(ProofingSetup::from_profile(&profile));
    let answer = session.execute("dictionary.words", &serde_json::json!({ "dictionary": "Away" }));
    std::fs::remove_dir_all(&dir).unwrap();
    let refused = answer.expect_err("the list cannot be read").to_string();
    assert!(refused.contains("away.dic"), "{refused}");
}

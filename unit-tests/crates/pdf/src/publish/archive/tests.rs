use super::*;

fn options(archive: bool, tags: bool) -> PublishOptions {
    PublishOptions { archive, tags, ..PublishOptions::default() }
}

#[test]
fn a_file_is_accessible_with_tags_and_a_language_and_basic_without_one() {
    assert_eq!(ArchiveLevel::of(&options(true, true), Some("en-US")), Some(ArchiveLevel::Accessible));
    assert_eq!(ArchiveLevel::of(&options(true, true), None), Some(ArchiveLevel::Basic));
    assert_eq!(ArchiveLevel::of(&options(true, false), Some("en-US")), Some(ArchiveLevel::Basic));
    assert_eq!(ArchiveLevel::of(&options(false, true), Some("en-US")), None);
    assert_eq!((ArchiveLevel::Accessible.name(), ArchiveLevel::Basic.name()), ("PDF/A-2a", "PDF/A-2b"));
}

#[test]
fn both_levels_have_a_check_of_their_own() {
    for (level, name) in [(ArchiveLevel::Basic, Archival::A2_B), (ArchiveLevel::Accessible, Archival::A2_A)] {
        let Ok(made) = level.configuration() else { panic!("{level:?} has a configuration") };
        assert_eq!(made.validators().archival(), Some(name));
    }
}

/// What a person reads when the check finds `errors`.
fn told(errors: Vec<ValidationError>) -> String {
    let validators = ArchiveLevel::Basic.configuration().map(|made| made.validators()).ok().expect("a configuration");
    let found = errors.into_iter().map(|error| (error, validators)).collect();
    let Failure(ExportError::Encode(words)) = ArchiveLevel::Basic.refused(WriteError::Serialization(Box::new(KrillaError::Validation(found)))) else {
        panic!("words")
    };
    words
}

#[test]
fn what_the_check_finds_is_said_once_each_in_words() {
    let found = vec![ValidationError::TooHighQNestingLevel, ValidationError::TooLongName, ValidationError::TooLongString];
    assert_eq!(told(found), "the drawing cannot be an archive file (PDF/A-2b): it has a text that is too long, shapes nested too deeply");
    let words = told(vec![ValidationError::ImageInterpolation(None)]);
    assert_eq!(words, "the drawing cannot be an archive file (PDF/A-2b): it has something the format does not allow");
}

#[test]
fn a_failure_that_is_not_the_checks_keeps_its_own_words() {
    let Failure(ExportError::Encode(words)) = ArchiveLevel::Basic.refused(WriteError::BackendPanic("a fault".to_owned())) else { panic!("words") };
    assert_eq!(words, "PDF export failed internally: a fault");
}

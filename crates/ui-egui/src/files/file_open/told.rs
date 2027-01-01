//! What a person is told of a file that could not be opened, and what a program that asked is answered: the same words, in the window's language for a person and in English for a program.

use diacraft_engine::{EngineError, ImportRefusal, OpenProblem};
use diacraft_i18n::{filled, n_, reason, text};

use super::Failure;
use crate::commands::refusal::english_reason;

/// Who the words are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reader {
    /// A person, in the language of the window.
    Person,
    /// A program, in English.
    Program,
}

impl Reader {
    fn sentence(self, english: &'static str) -> &'static str {
        match self {
            Reader::Person => text(english),
            Reader::Program => english,
        }
    }

    fn reason(self, english: &str) -> String {
        match self {
            Reader::Person => reason(english).into_owned(),
            Reader::Program => english.to_owned(),
        }
    }
}

/// What a person is told when `name` could not be opened for this `problem`, in words and without the reader's own text.
pub fn refusal_text(name: &str, problem: OpenProblem) -> String {
    refusal_of(Reader::Person, name, problem)
}

/// What a person is told when `name` could not be opened for this `problem`: [`words_of`] in the window's language.
pub(crate) fn refusal_words(name: &str, problem: OpenProblem, engine_words: &str, refusal: Option<ImportRefusal>) -> String {
    words_of(Reader::Person, name, problem, engine_words, refusal)
}

/// The whole message for a failure, for a person: what happened, and that the drawing that was open is still open.
pub(super) fn failure_text(name: &str, failure: &Failure, had_document: bool) -> String {
    failure_of(Reader::Person, name, failure, had_document)
}

/// The message of [`failure_text`] as a program is answered, in English.
pub(super) fn answer_text(name: &str, failure: &Failure, had_document: bool) -> String {
    failure_of(Reader::Program, name, failure, had_document)
}

fn refusal_of(reader: Reader, name: &str, problem: OpenProblem) -> String {
    let said = |sentence: &'static str| filled(reader.sentence(sentence), &[("name", name)]);
    match problem {
        // i18n: {name}: a file's name.
        OpenProblem::NotFound => said(n_!("{name} was not found. It may have been moved, renamed or deleted.")),
        OpenProblem::Denied => said(n_!("{name} could not be opened: this account is not allowed to read it.")),
        OpenProblem::NotAFile => said(n_!("{name} is not a file: it is a folder or a device.")),
        OpenProblem::FileTooLarge => said(n_!("{name} is too large to open.")),
        OpenProblem::OutOfMemory => said(n_!("There is not enough memory to open {name}.")),
        OpenProblem::Unreadable => said(n_!("{name} could not be read from the disk.")),
        OpenProblem::NotAPackage => said(n_!(
            "{name} is not a drawing file DiaCraft can open. It opens .diacraft, .diacraft-stencil and .diacraft-template files, .vsdx, .vsdm, .vssx, .vssm, .vstx and .vstm files, OpenDocument drawings and templates (.odg, .otg and .fodg), legacy XML drawings, stencils and templates (.vdx, .vsx and .vtx), .drawio and .dio files, scene JSON drawings (.excalidraw, .json or a scene inside .png or .svg), DOT graphs (.dot and .gv), GraphML graphs (.graphml), BPMN process models (.bpmn), XPDL process models (.xpdl), and Mermaid diagrams (.mmd and .mermaid)."
        )),
        OpenProblem::TooBig => said(n_!("{name} is too big to open safely: it holds more than DiaCraft will read.")),
        OpenProblem::Damaged => said(n_!("{name} is damaged, so DiaCraft cannot read it.")),
        OpenProblem::NotGranted => {
            said(n_!("{name} could not be opened: it is outside the folders this window's control channel may read (--automation-read-root)."))
        }
    }
}

/// What is told when `name` could not be opened for this `problem`, as [`refusal_text`] says it, **except for a `.diacraft` file the engine refuses for a reason that is
/// not that the file is no drawing**: one made by a newer version of the format, or one that needs a part this DiaCraft does not know. The engine reports both as
/// [`OpenProblem::NotAPackage`] and says which in its own words (they begin `made by a newer DiaCraft (format 2.0)` and `the file needs a part`, the words of the format's
/// section 2.4), and a person is told so: the file is not damaged and is no wrong kind, and a newer DiaCraft opens it. **A damaged legacy XML drawing** says what is wrong, with the line and the column.
/// `refusal` is set when an importer of a text or a model says why it does not take the file: its words are told as they are.
pub(super) fn words_of(reader: Reader, name: &str, problem: OpenProblem, engine_words: &str, refusal: Option<ImportRefusal>) -> String {
    if problem == OpenProblem::NotAPackage
        && let Some(words) = newer_words(reader, name, engine_words)
    {
        return words;
    }
    // A file named as a legacy XML type that holds no XML says so, in the engine's words: the same words the command line gives.
    if problem == OpenProblem::NotAPackage && engine_words == diacraft_engine::legacyxmlfile::NO_XML {
        return cannot_be_read(reader, name, engine_words);
    }
    // A Mermaid diagram, a DOT graph, a GraphML graph or a BPMN or XPDL model says why it is refused in its own words: a person can mend a text file.
    if refusal.is_some() {
        return reader.reason(engine_words);
    }
    // A picture whose scene is damaged: the picture itself may be whole.
    if problem == OpenProblem::Damaged && engine_words.contains(diacraft_engine::scenejsonfile::PICTURE_DAMAGED) {
        return filled(
            // i18n: {name}: a picture's file name.
            reader.sentence(n_!(
                "The scene inside {name} is damaged or cut short, so DiaCraft cannot open it. To use {name} as a picture, open or make a drawing and choose Insert > Pictures."
            )),
            &[("name", name)],
        );
    }
    // A legacy XML drawing says what is wrong with it and where, in the engine's words: a person can mend a text file.
    if problem == OpenProblem::Damaged
        && let Some(what) = engine_words.strip_prefix(diacraft_engine::legacyxmlfile::DAMAGED)
    {
        return cannot_be_read(reader, name, what);
    }
    refusal_of(reader, name, problem)
}

/// What is said of a file that a newer DiaCraft made, or that needs a part this one does not know, or nothing when the engine's words are of another kind.
fn newer_words(reader: Reader, name: &str, engine_words: &str) -> Option<String> {
    if let Some(rest) = engine_words.strip_prefix("made by a newer DiaCraft") {
        // ` (format 2.0): ...`: the version, when it is the plain numbers it is.
        let version = rest
            .strip_prefix(" (format ")
            .and_then(|after| after.split_once(')'))
            .map(|(version, _)| version)
            .filter(|version| version.len() <= 24 && !version.is_empty() && version.chars().all(|c| c.is_ascii_digit() || c == '.'));
        let sentence = match version {
            Some(_) => reader.sentence(n_!(
                // i18n: {name}: a file's name. {version}: a version of the file format, as 2.0.
                "{name} was made by a newer DiaCraft (format {version}), which this DiaCraft cannot open. It is not damaged: a newer DiaCraft opens it."
            )),
            None => reader.sentence(n_!(
                "{name} was made by a newer DiaCraft, which this DiaCraft cannot open. It is not damaged: a newer DiaCraft opens it."
            )),
        };
        return Some(filled(sentence, &[("name", name), ("version", version.unwrap_or_default())]));
    }
    let needs = n_!("{name} needs a part that this DiaCraft does not know, so it cannot be opened. It is not damaged: a newer DiaCraft may open it.");
    engine_words.starts_with("the file needs a part").then(|| filled(reader.sentence(needs), &[("name", name)]))
}

fn cannot_be_read(reader: Reader, name: &str, what: &str) -> String {
    // i18n: {name}: a file's name. {why}: what is wrong with it, as the program said it.
    filled(reader.sentence(n_!("{name} cannot be read: {why}.")), &[("name", name), ("why", &reader.reason(what))])
}

fn failure_of(reader: Reader, name: &str, failure: &Failure, had_document: bool) -> String {
    let said = |sentence: &'static str| filled(reader.sentence(sentence), &[("name", name)]);
    let what = match failure {
        Failure::Refused(EngineError::CannotOpen { problem, msg, refusal, .. }) => words_of(reader, name, *problem, msg, *refusal),
        Failure::Refused(EngineError::Internal { .. }) | Failure::Panicked(_) => {
            said(n_!("DiaCraft met an internal problem while opening {name}, so it was not opened. Please report this bug."))
        }
        Failure::Refused(other) => {
            let why = reader.reason(&english_reason(other));
            // i18n: {name}: a file's name. {why}: why it could not be opened, as the program said it.
            filled(reader.sentence(n_!("{name} could not be opened: {why}")), &[("name", name), ("why", &why)])
        }
        Failure::NotText => said(n_!("{name} could not be opened: its name is not text DiaCraft can use.")),
        Failure::DrawingChanged => {
            return said(n_!("The drawing changed while {name} was opening. DiaCraft kept your current drawing. Choose the file again to open it."));
        }
        Failure::NoTab(why) => {
            // i18n: {name}: a file's name. {why}: why there is no room for it, as the program said it.
            let sentence = reader.sentence(n_!("{name} was not opened. {why}"));
            return filled(sentence, &[("name", name), ("why", &reader.reason(why))]);
        }
        Failure::OpenAlready(_) => return said(n_!("{name} is open already.")),
    };
    if had_document {
        let kept = reader.sentence(n_!("The drawing that was open is still open."));
        format!("{what} {kept}")
    } else {
        what
    }
}

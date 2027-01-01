//! The words a person is told of a refused VSDX save, over every kind of cause and every sentence the sources can refuse with.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use diacraft_opc::xml::XmlWriteError;

use super::Say;
use crate::write::{WriteError, read_back_failed};
use crate::{LimitKind, VsdxError};

/// The words no person can use: the terms of the file and of the program's own parts.
const JARGON: [&str; 9] = ["element", "attribute", "namespace", "prefix", "markup", "writer", "reader", "model", "specification"];

/// The calls that take a technical sentence of a change that is not written.
const MARKERS: [&str; 2] = ["Unsupported(", "unsupported_unless("];

/// Whether `words` holds a `name:name`, as a file spells an element or an attribute.
fn joined_by_a_colon(words: &str) -> bool {
    let chars: Vec<char> = words.chars().collect();
    chars.windows(3).any(|w| w[1] == ':' && w[0].is_alphabetic() && w[2].is_alphabetic())
}

/// Whether `words` holds one of our own ids: a capital `R`, `V`, `Q`, `E` or `P` and digits.
fn holds_an_id(words: &str) -> bool {
    let chars: Vec<char> = words.chars().collect();
    chars.windows(2).any(|w| matches!(w[0], 'R' | 'V' | 'Q' | 'E' | 'P') && w[1].is_ascii_digit())
}

/// The string literal at the head of `rest`, which starts with a quote, as Rust reads it: a `\` before the end of a line takes the line
/// break and the space before the next words with it.
fn literal(rest: &str) -> String {
    let mut out = String::new();
    let mut chars = rest.chars().skip(1).peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => match chars.next() {
                Some('\n') => {
                    while chars.peek().is_some_and(|c| c.is_whitespace()) {
                        chars.next();
                    }
                }
                Some(other) => out.push(other),
                None => break,
            },
            c => out.push(c),
        }
    }
    out
}

/// The last string literal within the call whose arguments start `rest`, as far as its closing bracket: the sentence, which is the last argument.
fn last_literal(rest: &str) -> Option<String> {
    let mut depth = 1_usize;
    let mut found = None;
    let mut chars = rest.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => {
                found = Some(literal(&rest[at..]));
                let mut escaped = false;
                for (_, inner) in chars.by_ref() {
                    match inner {
                        '\\' if !escaped => escaped = true,
                        '"' if !escaped => break,
                        _ => escaped = false,
                    }
                }
            }
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    found
}

/// The sentences `source` hands to a refusal of a change, with no comment counted.
fn sentences(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for marker in MARKERS {
        for (at, _) in source.match_indices(marker) {
            let line_start = source[..at].rfind('\n').map_or(0, |n| n + 1);
            if source[line_start..at].trim_start().starts_with("//") {
                continue;
            }
            found.extend(last_literal(&source[at + marker.len()..]));
        }
    }
    found
}

/// Reads every `.rs` file under `folder` into `into`.
fn read_sources(folder: &Path, into: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read_sources(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") && path.file_name().is_some_and(|n| n != "person.rs") {
            into.push(fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn no_words_a_person_is_told_hold_a_term_of_the_file_or_of_our_own_parts() {
    for say in Say::ALL {
        let words = say.words();
        assert!(!words.contains('`'), "{say:?}: a backtick: {words}");
        for gone in ["office:", "draw:", "text:", ".xml"] {
            assert!(!words.contains(gone), "{say:?}: {gone}: {words}");
        }
        assert!(!joined_by_a_colon(words), "{say:?}: a name joined by a colon: {words}");
        assert!(!holds_an_id(words), "{say:?}: one of our ids: {words}");
        for word in words.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
            assert!(!JARGON.iter().any(|term| word == *term || word == format!("{term}s")), "{say:?}: the word {word}: {words}");
        }
        assert!(words.split_whitespace().count() <= 40, "{say:?}: more than 40 words: {words}");
        assert!(words.starts_with(|c: char| c.is_lowercase()) || words.starts_with("DiaCraft "), "{say:?}: the first letter is small: {words}");
        assert!(!words.ends_with('.'), "{say:?}: a full stop at the end: {words}");
    }
}

/// What a person is told is true of every cause of its kind, and names the other file where that is the one way out.
#[test]
fn a_refusal_names_the_way_out_and_says_nothing_that_is_untrue_of_one_of_its_causes() {
    for say in [Say::Room, Say::Own] {
        assert!(say.words().ends_with(". Use Save As to save the drawing as a .diacraft file"), "{say:?}: {}", say.words());
    }
    // Memory runs out before a file is made too.
    assert!(!Say::Memory.words().contains("just made"), "{}", Say::Memory.words());
}

#[test]
fn every_kind_has_words_of_its_own() {
    let words: BTreeSet<&str> = Say::ALL.iter().map(|say| say.words()).collect();
    assert_eq!(words.len(), Say::ALL.len());
    assert_eq!(Say::ALL.len(), 13);
}

#[test]
fn every_change_the_sources_can_refuse_has_a_kind_of_its_own_and_none_falls_to_the_last_resort() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = Vec::new();
    for folder in ["src/write", "src/carry", "../sheetxml/src/sheet"] {
        read_sources(&crate_root.join(folder), &mut sources);
    }
    let found: BTreeSet<String> = sources.iter().flat_map(|source| sentences(source)).collect();
    assert!(found.len() >= 18, "the walk found the sentences of the sources: {}", found.len());
    let unknown: Vec<&String> = found.iter().filter(|sentence| Say::of_change(sentence).is_none()).collect();
    assert!(unknown.is_empty(), "sentences with no kind in `Say::of_change`: {unknown:#?}");
}

#[test]
fn each_way_a_save_can_fail_has_its_kind_and_a_person_is_told_its_words_and_not_the_sentence() {
    let xml = |error| WriteError::Xml { part: "/visio/pages/page1.xml".to_owned(), error };
    let cases = [
        (WriteError::Unsupported("an edit to a page whose part another page shares"), Say::SharedPage),
        (WriteError::Unsupported("an edit to a page whose part is not in the file"), Say::Missing),
        (WriteError::Unsupported("an edit to a master whose part is not in the file"), Say::Missing),
        (WriteError::Unsupported("a change to the unknown elements of a shape"), Say::Cell),
        (WriteError::Unsupported("a change to the picture of a shape"), Say::Picture),
        (WriteError::Unsupported("a sentence nobody wrote"), Say::Cell),
        (WriteError::Unsupported("a theme part that is not a well-formed XML part with the root a:theme"), Say::Theme),
        (WriteError::Unsupported("the data of the other format that this drawing carries cannot be written into the file"), Say::Carried),
        (WriteError::Limit("the masters of this file share one part, and each would need its own"), Say::SharedMaster),
        (
            WriteError::Limit("groups lie inside each other deeper than the XML of a drawing file can hold (the reader takes no such file)"),
            Say::Nested,
        ),
        (
            read_back_failed(VsdxError::Xml { part: "/pages/page1.xml".to_owned(), error: diacraft_opc::XmlError::TooDeep { limit: 200 } }),
            Say::Nested,
        ),
        (
            read_back_failed(VsdxError::Package(diacraft_opc::OpcError::Xml {
                part: "/pages/page1.xml".to_owned(),
                error: diacraft_opc::XmlError::TooDeep { limit: 200 },
            })),
            Say::Nested,
        ),
        (WriteError::Limit("theme parts"), Say::Room),
        (WriteError::Limit("the parts to patch do not fit in memory"), Say::Memory),
        (read_back_failed(VsdxError::Limit { kind: LimitKind::Memory, max: 1 }), Say::Memory),
        (WriteError::Carried { part: "Object 1".to_owned(), why: "its name is not one a package can hold" }, Say::Carried),
        (xml(XmlWriteError::NotXmlChar { what: "text", ch: 1 }), Say::Character),
        (xml(XmlWriteError::BadName("a b".to_owned())), Say::Own),
        (WriteError::Mismatch("a relationships part was not kept"), Say::Own),
        (WriteError::SelfCheck("a page is not read again".to_owned()), Say::Own),
        (WriteError::Worker("patched a page or master part"), Say::Own),
        (WriteError::Package(diacraft_opc::WriteError::TooLarge), Say::Room),
        (WriteError::Package(diacraft_opc::WriteError::TooMany), Say::Room),
        (WriteError::Package(diacraft_opc::WriteError::OutOfMemory), Say::Memory),
        (WriteError::Package(diacraft_opc::WriteError::InvalidPartName { name: "a".to_owned() }), Say::Own),
        (WriteError::Original(VsdxError::NoDrawingParts("no relationship leads to a document part")), Say::Original),
        (WriteError::Original(VsdxError::Limit { kind: LimitKind::Memory, max: 1 }), Say::Memory),
    ];
    for (error, say) in cases {
        assert_eq!(error.say(), Some(say), "{error:?}");
        assert_eq!(error.for_a_person(), say.words(), "{error:?}");
    }
}

#[test]
fn the_two_refusals_whose_own_words_say_what_to_do_keep_them() {
    for error in [WriteError::MacroProject, WriteError::UnreadData] {
        assert_eq!(error.say(), None, "{error:?}");
        assert_eq!(error.for_a_person(), error.to_string(), "{error:?}");
    }
}

/// The English of each row of the words to translate (`cargo xtask i18n extract`), as the window looks a reason up.
fn listed_reasons() -> BTreeSet<String> {
    let list = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n/app/source.tsv")).unwrap();
    list.lines().filter_map(|row| row.strip_prefix("@msg\t")).filter_map(|row| row.split('\t').next()).map(str::to_owned).collect()
}

#[test]
fn every_sentence_a_person_is_told_is_a_row_of_the_words_to_translate() {
    let listed = listed_reasons();
    let own_words = [WriteError::MacroProject, WriteError::UnreadData].map(|error| error.to_string());
    let told = Say::ALL.iter().map(|say| say.words().to_owned()).chain(own_words);
    let missing: Vec<String> = told.filter(|words| !listed.contains(words)).collect();
    assert!(missing.is_empty(), "no row of i18n/app/source.tsv for: {missing:#?}");
}

#[test]
fn the_technical_sentence_stays_for_the_log() {
    let error = WriteError::Unsupported("a change to the icon of a master");
    assert_eq!(error.to_string(), "saving does not yet write this change: a change to the icon of a master");
}

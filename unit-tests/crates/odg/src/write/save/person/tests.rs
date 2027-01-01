//! The words a person is told of a refused save, over every kind of cause, and the table that names the kind of each technical sentence.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::{PACK, Say, TABLE};
use crate::write::WriteError;
use crate::write::bookkeeping::meta::WORDS_FLAT_META;

/// The words no person can use: the terms of the file and of the program's own parts.
const JARGON: [&str; 9] = ["element", "attribute", "namespace", "prefix", "markup", "writer", "reader", "model", "specification"];

/// Where a refusal's technical sentence starts: a call that takes one, or a constant that holds one.
const MARKERS: [&str; 5] = ["Unsupported(", "refuse(", "Refuse(", "words(", "const WORDS_"];

/// The rows of the table as `(kind, sentence)`.
fn rows() -> Vec<(&'static str, &'static str)> {
    TABLE.lines().map(|line| line.split_once('\t').unwrap_or_else(|| panic!("no tab in the row {line:?}"))).collect()
}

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
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => break,
            },
            c => out.push(c),
        }
    }
    out
}

/// The sentences `source` hands to a refusal, with no comment counted.
fn sentences(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for marker in MARKERS {
        for (at, _) in source.match_indices(marker) {
            let line_start = source[..at].rfind('\n').map_or(0, |n| n + 1);
            if source[line_start..at].trim_start().starts_with("//") {
                continue;
            }
            let mut rest = &source[at + marker.len()..];
            if marker.starts_with("const") {
                let Some(equals) = rest.find('=') else { continue };
                rest = &rest[equals + 1..];
            }
            let rest = rest.trim_start();
            if rest.starts_with('"') {
                // A constant of one word names a thing of the file, such as `image`, and is no sentence.
                found.extend(Some(literal(rest)).filter(|words| words.contains(' ')));
            }
        }
    }
    found
}

/// Reads every `.rs` file under `folder`, the file that holds the table of words apart.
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

/// A connector glued to a connection point its shape does not have has a kind of its own and says what to do.
#[test]
fn a_connector_glued_to_a_missing_connection_point_says_what_to_do() {
    let words = "the end of a connector glued to a connection point that its shape does not have";
    let say = Say::of(words);
    assert_eq!(say.name(), "GLUE-POINT");
    assert_eq!(
        Say::of(words).words(),
        "a connector is glued to a connection point that its shape does not have. Pull the end of the connector off the shape, and glue it again"
    );
    assert_eq!(
        WriteError::Unsupported(words).for_a_person(),
        "a connector is glued to a connection point that its shape does not have. Pull the end of the connector off the shape, and glue it again"
    );
}

#[test]
fn every_kind_has_words_of_its_own_and_a_name_of_its_own() {
    let words: BTreeSet<&str> = Say::ALL.iter().map(|say| say.words()).collect();
    let names: BTreeSet<&str> = Say::ALL.iter().map(|say| say.name()).collect();
    assert_eq!((words.len(), names.len()), (Say::ALL.len(), Say::ALL.len()));
    assert_eq!(Say::ALL.len(), 36);
}

/// The English of each row of the words to translate (`cargo xtask i18n extract`), as the window looks a reason up.
fn listed_reasons() -> BTreeSet<String> {
    let list = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n/app/source.tsv")).unwrap();
    list.lines().filter_map(|row| row.strip_prefix("@msg\t")).filter_map(|row| row.split('\t').next()).map(str::to_owned).collect()
}

/// Every sentence a person is told of a refusal has a row: the words of each kind, and each sentence that [`WriteError::for_a_person`] puts after them.
#[test]
fn every_sentence_a_person_is_told_is_a_row_of_the_words_to_translate() {
    let listed = listed_reasons();
    let after = ["It is shape {number} on page {number2}", "The cell is {cell}"].map(str::to_owned);
    let changed = [
        "its masters",
        "a theme",
        "the color table",
        "the drawing's own cells",
        "the Snap & Glue settings",
        "a style sheet",
        "the title or the properties",
    ]
    .map(|what| format!("What changed belongs to the whole drawing ({what})"));
    let told = Say::ALL.iter().map(|say| say.words().to_owned()).chain(after).chain(changed);
    let missing: Vec<String> = told.filter(|words| !listed.contains(words)).collect();
    assert!(missing.is_empty(), "no row of i18n/app/source.tsv for: {missing:#?}");
}

#[test]
fn every_row_of_the_table_names_a_kind_and_no_sentence_stands_twice() {
    let mut seen = BTreeSet::new();
    for (name, sentence) in rows() {
        let say = Say::ALL.iter().find(|say| say.name() == name);
        assert_eq!(say, Some(&Say::of(sentence)), "{name}: {sentence}");
        assert!(seen.insert(sentence), "the sentence stands twice: {sentence}");
    }
}

#[test]
fn every_sentence_the_sources_can_refuse_with_has_a_row_in_the_table() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    for folder in ["write", "ext", "package"] {
        read_sources(&src.join(folder), &mut sources);
    }
    let found: BTreeSet<String> = sources.iter().flat_map(|source| sentences(source)).collect();
    assert!(found.len() > 100, "the walk found the sentences of the sources: {}", found.len());
    let table: BTreeSet<&str> = rows().into_iter().map(|(_, sentence)| sentence).collect();
    let missing: Vec<&String> = found.iter().filter(|sentence| !table.contains(sentence.as_str())).collect();
    assert!(missing.is_empty(), "sentences with no row in refusal_words.tsv: {missing:#?}");
}

#[test]
fn a_sentence_the_table_lacks_is_the_form_of_the_file() {
    assert_eq!(Say::of("a sentence nobody wrote"), Say::FileForm);
    assert_eq!(Say::of("an outline with no row"), Say::OutlineRows);
    assert_eq!(Say::of("a gradient fill (its mapping is not settled yet)"), Say::Look);
}

#[test]
fn a_refusal_says_the_words_of_its_kind_and_for_a_shape_which_shape_and_cell() {
    let plain = WriteError::Unsupported("a connection to a shape the file does not hold");
    assert_eq!((plain.say(), plain.for_a_person()), (Say::GlueEnd, Say::GlueEnd.words().to_owned()));
    let what = "an outline whose rows are not the plain lines and curves an .odg path holds (a shape's Geometry section)";
    let shape = WriteError::UnsupportedOnShape { what, page: 1, shape: 3, cell: None };
    assert_eq!(shape.say(), Say::OutlineRows);
    assert_eq!(shape.for_a_person(), format!("{}. It is shape 3 on page 2", Say::OutlineRows.words()));
    let cell = WriteError::UnsupportedOnShape { what, page: 0, shape: 7, cell: Some("Geometry1.NoLine".to_owned()) };
    assert_eq!(cell.for_a_person(), format!("{}. It is shape 7 on page 1. The cell is Geometry1.NoLine", Say::OutlineRows.words()));
}

/// A flat file has no place for most of what belongs to the whole drawing: the words of the kind stay whole, and what was changed is named after them.
#[test]
fn a_change_of_the_whole_drawing_that_a_flat_file_has_no_place_for_is_named() {
    let named = |what: &'static str| WriteError::Unsupported(what).for_a_person();
    let own: Vec<(&str, &str)> = rows().into_iter().filter(|(kind, sentence)| *kind == "FLAT" && sentence.contains("own fields (")).collect();
    assert_eq!(own.len(), 6);
    for (_, sentence) in own {
        let name = sentence.split_once('(').unwrap().1;
        assert_eq!(named(sentence), format!("{}. What changed belongs to the whole drawing ({name}", Say::Flat.words()));
    }
    assert!(named("a change of the document's own fields (a theme)").ends_with("(a theme)"));
    assert!(named(WORDS_FLAT_META).ends_with("(the title or the properties)"));
    assert_eq!(named("a change of a page's own fields, size or layers in a flat drawing"), Say::Flat.words());
    assert_eq!(named("a change of the document's own fields (its version)"), Say::FileForm.words(), "no change of a flat drawing alone");
}

#[test]
fn each_other_way_a_save_can_fail_has_its_kind_and_no_count_reaches_a_person() {
    let group = WriteError::Group { page: "Page-1".to_owned(), page_nth: 1, nth: 1, why: "w" };
    let flat = WriteError::FlatGroup { page: "Page-1".to_owned(), page_nth: 1, name: "g".to_owned(), nth: 1 };
    let cases = [
        (WriteError::Limit { what: "attributes written", max: 5 }, Say::Room),
        (WriteError::Nested, Say::Nested),
        (
            WriteError::unread(
                &crate::OdgError::Xml { part: "content.xml".to_owned(), error: diacraft_container::XmlError::TooDeep { limit: 200 } },
                "the file made does not read again: ",
            ),
            Say::Nested,
        ),
        (WriteError::unread(&crate::OdgError::TooComplex { what: "groups nested", max: 190 }, "the file made does not read again: "), Say::Nested),
        (
            WriteError::Original(crate::OdgError::Xml {
                part: "content.xml".to_owned(),
                error: diacraft_container::XmlError::TooDeep { limit: 200 },
            })
            .scan_failed("content.xml"),
            Say::Nested,
        ),
        (
            WriteError::unread(&crate::OdgError::TooComplex { what: "text rows in one shape", max: 1 }, "the file made does not read again: "),
            Say::Own,
        ),
        (WriteError::Mismatch("an element is not where the index says"), Say::Own),
        (WriteError::SelfCheck("a page is not read again".to_owned()), Say::Own),
        (WriteError::SelfCheck(format!("{}: more than 1 item", crate::write::PAST_A_LIMIT)), Say::Room),
        (WriteError::Thumbnail("the picture passed as the thumbnail is not a PNG"), Say::Own),
        (WriteError::MediaType("the manifest has no root entry"), Say::Kind),
        (WriteError::Carried { part: "Object 1".to_owned(), why: "its name is not one a package can hold" }, Say::Kept),
        (group, Say::Group),
        (flat, Say::Flat),
    ];
    for (error, say) in cases {
        assert_eq!(error.say(), say, "{error:?}");
        assert_eq!(error.for_a_person(), say.words(), "{error:?}");
        assert!(!error.for_a_person().chars().any(|c| c.is_ascii_digit()), "{error:?}");
    }
}

/// The program holds the table deflated, at less than a third of its text, and reads it back to the letter.
#[test]
fn the_packed_table_is_the_table_of_the_repository() {
    let text = include_str!("../../../../../../../crates/odg/src/write/save/refusal_words.tsv");
    assert_eq!(TABLE.as_str(), text);
    assert!(PACK.len() * 3 < text.len(), "{} bytes packed and {} as text", PACK.len(), text.len());
}

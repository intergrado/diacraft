//! Files that declare an encoding of one byte a letter: `ISO-8859-1`, `latin1` and `windows-1252` are read as Windows-1252, as browsers read each of them.

use diacraft_bpmn::{Drawing, ErrorKind, xpdl};

use crate::support::{ROOM, only};

const WORDS: [&str; 3] = ["Début", "Prüfung für Größe", "Preis in € – “netto”"];

/// The bytes of `text`, one for each character, as Windows-1252 has them.
fn in_windows_1252(text: &str) -> Vec<u8> {
    let byte = |c: char| match c {
        '€' => 0x80,
        '–' => 0x96,
        '“' => 0x93,
        '”' => 0x94,
        _ => u8::try_from(u32::from(c)).unwrap(),
    };
    text.chars().map(byte).collect()
}

fn declared(encoding: &str) -> String {
    format!(r#"<?xml version="1.0" encoding="{encoding}"?>"#)
}

fn model(prolog: &str) -> String {
    let [a, b, c] = WORDS;
    format!(
        r#"{prolog}<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d" targetNamespace="http://x"><process id="p"><startEvent id="n0" name="{a}"/><task id="n1" name="{b}"/><endEvent id="n2" name="{c}"/></process></definitions>"#
    )
}

fn package(prolog: &str) -> String {
    let [a, b, c] = WORDS;
    format!(
        r#"{prolog}<Package xmlns="http://www.wfmc.org/2008/XPDL2.1" Id="k" Name="K"><WorkflowProcesses><WorkflowProcess Id="p"><Activities><Activity Id="n0" Name="{a}"/><Activity Id="n1" Name="{b}"/><Activity Id="n2" Name="{c}"/></Activities></WorkflowProcess></WorkflowProcesses></Package>"#
    )
}

fn names(drawing: &Drawing) -> Vec<&str> {
    only(drawing).nodes.iter().map(|node| node.label.text.as_ref()).collect()
}

#[test]
fn a_model_that_declares_windows_1252_or_a_name_of_it_is_read_with_its_words() {
    for encoding in ["windows-1252", "Windows-1252", "ISO-8859-1", "iso-8859-1", "latin1", "LATIN1"] {
        let bytes = in_windows_1252(&model(&declared(encoding)));
        let drawing = diacraft_bpmn::read(&bytes, ROOM).unwrap_or_else(|error| panic!("{encoding}: {error}"));
        assert_eq!(names(&drawing), WORDS, "{encoding}");
    }
}

#[test]
fn a_package_that_declares_windows_1252_is_known_by_its_root_and_read_with_its_words() {
    let bytes = in_windows_1252(&package(&declared("windows-1252")));
    assert!(xpdl::is_package(&bytes));
    assert_eq!(names(&xpdl::read(&bytes, ROOM).unwrap()), WORDS);
}

#[test]
fn a_fault_in_such_a_file_is_named_by_its_line() {
    // Each of these letters is one byte in the file and three in the text the reader makes of it.
    let letters = "€".repeat(300);
    let text = format!("{}\n<a b=\"{letters}\">\n<b></a>\n\n\n\n", declared("windows-1252"));
    let error = diacraft_bpmn::read(&in_windows_1252(&text), ROOM).unwrap_err();
    assert_eq!((error.kind, error.line), (ErrorKind::NotXml, Some(3)), "{error}");
}

#[test]
fn a_file_that_is_not_in_the_encoding_it_declares_or_leaves_unsaid_stays_refused() {
    for prolog in [declared("UTF-8"), String::new(), declared("Shift_JIS")] {
        let error = diacraft_bpmn::read(&in_windows_1252(&model(&prolog)), ROOM).unwrap_err();
        assert_eq!(error.kind, ErrorKind::NotXml, "{prolog}: {error}");
    }
    // A byte order mark says what the bytes are, whatever the declaration says.
    let marked = [b"\xEF\xBB\xBF".as_slice(), model(&declared("windows-1252")).as_bytes()].concat();
    assert_eq!(diacraft_bpmn::read(&marked, ROOM).unwrap_err().kind, ErrorKind::NotXml);
}

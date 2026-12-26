use super::*;

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

/// The words of `note` as one sentence.
fn sentence(note: &Note) -> Option<String> {
    parts(note).map(|parts| parts.whole())
}

#[test]
fn every_class_the_reader_counts_has_a_sentence_for_one_and_for_more() {
    for class in class::ALL {
        for count in [1, 2] {
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no sentence"));
            assert!(said.ends_with('.') && !said.ends_with(".."), "{said}");
            assert!(said.split_whitespace().count() <= 32, "{said}");
            assert!(!said.contains("bpmn_") && !said.contains('{'), "{said}");
        }
    }
    assert_eq!(sentence(&note("dot_graph_ignored", 1, &[])), None);
}

#[test]
fn a_sentence_counts_and_names_its_cases() {
    let said = |class, count, cases: &[&str]| sentence(&note(class, count, cases)).unwrap();
    assert_eq!(said(class::SUBPROCESS_CONTENT_HIDDEN, 2, &["a", "b"]), "2 sub-processes are drawn closed, without the steps inside (a, b).");
    assert_eq!(said(class::ID_REPEATED, 1, &["t"]), "1 id is held by more than one element: what refers to it goes to the first (t).");
    assert_eq!(said(class::LAYOUT_REFUSED, 1, &["too many."]), "A part of the model is not laid out, and its shapes stand in rows: too many.");
}

/// For one and for more.
#[test]
fn what_is_not_kept_of_other_programs_is_said() {
    let said = |class, count, cases: &[&str]| sentence(&note(class, count, cases)).unwrap();
    let left = "settings on parts of the model that DiaCraft does not keep. They are left out";
    assert_eq!(said(class::EXTENSION_IGNORED, 1, &["urn:x"]), format!("Another program has {left}: urn:x."));
    assert_eq!(said(class::EXTENSION_IGNORED, 2, &["urn:x", "urn:y"]), format!("2 other programs have {left}: urn:x, urn:y."));
    let large = |count, cases: &[&str]| said(class::SETTINGS_TOO_LARGE, count, cases);
    assert_eq!(large(1, &["urn:x"]), "Some settings of another program are too large and are left out: urn:x.");
    assert_eq!(large(2, &["urn:x", "urn:y"]), "Some settings of 2 other programs are too large and are left out: urn:x, urn:y.");
    let names = |count, cases: &[&str]| said(class::SETTINGS_NAMES, count, cases);
    assert_eq!(names(1, &["a"]), "A setting of another program names 1 part of the file by an id that DiaCraft does not keep: a.");
    assert_eq!(names(2, &["a", "b"]), "Settings of other programs name 2 parts of the file by ids that DiaCraft does not keep: a, b.");
}

/// Settings that are kept are no loss, and only their namespaces are named.
#[test]
fn settings_of_other_programs_are_said_to_be_kept() {
    let said = |count, cases: &[&str]| sentence(&note(SETTINGS_KEPT, count, cases)).unwrap();
    assert_eq!(
        said(1, &["urn:example:acme"]),
        "The file has settings of another program. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file: urn:example:acme."
    );
    assert_eq!(
        said(2, &["urn:example:acme", "urn:example:beta"]),
        "The file has settings of 2 other programs. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file: urn:example:acme, urn:example:beta."
    );
    let long = said(1, &[&"x".repeat(300)]);
    assert!(long.chars().filter(|c| *c == 'x').count() <= 120, "{long}");
}

#[test]
fn a_namespace_is_said_without_the_name_and_password_of_its_address() {
    let said = |class, count, cases: &[&str]| sentence(&note(class, count, cases)).unwrap();
    let http = "http://user:password@host/x";
    assert_eq!(
        said(SETTINGS_KEPT, 1, &[http]),
        "The file has settings of another program. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file: http://host/x."
    );
    assert_eq!(
        said(SETTINGS_KEPT, 1, &["urn:example:acme"]),
        "The file has settings of another program. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file: urn:example:acme."
    );
    assert_eq!(
        said(class::EXTENSION_IGNORED, 1, &[http]),
        "Another program has settings on parts of the model that DiaCraft does not keep. They are left out: http://host/x."
    );
    assert_eq!(said(class::SETTINGS_TOO_LARGE, 1, &[http]), "Some settings of another program are too large and are left out: http://host/x.");
}

/// For one and for more. What is kept is named by no case, and what is left out by the element and the name alone.
#[test]
fn technical_details_are_said_to_be_kept_or_left_out() {
    let said = |class, count, cases: &[&str]| sentence(&note(class, count, cases)).unwrap();
    assert_eq!(
        said(class::DETAILS_KEPT, 1, &["s3cret"]),
        "The file has 1 technical detail that no shape shows. DiaCraft keeps it in the drawing and writes it into a BPMN file."
    );
    assert_eq!(
        said(class::DETAILS_KEPT, 12, &[]),
        "The file has 12 technical details that no shape shows. DiaCraft keeps them in the drawing and writes them into a BPMN file."
    );
    assert_eq!(
        said(class::DETAILS_LEFT_OUT, 1, &["S: messageRef"]),
        "1 technical detail is left out, because it names nothing in the file, has a form that BPMN does not know or is too large: S: messageRef."
    );
    assert_eq!(
        said(class::DETAILS_LEFT_OUT, 2, &["S: messageRef", "T: operationRef"]),
        "2 technical details are left out, because they name nothing in the file, have a form that BPMN does not know or are too large: S: messageRef, T: operationRef."
    );
}

/// The two sentences about the technical details, one for each count.
#[test]
fn the_technical_details_that_are_kept_and_left_out_are_said() {
    let kept = sentence(&note(class::DETAILS_KEPT, 1, &[])).unwrap();
    assert_eq!(kept, "The file has 1 technical detail that no shape shows. DiaCraft keeps it in the drawing and writes it into a BPMN file.");
    let left = sentence(&note(class::DETAILS_LEFT_OUT, 1, &["T: messageRef"])).unwrap();
    let said =
        "1 technical detail is left out, because it names nothing in the file, has a form that BPMN does not know or is too large: T: messageRef.";
    assert_eq!(left, said);
}

#[test]
fn the_units_of_the_diagrams_are_said() {
    let said = |count, cases: &[&str]| sentence(&note(class::UNITS_USED, count, cases)).unwrap();
    assert_eq!(said(1, &["72: resolution"]), "The diagram was read with 72 units to an inch, as the file says.");
    assert_eq!(said(1, &["96: no resolution"]), "The diagram was read with 96 units to an inch, the usual number.");
    assert_eq!(
        said(3, &["72: resolution", "96: resolution not usable"]),
        "3 diagrams were read with 72 units to an inch, as the file says, or 96 units to an inch, since the file's own number could not be used."
    );
}

/// The command line tells the classes and their counts without the cases.
#[test]
fn every_sentence_is_whole_without_its_cases() {
    for class in class::ALL {
        let said = sentence(&note(class, 1, &[])).unwrap();
        assert!(said.ends_with('.') && !said.contains(" .") && !said.contains(":."), "{said}");
    }
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &[])).unwrap(), "A part of the model is not laid out, and its shapes stand in rows.");
}

#[test]
fn the_card_says_the_file_stays_as_it_is() {
    assert_eq!(opened("a.bpmn").unwrap(), "a.bpmn was opened as a new drawing. Save asks for a new file, and a.bpmn stays as it is.");
    assert_eq!(opened("a.gv"), None);
}

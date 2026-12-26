//! Each limit of the class reader at the limit and one past it.

use std::fmt::Write as _;

use super::{diagram, noted, texts, whole};
use crate::notes::class;
use crate::{
    ErrorKind, MAX_ALL_MEMBERS, MAX_ANNOTATIONS, MAX_CLASS_MEMBERS, MAX_DIAGRAM_CLASSES, MAX_FILE_BYTES, MAX_LABEL_CHARS, MAX_NAMESPACES,
    MAX_RELATIONS, MAX_REMARKS, read_class,
};

/// `count` lines, each what `line` makes of its number.
fn lines(count: usize, line: impl Fn(&mut String, usize)) -> String {
    let mut body = String::new();
    for at in 0..count {
        line(&mut body, at);
        body.push('\n');
    }
    body
}

/// The words of the refusal of `body` as too large.
fn past(body: &str) -> String {
    let error = read_class(format!("classDiagram\n{body}").as_bytes()).map(|_| ()).expect_err("past a limit");
    assert_eq!((error.kind.clone(), error.line), (ErrorKind::TooLarge, None), "{error}");
    error.words
}

#[test]
fn a_text_of_the_most_bytes_is_read_and_one_more_is_refused() {
    let header = "classDiagram\n%%";
    let text = format!("{header}{}", "x".repeat(MAX_FILE_BYTES - header.len()));
    assert!(whole(&text).classes.is_empty());
    let error = read_class(format!("{text}x").as_bytes()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::TooLarge, "{error}");
    assert!(error.words.contains("1024 KiB"), "{error}");
}

#[test]
fn classes_and_lollipops_are_counted_together() {
    let classes = |count| lines(count, |body, at| write!(body, "class C{at}").unwrap());
    assert_eq!(diagram(&classes(MAX_DIAGRAM_CLASSES)).classes.len(), MAX_DIAGRAM_CLASSES);
    assert!(past(&classes(MAX_DIAGRAM_CLASSES + 1)).contains("1000"));
    let lollipops = |count| lines(count, |body, at| write!(body, "A{at} --() b").unwrap());
    assert_eq!(diagram(&lollipops(MAX_DIAGRAM_CLASSES / 2)).classes.len(), MAX_DIAGRAM_CLASSES);
    assert!(past(&lollipops(MAX_DIAGRAM_CLASSES / 2 + 1)).contains("1000"));
}

#[test]
fn a_class_holds_the_most_members_and_no_more() {
    let body = |count| format!("class A{{\n{}}}", lines(count, |body, at| write!(body, "m{at}").unwrap()));
    assert_eq!(diagram(&body(MAX_CLASS_MEMBERS)).classes[0].attributes.len(), MAX_CLASS_MEMBERS);
    assert!(past(&body(MAX_CLASS_MEMBERS + 1)).contains("500"));
    let statements = |count| lines(count, |body, at| write!(body, "A : m{at}()").unwrap());
    assert_eq!(diagram(&statements(MAX_CLASS_MEMBERS)).classes[0].methods.len(), MAX_CLASS_MEMBERS);
    assert!(past(&statements(MAX_CLASS_MEMBERS + 1)).contains("500"));
}

#[test]
fn all_classes_together_hold_the_most_members_and_no_more() {
    let full = MAX_ALL_MEMBERS / MAX_CLASS_MEMBERS;
    let body = lines(full * MAX_CLASS_MEMBERS, |body, at| write!(body, "C{} : m{at}", at / MAX_CLASS_MEMBERS).unwrap());
    let found = diagram(&body);
    assert_eq!(found.classes.iter().map(|class| class.attributes.len()).sum::<usize>(), MAX_ALL_MEMBERS);
    assert!(past(&format!("{body}D : one")).contains("10000"));
}

#[test]
fn relations_notes_and_namespaces_have_their_most() {
    let relations = |count| lines(count, |body, _| body.push_str("A --> B"));
    assert_eq!(diagram(&relations(MAX_RELATIONS)).relations.len(), MAX_RELATIONS);
    assert!(past(&relations(MAX_RELATIONS + 1)).contains("5000"));
    let notes = |count| lines(count, |body, _| body.push_str("note \"x\""));
    assert_eq!(diagram(&notes(MAX_REMARKS)).remarks.len(), MAX_REMARKS);
    assert!(past(&notes(MAX_REMARKS + 1)).contains("1000"));
    let spaces = |count| lines(count, |body, at| write!(body, "namespace N{at} {{\n}}").unwrap());
    assert_eq!(diagram(&spaces(MAX_NAMESPACES)).namespaces.len(), MAX_NAMESPACES);
    assert!(past(&spaces(MAX_NAMESPACES + 1)).contains("500"));
}

#[test]
fn namespaces_stand_at_most_thirty_two_deep() {
    let nested = |depth: usize| format!("{}{}", "namespace N {\n".repeat(depth), "}\n".repeat(depth));
    assert_eq!(diagram(&nested(32)).namespaces.len(), 32);
    assert!(past(&nested(33)).contains("32"));
    let dotted = |depth: usize| format!("namespace {} {{\n}}", vec!["N"; depth].join("."));
    assert_eq!(diagram(&dotted(32)).namespaces.len(), 32);
    assert!(past(&dotted(33)).contains("32"));
}

#[test]
fn a_class_has_at_most_sixteen_annotations() {
    let body = |count| format!("class A{}", " <<x>>".repeat(count));
    assert_eq!(diagram(&body(MAX_ANNOTATIONS)).classes[0].keywords.len(), MAX_ANNOTATIONS);
    assert!(past(&body(MAX_ANNOTATIONS + 1)).contains("16"));
}

#[test]
fn definitions_and_attachments_of_styles_and_one_list_have_their_most() {
    let definitions = |count| format!("classDef {} fill:red", (0..count).map(|at| format!("s{at}")).collect::<Vec<_>>().join(","));
    diagram(&definitions(4_096));
    assert!(past(&definitions(4_097)).contains("4096"));
    let attachments = |count| format!("cssClass \"{}\" hot", vec!["A"; count].join(","));
    diagram(&attachments(100_000));
    assert!(past(&attachments(100_001)).contains("100000"));
    let list = |bytes: usize| format!("style A fill:{}", "a".repeat(bytes - "fill:".len()));
    diagram(&list(32_768));
    assert!(past(&list(32_769)).contains("32768"));
}

#[test]
fn statements_and_names_have_their_most() {
    let statements = |count| lines(count, |body, _| body.push_str("direction TB"));
    diagram(&statements(65_536));
    assert!(past(&statements(65_537)).contains("65536"));
    let name = "n".repeat(1_024);
    assert_eq!(diagram(&format!("class {name}")).classes.len(), 1);
    assert!(past(&format!("class {name}n")).contains("1024"));
    assert!(past(&format!("classDef {name}n fill:red")).contains("1024"));
    diagram(&format!("class A:::{name}\ncssClass \"{name}\" {name}"));
    for body in [format!("class A:::{name}n"), format!("cssClass \"A\" {name}n"), format!("cssClass \"{name}n\" hot")] {
        assert!(past(&body).contains("1024"), "{}", &body[..12]);
    }
}

#[test]
fn one_long_style_given_very_often_is_looked_up_once_for_each_statement() {
    let style = "s".repeat(1_024);
    let found = diagram(&format!("classDef {style} fill:red\nclass A\ncssClass \"{}\" {style}", vec!["A"; 100_000].join(",")));
    assert_eq!(found.classes[0].styles.len(), 100_000);
}

#[test]
fn a_label_a_member_and_a_note_are_cut_and_counted_once() {
    let found = diagram(&format!("class A{{\n{}\n}}", "~".repeat(20_000)));
    let text = found.classes[0].attributes[0].text.clone();
    assert_eq!(text.chars().count(), MAX_LABEL_CHARS);
    assert!(text.starts_with("~<<<") && text.ends_with(">>>"), "{}", &text[..8]);
    assert_eq!(noted(&found, class::LABEL_CUT).0, 1);
    let long = "x".repeat(MAX_LABEL_CHARS + 10);
    let found = diagram(&format!("class A[\"{long}\"]\nA --> B : {long}\nnote \"{long}\""));
    assert_eq!(found.classes[0].label.chars().count(), MAX_LABEL_CHARS);
    assert_eq!(found.relations[0].label.chars().count(), MAX_LABEL_CHARS);
    assert_eq!(found.remarks[0].text.chars().count(), MAX_LABEL_CHARS);
    assert_eq!(noted(&found, class::LABEL_CUT).0, 3);
    let found = diagram(&format!("class A~{long}~\nA : f() {long}"));
    assert_eq!(found.classes[0].label.chars().count(), MAX_LABEL_CHARS);
    assert_eq!(texts(&found.classes[0].methods)[0].chars().count(), MAX_LABEL_CHARS);
    assert_eq!(noted(&found, class::LABEL_CUT).0, 2);
}

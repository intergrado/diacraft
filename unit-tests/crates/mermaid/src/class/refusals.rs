//! Each refusal, with its line and words.

use super::{refused, whole};
use crate::{ErrorKind, read_class};

#[test]
fn a_statement_outside_the_syntax_is_refused_on_its_line_with_what_was_expected() {
    for (body, line, words) in [
        ("A => B", 2, "no statement"),
        ("foo bar", 2, "no statement"),
        ("A o B", 2, "no statement"),
        ("}", 2, "no statement"),
        ("{", 2, "no statement"),
        ("class", 2, "name of a class"),
        ("A -- ", 2, "name of a class"),
        ("A -->\nB", 2, "name of a class"),
        ("class A\nA \"1\" B", 3, "a line such as"),
        ("A <|.. \"1\"", 2, "name of a class"),
        ("note x", 2, "quotes"),
        ("note for A x", 2, "quotes"),
        ("class A[x]", 2, "quotes"),
        ("class A[\"x\"", 2, "not closed"),
        ("class A{\n+x", 2, "brace is not closed"),
        ("\nclass A {\n\n", 3, "brace is not closed"),
        ("namespace N {\nclass A", 2, "namespace is not closed"),
        ("note \"abc", 2, "quote is not closed"),
        ("class `abc", 2, "backtick is not closed"),
        ("class A~T", 2, "~ is not closed"),
        ("class A {\n+a {\n}", 3, "brace in the body"),
        ("class A {\n\"{\"\n}", 3, "brace in the body"),
        ("class A{\n(x)\n}", 3, "no name"),
        ("<<x>> Z", 2, "not there yet"),
        ("class Z\n<<x>> Y", 3, "not there yet"),
        ("class A <<x", 2, "not closed by >>"),
        ("class A <<>>", 2, "a word is expected"),
        ("namespace N {\nA --> B\n}", 3, "namespace holds"),
        ("namespace N {\nA : x\n}", 3, "namespace holds"),
        ("namespace N {\ndirection TB\n}", 3, "namespace holds"),
        ("namespace N {\n<<x>> A\n}", 3, "namespace holds"),
        ("namespace N {\nstyle A fill:red\n}", 3, "namespace holds"),
        ("namespace N\nclass A", 2, "{ is expected"),
        ("class A extra", 2, "end of the line"),
        ("class A; class B", 2, "end of the line"),
        ("A:::hot", 2, ":::"),
        ("class A:::", 2, "name of a style"),
        ("A :", 2, "member is expected"),
        ("style A", 2, "styles"),
        ("classDef a", 2, "styles"),
        ("cssClass A b", 2, "quotes"),
        ("cssClass \"A\"", 2, "name of a style"),
        ("click", 2, "name of a class"),
        ("accTitle Big", 2, "colon"),
        ("accDescr big", 2, "colon or a brace"),
        ("accDescr { open", 2, "not closed"),
    ] {
        let error = refused(body);
        assert_eq!((error.kind.clone(), error.line), (ErrorKind::Syntax, Some(line)), "{body}: {error}");
        assert!(error.words.contains(words), "{body}: {error}");
    }
}

#[test]
fn a_text_of_another_type_or_of_none_is_refused_with_what_it_is() {
    for (bytes, kind) in [
        (&b"flowchart TB\nA"[..], ErrorKind::OtherDiagram("flowchart".to_owned())),
        (b"sequenceDiagram\nA->>B: x", ErrorKind::OtherDiagram("sequenceDiagram".to_owned())),
        (b"stateDiagram-v2\nA", ErrorKind::OtherDiagram("stateDiagram-v2".to_owned())),
        (b"", ErrorKind::NotADiagram),
        (&[0xff, 0xfe], ErrorKind::NotText),
    ] {
        let error = read_class(bytes).unwrap_err();
        assert_eq!(error.kind, kind, "{error}");
        assert_eq!(error.line, None, "{error}");
    }
}

#[test]
fn nothing_but_a_semicolon_or_a_comment_stands_on_the_line_of_the_header() {
    for header in ["classDiagram", "classDiagram;", "classDiagram ; ", "classDiagram %% c", "  classDiagram-v2"] {
        assert_eq!(whole(&format!("{header}\nclass A")).classes.len(), 1, "{header}");
    }
    for header in ["classDiagram class A", "classDiagram TB", "classDiagram-V2", "ClassDiagram"] {
        let error = read_class(format!("{header}\nclass A").as_bytes()).unwrap_err();
        assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(1)), "{header}: {}", error.words);
    }
}

/// The line is the one of the text as it was given, front matter and comments counted.
#[test]
fn a_line_is_counted_in_the_text_as_it_was_given() {
    let error = read_class(b"---\ntitle: T\n---\n%% c\nclassDiagram\r\n%% d\r\nA => B\r\n").unwrap_err();
    assert_eq!(error.line, Some(7), "{error}");
}

use super::{Outline, bracketed, named};
use crate::cursor::Cursor;
use crate::notes::Notes;

const TABLE: &str = include_str!("tests.tsv");

fn read(text: &str) -> (Outline, Option<&'static str>, String) {
    let mut cursor = Cursor::new(text, 0);
    let (asked, label) = bracketed(&mut cursor, &mut Notes::default()).unwrap().unwrap();
    assert_eq!(cursor.rest(), "", "{text}");
    (asked.outline, asked.stands_for, label.shown("A", &mut Notes::default()))
}

fn outline(name: &str) -> Outline {
    match name {
        "Process" => Outline::Process,
        "Rounded" => Outline::Rounded,
        "Terminator" => Outline::Terminator,
        "Subroutine" => Outline::Subroutine,
        "Cylinder" => Outline::Cylinder,
        "LyingCylinder" => Outline::LyingCylinder,
        "Circle" => Outline::Circle,
        "Asymmetric" => Outline::Asymmetric,
        "Decision" => Outline::Decision,
        "Hexagon" => Outline::Hexagon,
        "LeanRight" => Outline::LeanRight,
        "LeanLeft" => Outline::LeanLeft,
        "Trapezoid" => Outline::Trapezoid,
        "ManualOperation" => Outline::ManualOperation,
        "DoubleCircle" => Outline::DoubleCircle,
        "Documents" => Outline::Documents,
        "FilledCircle" => Outline::FilledCircle,
        "FlippedTriangle" => Outline::FlippedTriangle,
        "Text" => Outline::Text,
        other => panic!("unknown outline {other:?}"),
    }
}

fn stand_in(name: &str) -> Option<&'static str> {
    match name {
        "" => None,
        "round" => Some("round"),
        "odd" => Some("odd"),
        "double circle" => Some("double circle"),
        other => panic!("unknown stand-in {other:?}"),
    }
}

#[test]
fn each_pair_of_brackets_asks_for_its_outline() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "pair") {
        let (open, close) = (row.get("open"), row.get("close"));
        let outline = outline(row.get("outline"));
        let stands_for = stand_in(row.get("stands_for"));
        for text in ["a/b \\ c", "\"a/b \\ c\"", " \"a/b \\ c\" ", "\n a/b \\ c\n"] {
            assert_eq!(read(&format!("{open}{text}{close}")), (outline, stands_for, "a/b \\ c".to_owned()), "{open}{text}{close}");
        }
    }
    assert_eq!(read("[]").2, "");
    assert_eq!(read("[\"a [b] (c)\"]").2, "a [b] (c)");
}

#[test]
fn brackets_that_do_not_close_or_hold_others_are_refused() {
    for text in ["[a", "[\"a]", "[\"a\" [b]]", "[a (b)]", "[a|b]", "[say \"hi\"]", "[/a]", "((a)", "{{a}", "[|f|a]", "[a [b]]", "[/api/users]"] {
        assert!(bracketed(&mut Cursor::new(text, 0), &mut Notes::default()).is_err(), "{text}");
    }
    assert_eq!(bracketed(&mut Cursor::new("--> B", 0), &mut Notes::default()).unwrap(), None);
}

/// A name or a pair of brackets whose shape the drawing only stands in for, or draws with geometry of its own, is kept by its short name.
#[test]
fn a_shape_without_a_master_of_its_own_keeps_its_short_name() {
    for (name, kept) in [
        ("rect", None),
        ("database", None),
        ("lean-r", None),
        ("manual", None),
        ("event", Some("rounded")),
        ("odd", Some("odd")),
        ("lean-left", Some("lean-l")),
        ("priority", Some("trap-b")),
        ("double-circle", Some("dbl-circ")),
        ("manual-file", Some("flip-tri")),
        ("text", Some("text")),
        ("start", Some("sm-circ")),
        ("stop", Some("fr-circ")),
        ("junction", Some("f-circ")),
        ("lined-document", Some("lin-doc")),
        ("tagged-document", Some("tag-doc")),
        ("das", Some("h-cyl")),
        ("disk", Some("lin-cyl")),
        ("notched-rectangle", Some("notch-rect")),
        ("collate", Some("hourglass")),
        ("lightning-bolt", Some("bolt")),
        ("stored-data", Some("bow-rect")),
        ("tagged-process", Some("tag-rect")),
        ("processes", Some("st-rect")),
        ("brace-r", Some("brace-r")),
        ("comment", Some("brace")),
        ("person", Some("person")),
        ("no such shape", None),
        ("DB", None),
    ] {
        assert_eq!(named(name).kept, kept, "{name}");
    }
    let kept = |text: &str| bracketed(&mut Cursor::new(text, 0), &mut Notes::default()).unwrap().unwrap().0.kept;
    let brackets = ["(x)", ">x]", "(((x)))", "[\\x\\]", "[/x\\]", "[x]", "((x))", "[\\x/]", "[/x/]", "{x}"];
    let wanted = [Some("rounded"), Some("odd"), Some("dbl-circ"), Some("lean-l"), Some("trap-b"), None, None, None, None, None];
    assert_eq!(brackets.map(kept), wanted);
}

#[test]
fn a_name_asks_for_its_outline_and_an_unknown_one_for_a_box() {
    for row in diacraft_testkit_base::tsv::rows(TABLE).iter().filter(|row| row.get("case") == "name") {
        let name = row.get("name");
        let outline = outline(row.get("outline"));
        let is_exact = row.bool("is_exact");
        let asked = named(name);
        assert_eq!((asked.outline, asked.stands_for.map(str::to_owned)), (outline, (!is_exact).then(|| name.to_owned())), "{name}");
    }
}

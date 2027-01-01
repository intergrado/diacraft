use diacraft_doc::RowKey;
use diacraft_formula::parse;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::{ReferenceRows, asks_to_follow};

fn asks(formula: &str) -> bool {
    parse(formula).ast.as_ref().is_ok_and(asks_to_follow)
}

#[test]
fn the_call_is_found_wherever_it_stands_in_the_formula() {
    for formula in [
        r#"RUNADDONWARGS("OPC","/CMD=3")"#,
        r#"runaddonwargs("opc", " /cmd=3 ")"#,
        r#"IF(Width>0,RUNADDONWARGS("OPC","/CMD=3"),0)"#,
        r#"DEPENDSON(TheText)+RUNADDONWARGS("OPC","/CMD=3")"#,
        r#"-(1+RUNADDONWARGS("OPC","/CMD=3"))%"#,
    ] {
        assert!(asks(formula), "{formula}");
    }
}

#[test]
fn another_call_or_the_words_of_the_call_in_a_string_ask_for_nothing() {
    for formula in [
        "0",
        r#"RUNADDONWARGS("OPC","/CMD=1")"#,
        r#"RUNADDONWARGS("OTHER","/CMD=3")"#,
        r#"RUNADDONWARGS("OPC")"#,
        "RUNADDONWARGS()",
        r#"RUNADDON("OPC","/CMD=3")"#,
        r#""RUNADDONWARGS(""OPC"",""/CMD=3"")""#,
        r#"RUNADDONWARGS("OPC","/CMD=3""#,
    ] {
        assert!(!asks(formula), "{formula}");
    }
}

#[test]
fn a_shape_without_one_of_the_three_rows_has_none_of_them() {
    let rows = ["OPCShapeID", "OPCDPageID", "OPCDShapeID"];
    let read = |left_out: Option<&str>, empty: Option<&str>| {
        let mut shape = ShapeBuilder::new(1);
        for row in rows.into_iter().filter(|row| Some(*row) != left_out) {
            shape = shape.row_cell("User", None, RowKey::name(row), "Value", if empty == Some(row) { "" } else { row });
        }
        let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
        ReferenceRows::of(doc.page(1).unwrap().shapes.get(0).unwrap()).map(|held| [held.own, held.page, held.other].map(str::to_owned))
    };
    assert_eq!(read(None, None), Some(rows.map(str::to_owned)));
    for row in rows {
        assert_eq!(read(Some(row), None), None, "no {row}");
        assert_eq!(read(None, Some(row)), None, "an empty {row}");
    }
}

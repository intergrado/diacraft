//! A fraction joined to a text in a drawing whose language writes a decimal comma: the text that is shown has the comma, and a formula that reads the text as a number, as a formula or as
//! a list reads the number that was joined.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, CellError, EvalCtx, EvalOptions, Evaluator, Scope, Value, action_calls, commit_in};
use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use crate::{E, mismatch, probe};

/// The languages of the tests that write a comma.
const COMMA: [&str; 2] = ["de-DE", "pt-BR"];

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn sheet() -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0))
}

/// The probe formula worked out on the shape `setup` makes, in a drawing of `language`.
fn worked(language: &str, setup: impl FnOnce(ShapeBuilder) -> ShapeBuilder, formula: &str) -> Value {
    let (mut doc, at) = probe(setup, formula);
    Arc::make_mut(&mut doc.props).language = Some(Arc::from(language));
    Evaluator::new(&doc, &mut EvalCtx::default()).evaluate(&at)
}

/// A shape 2 by 3 with a text of its own that holds a formula with a fraction, and one that holds a fraction alone.
fn texts(shape: ShapeBuilder) -> ShapeBuilder {
    shape
        .cell("Width", "2")
        .cell("Height", "3")
        .row_formula("User", None, RowKey::name("Factor"), "Value", r#"""&1.5"#, "0")
        .row_formula("User", None, RowKey::name("Formula"), "Value", r#""Height*"&1.5"#, "0")
        .row_formula("User", None, RowKey::name("Through"), "Value", r#"User.Formula&"+"&0.5"#, "0")
        .row_formula("User", None, RowKey::name("List"), "Value", r#"0.5&";"&1.5&";"&2.5"#, "0")
}

fn check(languages: &[&str], rows: &[(&str, E)]) {
    let mut failures = Vec::new();
    for language in languages {
        for (formula, expected) in rows {
            if let Some(why) = mismatch(&worked(language, texts, formula), expected) {
                failures.push(format!("{language} `{formula}`: {why}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} failed:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn a_joined_fraction_reads_back_as_the_number() {
    let rows = [
        (r#"(""&1.5)+1"#, E::N(2.5)),
        (r#"1+(""&1.5)"#, E::N(2.5)),
        (r#"-(""&1.5)"#, E::N(-1.5)),
        (r#"_ADD(""&1.5,1)"#, E::N(2.5)),
        (r#"MAX(""&1.5,1)"#, E::N(1.5)),
        (r#"(""&1.5)>1.2"#, E::B(true)),
        (r#"(""&1.5)=1.5"#, E::B(true)),
        (r#"AND(""&0.5,1)"#, E::B(true)),
        (r#"IF(""&0.5,1,2)"#, E::N(1.0)),
        (r#"("2*"&1.5)+1"#, E::N(4.0)),
        (r#"SUM("MAX(1,"&1.5&")",1)"#, E::N(2.5)),
        ("User.Factor+1", E::N(2.5)),
        ("(User.Through)+1", E::Any(6.0)),
        ("IFERROR(User.Formula,0)*2", E::Any(9.0)),
    ];
    check(&COMMA, &rows);
    check(&["en-US"], &rows);
}

#[test]
fn a_text_that_is_shown_keeps_the_comma() {
    check(
        &COMMA,
        &[
            (r#"""&1.5"#, E::T("1,5")),
            (r#""x"&(1.5+1)"#, E::T("x2,5")),
            (r#""x"&(""&1.5)+1&"y""#, E::T("x2,5y")),
            (r#""x"&((""&1.5)+1)"#, E::T("x2,5")),
            (r#"_CAT("x",2.5)"#, E::T("x2,5")),
            (r#"IF(1.5>1,"x"&2.5,0)"#, E::T("x2,5")),
            (r#"GUARD("x"&2.5)"#, E::T("x2,5")),
            ("User.Through", E::T("Height*1,5+0,5")),
            (r#"STRSAME(""&1.5,"1,5")"#, E::B(true)),
            (r#"FIND(",",""&1.5)"#, E::N(2.0)),
        ],
    );
}

/// The comma is the mark of the drawing's language alone, and only where the text is one number.
#[test]
fn a_text_with_a_comma_is_a_number_only_where_the_language_writes_it() {
    check(&COMMA, &[(r#""1,5"+1"#, E::N(2.5)), (r#""1.234,5"+1"#, E::Err(CellError::Value)), (r#""MAX(1,5)"+1"#, E::N(6.0))]);
    check(&["en-US"], &[(r#""1,5"+1"#, E::Err(CellError::Value)), (r#""MAX(1,5)"+1"#, E::N(6.0)), (r#"LOOKUP(1.5,"0,5;1,5")"#, E::N(-1.0))]);
}

#[test]
fn a_list_is_cut_and_searched_by_the_number() {
    let rows = [
        (r#"LOOKUP(1.5,"0.5;1.5;2.5")"#, E::N(1.0)),
        (r#"LOOKUP(1.5,0.5&";"&1.5)"#, E::N(1.0)),
        (r#"LOOKUP(1.5,"0.5,1.5",",")"#, E::N(1.0)),
        ("LOOKUP(1.5,User.List)", E::N(1.0)),
        ("LOOKUP(User.Factor,User.List)", E::N(1.0)),
        (r#"INDEX(1,0.5&","&1.5,",")*2"#, E::N(3.0)),
    ];
    check(&COMMA, &rows);
    check(&["en-US"], &rows);
    check(
        &COMMA,
        &[
            (r#"LOOKUP(1.5,"0,5;1,5;2,5")"#, E::N(1.0)),
            (r#"LOOKUP("1,5","0.5;1.5")"#, E::N(1.0)),
            (r#"INDEX(1,0.5&";"&1.5)"#, E::T("1,5")),
            (r#"INDEX(1,0.5&","&1.5,",")"#, E::T("1,5")),
            (r#"INDEX(1,"a,b",",")"#, E::T("b")),
        ],
    );
}

#[test]
fn a_category_with_a_fraction_is_found_by_either_mark() {
    for list in [r#""Tee 1.5;Duct""#, r#""Tee "&1.5&";Duct""#, r#""Tee 1,5;Duct""#] {
        for language in COMMA {
            let held = |s: ShapeBuilder| s.row_formula("User", None, RowKey::name("msvShapeCategories"), "Value", list, "0");
            assert_eq!(worked(language, held, r#"HASCATEGORY("Tee "&1.5)"#), Value::Bool(true), "{language} {list}");
        }
    }
}

/// The formula the cell of the shape holds of its own.
fn formula(doc: &Document, addr: &CellAddr) -> Option<String> {
    match doc.sheet_of(&sheet())?.lookup(addr) {
        Lookup::Found(cell) => match &cell.formula {
            FormulaSlot::Local(f) => Some(f.source.to_string()),
            _ => None,
        },
        Lookup::Missing | Lookup::Deleted => None,
    }
}

/// The text a `SETF` writes is a formula, whose decimal mark is the point.
#[test]
fn a_fraction_joined_into_the_text_of_a_setf_has_the_point() {
    let action = CellAddr::in_row("Actions", None, RowKey::name("Go"), "Action");
    for language in ["de-DE", "pt-BR", "en-US"] {
        for (call, want) in [
            (r#"SETF("Width","Height*"&1.5)"#, "Height*1.5"),
            (r#"SETF("Width","MAX(Height,"&1.5&")")"#, "MAX(Height,1.5)"),
            (r#"SETF(GETREF(Width),IF(1,"Height*"&1.5,0))"#, "Height*1.5"),
            ("SETF(GETREF(Width),User.Formula)", "Height*1.5"),
            ("SETF(GETREF(Width),User.Through)", "Height*1.5+0.5"),
            (r#"SETF(GETREF(Width),""&1.5)"#, "1.5"),
        ] {
            let shape = texts(ShapeBuilder::new(1)).row_formula("Actions", None, RowKey::name("Go"), "Action", call, "0");
            let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
            Arc::make_mut(&mut doc.props).language = Some(Arc::from(language));
            let calls = action_calls(&doc, &CellAddress::new(sheet(), action.clone()), &EvalOptions::default(), &Budget::default()).unwrap();
            assert_eq!(calls.failed(), 0, "{language} {call}");
            let done = calls.write(&mut doc);
            assert_eq!(done.written.len(), 1, "{language} {call}");
            assert_eq!(formula(&doc, &CellAddr::direct("Width")).as_deref(), Some(want), "{language} {call}");
        }
    }
}

/// A cell that holds a number reads the text its formula gives as one, so the text it saves has the point; a cell of a person's own holds the text as it is shown, and a number the file
/// saved there stays when the text says that number.
#[test]
fn a_commit_saves_a_number_s_text_with_the_point_and_a_shown_text_with_the_comma() {
    let shape = ShapeBuilder::new(1)
        .cell("Height", "3")
        .formula("Width", r#"""&1.5"#, "7")
        .formula("LineColor", r#""RGB("&1.5*2&",4,5)""#, "0")
        .row_formula("User", None, RowKey::name("Shown"), "Value", r#""x"&1.5"#, "0")
        .row_formula("User", None, RowKey::name("Same"), "Value", r#"""&1.5"#, "1.5");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    Arc::make_mut(&mut doc.props).language = Some(Arc::from("de-DE"));
    commit_in(&mut doc, &Budget::default(), EvalOptions::default(), Scope::Document);
    let value = |addr: &CellAddr| match doc.sheet_of(&sheet()).unwrap().lookup(addr) {
        Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().to_owned()),
        Lookup::Missing | Lookup::Deleted => None,
    };
    assert_eq!(value(&CellAddr::direct("Width")).as_deref(), Some("1.5"));
    assert_eq!(value(&CellAddr::direct("LineColor")).as_deref(), Some("#030405"));
    assert_eq!(value(&user("Shown")).as_deref(), Some("x1,5"));
    assert_eq!(value(&user("Same")).as_deref(), Some("1.5"));
}

/// Each cell reads the one before it twice, in a formula that wants a number: a cell's text is worked out in the universal spelling once.
#[test]
fn a_chain_of_joined_texts_is_worked_out_again_once_for_each_cell() {
    let mut shape = ShapeBuilder::new(1).row_formula("User", None, RowKey::name("C0"), "Value", r#"""&0.5"#, "0");
    for i in 1..40 {
        let text = format!(r#"LEFT(User.C{0},3)&LEFT("",LEN(User.C{0}))"#, i - 1);
        shape = shape.row_formula("User", None, RowKey::name(&format!("C{i}")), "Value", &text, "0");
    }
    let mut doc = DocBuilder::new()
        .page(1, PageBuilder::new().shape(shape.row_formula("User", None, RowKey::name("Probe"), "Value", "User.C39+1", "0")))
        .build();
    Arc::make_mut(&mut doc.props).language = Some(Arc::from("de-DE"));
    let mut ctx = EvalCtx::default();
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    assert_eq!(mismatch(&evaluator.evaluate(&CellAddress::new(sheet(), crate::probe_addr())), &E::N(1.5)), None);
    assert!(evaluator.stats().steps < 5_000, "{:?}", evaluator.stats());
}

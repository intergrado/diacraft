use diacraft_doc::{FormulaSlot, SheetRef};

use super::super::fixtures::{constant, drawing, put};
use super::*;

const KEY: &str = "0123456789abcdef";

fn on_shape(doc: &mut Document, page: u32, path: &[u32], cell: Cell) {
    put(&mut shape_mut(doc, page, path).unwrap().sheet, ROW, cell);
}

fn text(doc: &Document, sheet: &SheetRef, row: &str, cell: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(row), cell);
    match doc.sheet_of(sheet)?.lookup(&addr) {
        diacraft_doc::Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()),
        _ => None,
    }
}

#[test]
fn each_holder_gets_its_row_with_the_key_and_the_words_and_is_found_by_it() {
    let mut doc = drawing();
    put(&mut doc.sheet, "BpmnResource_2", constant("Clerk"));
    let shape = |page, id| Holder::Shape { page, id };
    let holders_of = [Holder::Document, Holder::Resource(2), Holder::Page(0), shape(0, 1), shape(0, 4), Holder::Page(5), shape(5, 2)];
    let named: Vec<(Holder, Arc<str>)> = holders_of.iter().enumerate().map(|(at, holder)| (*holder, Arc::from(format!("k{at}")))).collect();
    name_entries(&mut doc, &named);
    let found: Vec<(Holder, Arc<str>)> = holders(&doc).map(|(holder, key)| (holder, Arc::from(key))).collect();
    assert_eq!(found, named);
    for (holder, key) in &named {
        assert_eq!(key_of(&doc, *holder), Some(&**key), "{holder:?}");
    }
    for holder in [shape(0, 2), shape(0, 3), shape(0, 9), shape(9, 1), Holder::Page(9), Holder::Resource(1)] {
        assert_eq!(key_of(&doc, holder), None, "{holder:?}");
    }
    assert_eq!(text(&doc, &SheetRef::Document, ROW, "Prompt").unwrap(), "Settings of another program, kept for BPMN files");
    assert_eq!(text(&doc, &SheetRef::Document, "BpmnResource_2_Settings", "Value").unwrap(), "k1");
    assert_eq!(text(&doc, &SheetRef::Document, "BpmnResource_2_Settings", "Prompt").unwrap(), PROMPT);
}

#[test]
fn a_holder_that_the_drawing_lacks_gets_nothing() {
    let mut doc = drawing();
    let before = doc.clone();
    let lacking = [Holder::Page(9), Holder::Shape { page: 0, id: 9 }, Holder::Shape { page: 9, id: 1 }];
    name_entries(&mut doc, &lacking.map(|holder| (holder, Arc::<str>::from("a"))));
    assert_eq!(doc, before);
}

/// Only a constant text of 1 to 40 characters is a key.
#[test]
fn bpmnkeep_v12_a_formula_an_inherited_row_and_a_long_text_are_no_keys() {
    let held = |cell: Cell| {
        let mut doc = drawing();
        on_shape(&mut doc, 0, &[1], cell);
        let key = key_of(&doc, Holder::Shape { page: 0, id: 2 }).map(str::to_owned);
        assert_eq!(holders(&doc).count(), usize::from(key.is_some()));
        key
    };
    assert_eq!(held(constant(KEY)).as_deref(), Some(KEY));
    assert_eq!(held(constant(&"\u{e9}".repeat(40))), Some("\u{e9}".repeat(40)));
    let typed = Cell::with_formula("\"typed\"", Some(Value::from_text("typed")));
    assert_eq!(held(typed).as_deref(), Some("typed"), "a text typed as a formula is a constant");
    for (what, cell) in [
        ("no text", constant("")),
        ("41 characters", constant(&"x".repeat(41))),
        ("1 MiB", constant(&"x".repeat(1 << 20))),
        ("a formula", Cell::with_formula("\"a\"&\"b\"", Some(Value::from_text("ab")))),
        ("inherited", Cell { formula: FormulaSlot::Inherit, ..constant(KEY) }),
        ("no formula", Cell { formula: FormulaSlot::NoFormula, ..constant(KEY) }),
        ("no value", Cell::default()),
    ] {
        assert_eq!(held(cell), None, "{what}");
    }
}

#[test]
fn a_deleted_row_and_a_deleted_shape_name_nothing() {
    let mut doc = drawing();
    on_shape(&mut doc, 0, &[0], constant(KEY));
    on_shape(&mut doc, 0, &[1], constant(KEY));
    shape_mut(&mut doc, 0, &[0]).unwrap().del = true;
    let sheet = Arc::make_mut(&mut shape_mut(&mut doc, 0, &[1]).unwrap().sheet);
    sheet.row_mut(&SectionKey::new("User", None), &RowKey::name(ROW)).unwrap().del = true;
    assert_eq!(holders(&doc).count(), 0);
    assert_eq!([1, 2].map(|id| key_of(&doc, Holder::Shape { page: 0, id })), [None, None]);
}

#[test]
fn the_row_of_a_resource_counts_while_the_resource_is_there_and_its_number_is_spelled_as_it_is() {
    let mut doc = drawing();
    for number in ["1", "01", "0", "", "1000001"] {
        put(&mut doc.sheet, &format!("BpmnResource_{number}_Settings"), constant(KEY));
    }
    assert_eq!(holders(&doc).count(), 0);
    for row in ["BpmnResource_1", "BpmnResource_01", "BpmnResource_0", "BpmnResource_1000001"] {
        put(&mut doc.sheet, row, constant("Clerk"));
    }
    assert_eq!(holders(&doc).collect::<Vec<_>>(), [(Holder::Resource(1), KEY)]);
}

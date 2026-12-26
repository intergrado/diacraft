use diacraft_doc::CellName;

use super::*;
use crate::ext::fingerprint::Fp;
use crate::limits::Limits;

/// A section with one cell and a row of three: a constant, a formula and `No Formula`.
fn master(ix: Option<u32>) -> Arc<Section> {
    let cell = |formula: Option<&str>, value: &str| Cell::read(formula, Some(value), Some("IN"), None, &mut 1_000);
    let mut section = Section::new("Geometry", ix);
    section.cells.insert(CellName::new("NoFill"), cell(Some("TRUE"), "1"));
    let mut row = Row { ix: Some(1), row_type: Some(Arc::from("LineTo")), ..Row::default() };
    row.cells.insert(CellName::new("A"), cell(None, "5"));
    row.cells.insert(CellName::new("B"), cell(Some("Width*2"), "6"));
    row.cells.insert(CellName::new("C"), cell(Some("No Formula"), "7"));
    row.cells.insert(CellName::new("D"), Cell::default());
    section.rows.push(Arc::new(row));
    Arc::new(section)
}

fn made(masters: &[Arc<Section>], ways: Vec<SectionWay>, fits: bool) -> Option<Vec<Arc<Section>>> {
    let limits = Limits::default();
    let item = AsMaster { stamp: Fp(0), size: (1.0, 1.0), sections: ways };
    sections(&mut Reader::new(&limits), masters, &item, fits).unwrap()
}

/// Each cell as an instance holds it: its slot, its value and its unit.
#[test]
fn a_copy_inherits_the_formulas_and_has_the_constants() {
    let copy = made(&[master(Some(0))], vec![SectionWay::Copy(Some(0), vec![])], true).unwrap();
    let row = copy[0].rows.first().unwrap();
    let said = |cell: &Cell| (cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|v| v.text().to_owned()));
    assert_eq!(said(copy[0].cells.get("NoFill").unwrap()), (Some("Inh".to_owned()), Some("1".to_owned())));
    assert_eq!(said(row.cells.get("A").unwrap()), (None, Some("5".to_owned())));
    assert_eq!(said(row.cells.get("B").unwrap()), (Some("Inh".to_owned()), Some("6".to_owned())));
    assert_eq!(said(row.cells.get("C").unwrap()), (Some("No Formula".to_owned()), Some("7".to_owned())));
    assert!(row.cells.get("D").is_none(), "a cell that says nothing gives none");
    assert_eq!(row.cells.get("B").unwrap().unit.as_deref(), Some("IN"));
    // At another size what a formula comes to is not known, and a constant is.
    let copy = made(&[master(Some(0))], vec![SectionWay::Copy(Some(0), vec![])], false).unwrap();
    let row = copy[0].rows.first().unwrap();
    assert_eq!(said(row.cells.get("A").unwrap()).1.as_deref(), Some("5"));
    assert_eq!(said(row.cells.get("B").unwrap()), (Some("Inh".to_owned()), None));
}

/// A formula with a saved value in a section the item names, copied or not, is what a cell of a shape of another size would read as.
#[test]
fn a_section_with_a_saved_formula_follows_the_size() {
    let limits = Limits::default();
    let follows = |masters: &[Arc<Section>], ways: Vec<SectionWay>| {
        let item = AsMaster { stamp: Fp(0), size: (1.0, 1.0), sections: ways };
        follows_the_size(&mut Reader::new(&limits), masters, &item).unwrap()
    };
    let mut constant = Section::new("Geometry", Some(1));
    constant.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("0")));
    constant.cells.insert(CellName::new("NoLine"), Cell { formula: FormulaSlot::Inherit, ..Cell::default() });
    let masters = [master(Some(0)), Arc::new(constant)];
    assert!(follows(&masters, vec![SectionWay::Copy(Some(0), vec![])]));
    assert!(follows(&masters, vec![SectionWay::Inherits(Some(0))]));
    assert!(!follows(&masters, vec![SectionWay::Copy(Some(1), vec![]), SectionWay::Inherits(Some(1))]));
}

#[test]
fn an_item_that_does_not_fit_the_masters_sections_gives_none() {
    let masters = [master(Some(0)), master(Some(1)), master(Some(1))];
    let own = |at: usize| {
        let mut values = vec![ValueWay::Masters; at];
        values.push(ValueWay::Own("3".to_owned()));
        SectionWay::Copy(Some(0), values)
    };
    assert!(made(&masters, vec![SectionWay::Inherits(Some(0))], true).unwrap().is_empty());
    assert_eq!(made(&masters, vec![own(0)], true).unwrap().len(), 1);
    for ways in [
        vec![SectionWay::Copy(Some(7), vec![])],
        vec![SectionWay::Inherits(None)],
        // The master holds two of that number.
        vec![SectionWay::Copy(Some(1), vec![])],
        // A constant and `No Formula` are the master's.
        vec![own(1)],
        vec![own(3)],
        // One value more than the section has cells.
        vec![own(5)],
    ] {
        assert!(made(&masters, ways.clone(), true).is_none(), "{ways:?}");
    }
}

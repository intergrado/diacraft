//! The rows that formulas name by number.

use std::cell::Cell as Counter;
use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Owner, Page, Resolver, Shape, ShapeList, ShapeRef, Style};

use super::super::kind::Kind;
use super::NamedRows;

/// Shape 1 of page 1, which stands for the shape of master 1, with these formulas; shape 2 beside it has none.
fn drawing(of_shape: &str, of_master: &str, of_style: &str) -> Document {
    let with = |mut shape: Shape, source: &str| {
        if !source.is_empty() {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Width"), Cell::with_formula(source, None));
        }
        Arc::new(shape)
    };
    let mut doc = Document::empty();
    let mut style = Style { id: 3, ..Style::default() };
    if !of_style.is_empty() {
        Arc::make_mut(&mut style.sheet).cells.insert(CellName::new("LineWeight"), Cell::with_formula(of_style, None));
    }
    doc.styles.push(Arc::new(style));
    doc.masters.push(Arc::new(Master { id: 1, shapes: ShapeList::from_vec(vec![with(Shape::new(5), of_master)]), ..Master::default() }));
    let first = with(Shape { master: Some(1), ..Shape::new(1) }, of_shape);
    doc.pages.push(Arc::new(Page { id: 1, shapes: ShapeList::from_vec(vec![first, Arc::new(Shape::new(2))]), ..Page::new(1, "P") }));
    doc
}

fn at(place: u32) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: vec![place] }
}

fn of_the_master() -> ShapeRef {
    ShapeRef { owner: Owner::Master(1), path: vec![0] }
}

/// The rows of letters from 0 to 3 that may not get another format, for the shape at `at`.
fn held(doc: &Document, at: &ShapeRef, master: Option<&ShapeRef>) -> Vec<u32> {
    let named = NamedRows::of(&Resolver::new(doc), |_| true).unwrap();
    (0..4).filter(|ix| named.holds_one_of(at, master, Kind::Letters, &BTreeSet::from([*ix]))).collect()
}

#[test]
fn a_formula_holds_the_row_it_names_for_its_shape_and_for_its_master() {
    let doc = drawing("Char.Size[2]*2", "", "");
    assert_eq!(held(&doc, &at(0), Some(&of_the_master())), [1]);
    assert_eq!(held(&doc, &of_the_master(), None), [1], "the shape reads the row there when it holds none");
    assert_eq!(held(&doc, &at(1), None), Vec::<u32>::new(), "the shape beside it");
}

#[test]
fn a_formula_of_the_master_holds_the_row_for_the_shapes_of_it() {
    let doc = drawing("", "Char.Size[3]", "");
    assert_eq!(held(&doc, &at(0), Some(&of_the_master())), [2]);
    assert_eq!(held(&doc, &at(1), None), Vec::<u32>::new());
}

#[test]
fn a_name_with_no_number_is_the_first_row() {
    for source in ["Char.Size", "Character.Size", "cHAR.sIZE*1", "Char.Size[1]"] {
        assert_eq!(held(&drawing(source, "", ""), &at(0), None), [0], "{source}");
    }
}

#[test]
fn a_formula_that_names_another_sheet_and_one_in_quotes_count_for_every_shape() {
    for source in ["Sheet.2!Char.Size[2]", "SETF(\"Char.Size[2]\",1)", "SETF(GetRef(Sheet.2!Char.Size[2]),1)"] {
        assert_eq!(held(&drawing(source, "", ""), &at(1), None), [1], "{source}");
    }
    assert_eq!(held(&drawing("", "", "Char.Size[2]"), &at(1), None), [1], "a style's");
    assert_eq!(held(&drawing("SETF(\"Char.Size[\"&2&\"]\",1)", "", ""), &at(1), None), [0, 1, 2, 3], "a name that is put together");
}

#[test]
fn words_that_say_a_section_name_no_row() {
    for source in ["\"Read the paragraph.\"", "Prop.Character", "CHAR(10)"] {
        assert_eq!(held(&drawing(source, "", ""), &at(0), None), Vec::<u32>::new(), "{source}");
    }
}

/// The number of a cell of `Tabs` says the row and the stop together.
#[test]
fn a_formula_that_names_a_stop_holds_every_row_of_stops() {
    let doc = drawing("Tabs.Position[12]", "", "");
    let named = NamedRows::of(&Resolver::new(&doc), |_| true).unwrap();
    let rows = BTreeSet::from([0, 1]);
    assert!(named.holds_one_of(&at(0), None, Kind::Tabs, &rows) && !named.holds_one_of(&at(0), None, Kind::Letters, &rows));
    assert!(!named.holds_one_of(&at(0), None, Kind::Tabs, &BTreeSet::new()), "no row of stops moves");
}

#[test]
fn nothing_is_said_when_the_looks_are_used_up() {
    let doc = drawing("Char.Size[2]", "", "");
    let left = Counter::new(1usize);
    let take = |wanted: usize| left.get().checked_sub(wanted).map(|rest| left.set(rest)).is_some();
    assert!(NamedRows::of(&Resolver::new(&doc), take).is_none());
}

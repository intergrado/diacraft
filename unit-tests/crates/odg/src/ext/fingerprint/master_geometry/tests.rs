use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};

use super::*;

/// A cell with this value, and with this formula where it has one.
fn cell(formula: Option<&str>, value: &str) -> Cell {
    Cell::read(formula, Some(value), None, None, &mut 1_000)
}

fn row(ix: u32, kind: &str, x: Cell) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    row.cells.insert(CellName::new("Y"), cell(None, "0"));
    row.cells.insert(CellName::new("X"), x);
    Arc::new(row)
}

/// The section of the master of V172.
fn section() -> Section {
    let mut section = Section::new(GEOMETRY, Some(0));
    section.cells.insert(CellName::new("NoShow"), cell(None, "0"));
    section.rows.push(row(1, "MoveTo", cell(Some("Width*0.1"), "0.1")));
    section.rows.push(row(2, "LineTo", cell(Some("Width*0.9"), "0.9")));
    section
}

fn stamp(sections: Vec<Section>) -> Fp {
    let mut shape = Shape::new(6);
    Arc::make_mut(&mut shape.sheet).sections = sections.into_iter().map(Arc::new).collect();
    master_geometry_fp(&shape)
}

/// The stamp of the master, worked out apart from this code: it is in files, and stays what it is.
#[test]
fn the_stamp_of_a_masters_geometry_is_the_one_files_hold() {
    assert_eq!(stamp(vec![section()]).text(), "4bbbfb5781c3af64");
}

#[test]
fn a_change_of_anything_the_stamp_is_of_changes_it() {
    let was = stamp(vec![section()]);
    let changed = |change: &dyn Fn(&mut Section)| {
        let mut section = section();
        change(&mut section);
        stamp(vec![section])
    };
    let of_row = |change: &dyn Fn(&mut Row)| changed(&|s| change(Arc::make_mut(s.rows.get_mut(1).unwrap())));
    let others = [
        changed(&|s| s.ix = Some(1)),
        changed(&|s| s.ix = None),
        changed(&|s| {
            s.cells.insert(CellName::new("NoShow"), cell(None, "1"));
        }),
        changed(&|s| {
            s.cells.insert(CellName::new("NoFill"), cell(None, "0"));
        }),
        changed(&|s| s.rows.push(row(3, "LineTo", cell(None, "1")))),
        of_row(&|r| r.ix = Some(3)),
        of_row(&|r| r.row_type = Some(Arc::from("ArcTo"))),
        of_row(&|r| r.row_type = None),
        of_row(&|r| {
            r.cells.insert(CellName::new("X"), cell(Some("Width*0.8"), "0.9"));
        }),
        of_row(&|r| {
            r.cells.insert(CellName::new("X"), cell(None, "0.9"));
        }),
        of_row(&|r| {
            r.cells.insert(CellName::new("X"), cell(Some("Width*0.9"), "0.91"));
        }),
        of_row(&|r| r.cells.get_mut("X").unwrap().value = None),
        stamp(vec![section(), section()]),
        stamp(vec![]),
    ];
    for (at, other) in others.iter().enumerate() {
        assert_ne!(*other, was, "change {at}");
        assert!(!others[..at].contains(other), "change {at} is another change");
    }
}

/// A section of another name, the unit of a cell and the order the cells were read in are no part of the geometry's stamp.
#[test]
fn what_is_no_geometry_leaves_the_stamp() {
    let was = stamp(vec![section()]);
    assert_eq!(stamp(vec![Section::new("User", None), section()]), was);
    let mut other = section();
    let row = Arc::make_mut(other.rows.get_mut(1).unwrap());
    row.cells.get_mut("X").unwrap().unit = Some(Value::from_text("IN").shared_text().clone());
    assert_eq!(stamp(vec![other]), was);
}

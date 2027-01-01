use diacraft_doc::{Cell, CellName, Value};

use super::*;

fn row(kind: &str, cells: &[(&str, &str, Option<&str>)]) -> Arc<Row> {
    let mut row = Row { row_type: Some(kind.into()), ..Row::default() };
    for (name, value, formula) in cells {
        row.cells.insert(CellName::new(name), Cell::read(*formula, Some(value), None, None, &mut 1_000));
    }
    Arc::new(row)
}

fn section(ix: u32, flags: &[&str], rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(ix));
    for flag in flags {
        section.cells.insert(CellName::new(flag), Cell::constant(Value::from_text("1")));
    }
    section.rows.extend(rows);
    Arc::new(section)
}

/// The rectangle that stands for an outline is filled where a section shown is filled, and stroked where one is stroked.
#[test]
fn the_stand_in_is_filled_and_stroked_as_the_sections_shown_are() {
    let line = || vec![row("MoveTo", &[]), row("NURBSTo", &[])];
    let of = |sections: Vec<Arc<Section>>| {
        let path = stand_in(&Sheet { sections, ..Sheet::default() });
        path.strip_prefix("M 0 0 L 21600 0 21600 21600 0 21600 Z ").unwrap().to_owned()
    };
    assert_eq!(of(vec![section(0, &[], line())]), "N");
    assert_eq!(of(vec![section(0, &["NoFill"], line())]), "F N");
    assert_eq!(of(vec![section(0, &["NoLine"], line())]), "S N");
    assert_eq!(of(vec![section(0, &["NoFill", "NoLine"], line())]), "F S N");
    assert_eq!(of(vec![section(0, &["NoShow"], line())]), "F S N");
    assert_eq!(of(vec![]), "F S N");
    // One section that is filled and one that is stroked, and a hidden one beside a line.
    assert_eq!(of(vec![section(0, &["NoFill"], line()), section(1, &["NoLine"], line())]), "N");
    assert_eq!(of(vec![section(0, &["NoFill"], line()), section(1, &["NoShow"], line())]), "F N");
    // A line with no end has no inside, and a deleted section shows nothing.
    assert_eq!(of(vec![section(0, &[], vec![row("InfiniteLine", &[])])]), "F N");
    let mut gone = (*section(0, &[], line())).clone();
    gone.del = true;
    assert_eq!(of(vec![Arc::new(gone), section(1, &["NoFill"], line())]), "F N");
}

/// A row ends by its value where a coordinate is a length; zero, a share of the size, a cell named and the shares of a `Rel` row are none.
#[test]
fn a_row_of_lengths_ends_by_its_value() {
    let ends = |kind: &str, x: (&str, Option<&str>), y: (&str, Option<&str>)| ends_by_value(&row(kind, &[("X", x.0, x.1), ("Y", y.0, y.1)]));
    assert!(ends("LineTo", ("2", None), ("0", None)));
    assert!(ends("LineTo", ("0", None), ("1", Some("Height-0.5"))));
    assert!(ends("ArcTo", ("1.5", None), ("1", Some("Height*1"))));
    assert!(!ends("MoveTo", ("0", None), ("0", None)));
    assert!(!ends("LineTo", ("2", Some("Width")), ("0.5", Some("Height*0.5"))));
    assert!(!ends("LineTo", ("2", Some("Geometry1.X1")), ("0.5", Some("MIN(Width,Height)"))));
    assert!(!ends("RelLineTo", ("1", None), ("0.5", None)));
    assert!(!ends_by_value(&row("LineTo", &[])));
}

/// A shape shows no row with no section, with an empty one, and with one whose every row is deleted; one row shown in any section is enough to show one.
#[test]
fn a_shape_shows_no_row_when_each_section_shown_is_empty() {
    let of = |sections: Vec<Arc<Section>>| no_point(&Sheet { sections, ..Sheet::default() });
    let empty = || section(0, &[], Vec::new());
    let mut gone = (*row("RelMoveTo", &[])).clone();
    gone.del = true;
    assert!(of(vec![]));
    assert!(of(vec![empty()]));
    assert!(of(vec![empty(), section(1, &[], Vec::new())]));
    assert!(of(vec![section(0, &[], vec![Arc::new(gone)])]));
    assert!(!of(vec![section(0, &[], vec![row("RelMoveTo", &[])])]));
    assert!(!of(vec![empty(), section(1, &[], vec![row("RelMoveTo", &[])])]));
}

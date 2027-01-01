use diacraft_doc::{Cell, CellName, Row, Value};

use super::*;
use crate::Limits;

const POLYLINE: &str = r#"polyline svg:viewBox="0 0 10 10" draw:points="0,0 10,10""#;
const POLYGON: &str = r#"polygon svg:viewBox="0 0 10 10" draw:points="0,0 10,0 5,10""#;
const PATH: &str = r#"path svg:viewBox="0 0 10 10" svg:d="M 0 0 L 10 10""#;
const LONGER: &str = r#"polyline svg:viewBox="0 0 10 10" draw:points="0,0 4,7 10,10""#;

/// The one shape of a flat drawing that holds `element` in a frame of 2 by 2 cm.
fn read(element: &str) -> Arc<Shape> {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:body><office:drawing>"#,
            r#"<draw:page draw:name="Page1"><draw:{} svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/></draw:page>"#,
            r#"</office:drawing></office:body></office:document>"#
        ),
        element
    );
    let doc = crate::read(file.as_bytes(), &Limits::default()).unwrap().0;
    Arc::clone(doc.pages.get(0).unwrap().shapes.get(0).unwrap())
}

/// The sheet of `shape` with a row of the kind `kind` that goes to `(x, y)`, shares of its frame, before its last row.
fn with_a_row(shape: &Shape, kind: &str, (x, y): (f64, f64)) -> Sheet {
    let mut sheet = Sheet::clone(&shape.sheet);
    let at = sheet.sections.iter().position(|section| section.name.as_str() == "Geometry").unwrap();
    let mut section = (*sheet.sections[at]).clone();
    let mut rows: Vec<Arc<Row>> = section.rows.iter().cloned().collect();
    let mut row = Row { row_type: Some(kind.into()), ..Row::default() };
    for (name, share) in [("X", x), ("Y", y)] {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_number(share).unwrap()));
    }
    rows.insert(rows.len() - 1, Arc::new(row));
    section.rows = rows.into_iter().collect();
    sheet.sections[at] = Arc::new(section);
    sheet
}

/// A polyline and a path of two points are a line, and no figure that is made of one is.
#[test]
fn a_way_of_two_points_is_a_line_until_it_has_a_point_or_a_curve_more() {
    for element in [POLYLINE, PATH] {
        let shape = read(element);
        assert!(is_one_way(&shape.sheet) && is_of_points(&shape), "{element}: as it was read");
        for kind in ["RelLineTo", "ArcTo"] {
            assert!(!is_one_way(&with_a_row(&shape, kind, (0.5, 0.3))), "{element}: {kind}");
        }
        let mut deleted = with_a_row(&shape, "RelLineTo", (0.5, 0.3));
        let at = deleted.sections.iter().position(|section| section.name.as_str() == "Geometry").unwrap();
        Arc::make_mut(Arc::make_mut(&mut deleted.sections[at]).rows.get_mut(1).unwrap()).del = true;
        assert!(is_one_way(&deleted), "{element}: a row that is deleted draws nothing");
        deleted.sections.push(Arc::clone(&deleted.sections[at]));
        assert!(!is_one_way(&deleted), "{element}: a second outline");
    }
}

/// The points of a polygon and of a longer polyline say what they can of an edit, and the outline of a rectangle is another matter.
#[test]
fn a_figure_of_more_points_and_an_element_with_none_are_left_to_their_edit() {
    for element in [POLYGON, LONGER] {
        assert!(!is_one_way(&read(element).sheet), "{element}");
    }
    assert!(is_of_points(&read(LONGER)));
    for element in [POLYGON, "rect"] {
        assert!(!is_of_points(&read(element)), "{element}");
    }
}

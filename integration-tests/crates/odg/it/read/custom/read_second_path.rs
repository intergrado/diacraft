//! Item 1: the second path of an outline that came from DrawingML, and a view box of no size. Every outline is composed for the test.

use diacraft_doc::{Cell, CellAddr, Document, RowKey, SectionKey};

use crate::support::drawing::{Drawing, cell_at, formula, num, only, row_type, rows};

/// A square, and a smaller one inside it, each a set.
const TWO: &str = "M 0 0 L 100 0 100 100 0 100 Z N M 20 20 L 80 20 80 80 20 80 Z N";

/// A custom shape of 4 cm by 4 cm whose geometry has these attributes.
fn shape_of(attributes: &str) -> Drawing {
    Drawing::a4().page(&format!(r#"<draw:custom-shape svg:width="4cm" svg:height="4cm"><draw:enhanced-geometry {attributes}/></draw:custom-shape>"#))
}

/// How many sections the outline has.
fn sections(doc: &Document) -> usize {
    (0..).map_while(|ix| only(doc).sheet.section(&SectionKey::new("Geometry", Some(ix)))).count()
}

#[test]
fn v217_the_second_path_is_read_and_the_first_where_it_does_not_read() {
    let first = "M 0 0 L 100 0 100 100 0 100 Z N";
    let both = |second: &str, uri: &str| {
        let (doc, report) = shape_of(&format!(
            r#"xmlns:o="{uri}" svg:viewBox="0 0 100 100" draw:type="non-primitive" draw:enhanced-path="{first}" o:enhanced-path="{second}""#
        ))
        .read();
        (sections(&doc), report.warnings.len())
    };
    let theirs = "http://openoffice.org/2010/draw";
    assert_eq!(both(TWO, theirs), (2, 0));
    assert_eq!(both("M 0 0 L 100", theirs), (1, 0), "a second path that breaks the syntax");
    assert_eq!(both("", theirs), (1, 0));
    assert_eq!(both(TWO, "urn:example:extension:of:somebody:else"), (1, 0), "another extension's");
    // Alone it is read, too.
    let (doc, _) =
        shape_of(&format!(r#"xmlns:drawooo="{theirs}" svg:viewBox="0 0 100 100" draw:type="non-primitive" drawooo:enhanced-path="{TWO}""#)).read();
    assert_eq!(sections(&doc), 2);
}

#[test]
fn v218_a_view_box_of_no_size_is_the_frame_in_hundredths_of_a_millimetre() {
    let path = r#"draw:enhanced-path="M 0 0 L 1000 0 1000 500 0 500 Z N""#;
    let of = |ty: &str, view: &str| {
        Drawing::a4()
            .page(&format!(
                r#"<draw:custom-shape svg:width="3cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="{view}" draw:type="{ty}" {path}/></draw:custom-shape>"#
            ))
            .read()
            .0
    };
    let corners = |doc: &Document| -> Vec<(f64, f64)> {
        let section = only(doc).sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap().clone();
        section.rows.iter().map(|row| (num(row.cells.get("X")), num(row.cells.get("Y")))).collect()
    };
    let near = |found: Vec<(f64, f64)>, wanted: &[(f64, f64)]| {
        assert_eq!(found.len(), wanted.len(), "{found:?}");
        for (a, b) in found.iter().zip(wanted) {
            assert!((a.0 - b.0 / 2.54).abs() < 1e-6 && (a.1 - b.1 / 2.54).abs() < 1e-6, "{found:?} is not {wanted:?} cm");
        }
    };
    let small = [(0.0, 2.0), (1.0, 2.0), (1.0, 1.5), (0.0, 1.5), (0.0, 2.0)];
    near(corners(&of("ooxml-non-primitive", "0 0 0 0")), &small);
    // One side of no size.
    near(corners(&of("ooxml-non-primitive", "0 0 2000 0")), &[(0.0, 2.0), (1.5, 2.0), (1.5, 1.5), (0.0, 1.5), (0.0, 2.0)]);
    // Any other type has no extent there and is its frame.
    let doc = of("non-primitive", "0 0 0 0");
    assert_eq!((rows(only(&doc), 0), row_type(only(&doc), 0, 1).as_deref()), (5, Some("RelMoveTo")));
}

/// A side of the view box that is the frame's and the size of the frame are one number, which a resize leaves as it is (`logwidth` reads as `width` does there). A side with a size of its own is
/// another number than the frame's, which follows the frame.
#[test]
fn the_size_of_the_frame_is_the_side_of_a_view_box_that_has_none() {
    let of = |ty: &str, view: &str| {
        let equations = r#"<draw:equation draw:name="a" draw:formula="logwidth/2"/><draw:equation draw:name="b" draw:formula="1000/logheight"/>"#;
        Drawing::a4()
            .page(&format!(
                r#"<draw:custom-shape svg:width="2.54cm" svg:height="5.08cm"><draw:enhanced-geometry svg:viewBox="{view}" draw:type="{ty}" draw:enhanced-path="M 0 0 L logwidth ?a 0 ?b Z N">{equations}<draw:handle draw:handle-position="logwidth logheight"/></draw:enhanced-geometry></draw:custom-shape>"#
            ))
            .read()
            .0
    };
    let equation = |doc: &Document, name: &str| -> Option<Cell> {
        cell_at(&only(doc).sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value")).cloned()
    };
    let is_editable = |doc: &Document| only(doc).sheet.sections.iter().any(|section| section.name.as_str() == "Control");
    let (width, height) = ("Width/(1 in)*2540/2", "1000/(Height/(1 in)*2540)");
    for (ty, view, first, second, editable) in [
        ("ooxml-can", "0 0 0 0", "2540/2", "1000/5080", true),
        ("ooxml-can", "7 7 0 0", "2540/2", "1000/5080", true),
        ("ooxml-can", "0 0 700 0", width, "1000/5080", false),
        ("ooxml-can", "0 0 0 700", "2540/2", height, false),
        ("ooxml-can", "0 0 700 700", width, height, false),
        ("can", "0 0 700 700", width, height, false),
    ] {
        let doc = of(ty, view);
        let (a, b) = (equation(&doc, "ODFEq0"), equation(&doc, "ODFEq1"));
        assert_eq!((formula(a.as_ref()), formula(b.as_ref())), (Some(first), Some(second)), "{ty}, {view}");
        assert!((num(a.as_ref()) - 1270.0).abs() < 1e-6 && (num(b.as_ref()) - 1000.0 / 5080.0).abs() < 1e-9, "{ty}, {view}");
        assert_eq!(is_editable(&doc), editable, "a handle at a place of the box: {ty}, {view}");
    }
}

/// A command stands against the number before it as it stands against its first place: the outline is the one of the same path with blanks.
#[test]
fn a_command_against_a_number_begins_a_new_part_of_the_path() {
    let of = |path: &str| {
        let (doc, report) =
            shape_of(&format!(r#"svg:viewBox="0 0 100 100" draw:type="non-primitive" draw:modifiers="60" draw:enhanced-path="{path}""#)).read();
        (only(&doc).sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap().clone(), sections(&doc), report.warnings.len())
    };
    let wide = of("M 0 0 L 100 0 L 100 60.5 L 0 $0 L 0 1e1 Z N");
    assert_eq!((wide.1, wide.2), (1, 0));
    assert_eq!(of("M0 0L100 0L100 60.5L0 $0L0 1e1ZN"), wide);
    // A capital letter against a name is of the name, so this is no path and the shape is its frame.
    assert_eq!(of("M0 0L100 0L100 ?aL0 100ZN").2, 1);
}

//! **A straight line of a drawing of another program stays straight however the drawing came to the session that glues it**: straight from the `.fodg`, by way of a `.vsdx` file or by way
//! of a `.diacraft` file, saved as a new `.odg`. Another program routes a connector of no `draw:type` in right angles, so the file says `line`.

use diacraft_engine::Session;
use serde_json::json;

use super::{PLACE, deep, element_of, ends, ends_of, every, glue, glued_to, line, near, page_of};
use crate::io::formats::odgfile::odg_connector_glue::attr;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, rect, without_ours};

/// How the drawing came to the session that glues its line.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// Opened from the `.fodg` file itself.
    Flat,
    /// Saved as `.vsdx` and opened again.
    Vsdx,
    /// Saved as `.diacraft` and opened again.
    Native,
}

/// A name, the cells set on the line, and the `draw:type` that the line is then written with.
type Case = (&'static str, &'static [(&'static str, &'static str)], Option<&'static str>);

impl Way {
    /// A session that holds `drawing` as it came this way.
    fn session(self, dir: &Dir, drawing: &Drawing) -> Session {
        let mut s = open_bytes_in(dir, "in.fodg", &drawing.flat_bytes());
        let between = match self {
            Way::Flat => return s,
            Way::Vsdx => dir.path("between.vsdx"),
            Way::Native => dir.path("between.diacraft"),
        };
        run(&mut s, "file.save_as", json!({ "path": between }));
        opened(&between)
    }
}

/// A line of the style of the builder from [`PLACE`], with no arrowhead, holding `inside`.
fn plain_line(inside: &str) -> String {
    format!(r#"<draw:line draw:style-name="gr1" draw:layer="layout" draw:name="l" {}>{inside}</draw:line>"#, ends(PLACE))
}

/// How many rows the outline of the line `l` has: two for a straight line, more for a route round a corner.
fn rows_of_the_line(s: &Session) -> usize {
    let d = s.document().unwrap();
    let (id, page) = deep(d, "l");
    let page = d.pages.iter().find(|p| p.id == page).unwrap();
    let shapes = every(&mut page.shapes.iter().map(|shape| &**shape));
    let shape = shapes.iter().find(|shape| shape.id == id).unwrap();
    let outlines = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry");
    outlines.flat_map(|section| section.rows.iter()).filter(|row| !row.del).count()
}

/// The line of `s`, saved as the new file `a.odg`, is a connector of the type `line` and is straight when it is opened again: as DiaCraft reads it, and as a program does that knows nothing of
/// DiaCraft's data.
#[track_caller]
fn assert_straight(dir: &Dir, s: &mut Session, what: &str) {
    assert_eq!(rows_of_the_line(s), 2, "{what}: the premise");
    let (want, at) = (glued_to(s.document().unwrap(), "l"), ends_of(s, "l"));
    run(s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let (tag, start, _) = element_of(&content, "l");
    assert_eq!((tag, attr(start, "draw:type").as_deref()), ("draw:connector", Some("line")), "{what}: {start}");
    let again = opened(&dir.path("a.odg"));
    let other_dir = Dir::new();
    let other = open_bytes_in(&other_dir, "plain.odg", &without_ours(&bytes));
    for (program, read, within) in [("DiaCraft", &again, 1e-6), ("another program", &other, 1.5e-3)] {
        assert_eq!(rows_of_the_line(read), 2, "{what}: bent for {program}");
        for (now, was) in ends_of(read, "l").into_iter().zip(at) {
            near(&format!("{what}: an end for {program}"), now, was, within).unwrap();
        }
    }
    assert_eq!(glued_to(again.document().unwrap(), "l"), want, "{what}");
}

/// The `draw:type` of the one connector of `s`, saved as a new `.odg`.
fn type_of_the_connector(dir: &Dir, s: &mut Session) -> Option<String> {
    run(s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches("<draw:connector ").count(), 1, "{content}");
    let at = content.find("<draw:connector ").unwrap();
    attr(&content[at..at + content[at..].find('>').unwrap()], "draw:type")
}

/// The steps the fault was found with: a drawing of another program by way of `.vsdx`, both ends of its line on the whole of two shapes.
#[test]
fn a_line_by_way_of_a_vsdx_file_is_straight_after_both_ends_are_glued() {
    let dir = Dir::new();
    let shapes = format!(
        "{}{}{}",
        rect("A", (2.0, 2.0, 3.0, 2.0), ""),
        rect("B", (10.0, 8.0, 3.0, 2.0), ""),
        r#"<draw:line draw:name="l" svg:x1="5cm" svg:y1="3cm" svg:x2="10cm" svg:y2="9cm"/>"#
    );
    let mut s = Way::Vsdx.session(&dir, &Drawing::new().page(&shapes));
    glue(&mut s, "begin", "A", None);
    glue(&mut s, "end", "B", None);
    assert_straight(&dir, &mut s, "the two boxes");
}

/// One end of the line on a shape or both, at a connection point or on the whole of it, however the drawing came.
#[test]
fn a_line_is_straight_however_the_drawing_came_and_whichever_end_is_glued() {
    for way in [Way::Flat, Way::Vsdx, Way::Native] {
        for (begin, end) in [(true, false), (false, true), (true, true)] {
            for point in [true, false] {
                let dir = Dir::new();
                let mut s = way.session(&dir, &page_of(&plain_line("")));
                if begin {
                    glue(&mut s, "begin", "B", point.then_some(0));
                }
                if end {
                    glue(&mut s, "end", "A", point.then_some(3));
                }
                assert_straight(&dir, &mut s, &format!("{way:?}, begin {begin}, end {end}, point {point}"));
            }
        }
    }
}

/// A line with an arrowhead and a line with words are glued as the plain one is.
#[test]
fn a_line_with_an_arrowhead_or_with_words_is_straight() {
    let arrow = line(&ends(PLACE), "");
    let words = plain_line("<text:p>seven</text:p>");
    for (what, way, element) in
        [("an arrowhead", Way::Vsdx, &arrow), ("words by way of vsdx", Way::Vsdx, &words), ("words of a flat drawing", Way::Flat, &words)]
    {
        let dir = Dir::new();
        let mut s = way.session(&dir, &page_of(element));
        glue(&mut s, "begin", "B", None);
        glue(&mut s, "end", "A", Some(3));
        assert_straight(&dir, &mut s, what);
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(element_of(&content, "l").2.contains("seven"), element.contains("seven"), "{what}: {content}");
    }
}

/// A connector that `connector.add` makes between two shapes is written with no type, its route level or not.
#[test]
fn a_connector_between_two_shapes_is_still_saved_with_no_type() {
    for (what, x, y) in [("level", 10.0, 4.0), ("not level", 10.0, 9.0)] {
        let dir = Dir::new();
        let shapes = format!("{}{}", rect("A", (2.0, 4.0, 3.0, 2.0), ""), rect("B", (x, y, 3.0, 2.0), ""));
        let mut s = Way::Flat.session(&dir, &Drawing::new().page(&shapes));
        let [from, to] = ["A", "B"].map(|name| deep(s.document().unwrap(), name).0);
        run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } }));
        assert_eq!(type_of_the_connector(&dir, &mut s), None, "{what}");
    }
}

/// A connector of a file with no path keeps the right angles that the file gives it, however the drawing came.
#[test]
fn a_connector_of_a_file_with_no_path_is_still_saved_with_no_type() {
    let connector = format!(r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="c" {}><text:p/></draw:connector>"#, ends(PLACE));
    for way in [Way::Flat, Way::Vsdx, Way::Native] {
        let dir = Dir::new();
        let mut s = way.session(&dir, &page_of(&connector));
        assert_eq!(type_of_the_connector(&dir, &mut s), None, "{way:?}");
    }
}

/// A route that is set on a line wins, and so does an `ObjType` that says it is a connector: the flag 2, which the flag 4 outranks.
#[test]
fn a_line_that_has_a_route_or_is_a_connector_is_written_as_that() {
    let cases: [Case; 4] = [
        ("right angles", &[("ShapeRouteStyle", "1")], None),
        ("curved", &[("ShapeRouteStyle", "1"), ("ConLineRouteExt", "2")], Some("curve")),
        ("routable", &[("ObjType", "2")], None),
        ("routable and neither", &[("ObjType", "6")], Some("line")),
    ];
    // (The `.fodg` itself is saved into, and a drawing by way of `.diacraft` is written from the model.)
    for way in [Way::Flat, Way::Native] {
        for (what, cells, want) in cases {
            let dir = Dir::new();
            let mut s = way.session(&dir, &page_of(&plain_line("")));
            let (id, page) = deep(s.document().unwrap(), "l");
            for (cell, formula) in cells {
                run(&mut s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": cell, "formula": formula }));
            }
            glue(&mut s, "end", "A", Some(3));
            assert_eq!(type_of_the_connector(&dir, &mut s).as_deref(), want, "{what}, {way:?}");
        }
    }
}

//! **What an `.odg` draws comes back from a VSDX file as the element it was.** A VSDX file has `NoFill` 1 on each open path with nothing to fill, since another program draws the arrowheads of a path only then. That cell
//! makes no other shape of a line, nor of a custom shape: saved as an `.odg` again, a `draw:line` is a `draw:line` and a custom shape has its type, its modifiers and its handles.

use diacraft_doc::{Document, Shape};
use diacraft_engine::check;
use serde_json::json;
use std::sync::Arc;

use super::odg_from_vsdx::{Trip, differences};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, content_of, without_ours};

/// A line with nothing said of a fill, one with a fill of its own, and none.
const FILLS: [&str; 3] = ["", r#" draw:fill="none""#, r##" draw:fill="solid" draw:fill-color="#ff0000""##];

/// What a comparison says of a custom shape whose path got the letter for no fill: the drawing holds the element as its first file had it.
const THE_LETTER: &str =
    "Page(0), shape 1 Some(\"a\"): kept-data: the shape's kept markup: attributes [], elements [] (or an element of the same name that differs)";

/// A line from (`x1`, `y1`) to (`x2`, `y2`), centimetres, with `inside` it.
fn line(name: &str, (x1, y1): (f64, f64), (x2, y2): (f64, f64), inside: &str) -> String {
    format!(
        r#"<draw:line draw:style-name="k" draw:name="{name}" xml:id="{name}" draw:id="{name}" svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm">{inside}</draw:line>"#
    )
}

fn custom(name: &str, geometry: &str) -> String {
    format!(
        r#"<draw:custom-shape draw:style-name="k" draw:name="{name}" svg:x="2cm" svg:y="3cm" svg:width="6cm" svg:height="4cm"><draw:enhanced-geometry {geometry}</draw:enhanced-geometry></draw:custom-shape>"#
    )
}

/// The drawing with `shapes` in the style `k`, a blue line with `fill`.
fn drawing(shapes: &str, fill: &str) -> Vec<u8> {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(&format!(
        r##"<style:style style:name="k" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#0000ff"{fill}/></style:style>"##
    ));
    drawing.page(shapes).bytes()
}

/// The drawing of the `.odg` `bytes` as the VSDX file that DiaCraft saves of it.
fn as_vsdx(bytes: &[u8]) -> Vec<u8> {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.odg", bytes));
    run(&mut s, "file.save_as", json!({ "path": dir.path("between.vsdx") }));
    dir.read("between.vsdx")
}

/// The names of the drawn elements of the content `xml`, in order: of `draw:line` it is `line`.
fn elements(xml: &str) -> Vec<&str> {
    let page = &xml[xml.find("<draw:page ").unwrap()..];
    let names = page.match_indices("<draw:").map(|(at, tag)| &page[at + tag.len()..]).map(|rest| &rest[..rest.find([' ', '>', '/']).unwrap()]);
    names.filter(|name| !["page", "glue-point", "handle", "enhanced-geometry"].contains(name)).collect()
}

/// The first element `tag` of `xml` with its attributes.
fn tag<'x>(xml: &'x str, tag: &str) -> &'x str {
    let from = xml.find(&format!("<{tag}")).unwrap_or_else(|| panic!("no {tag}: {xml}"));
    &xml[from..from + xml[from..].find('>').unwrap()]
}

/// The connection points of every shape of the page and of the groups on it: the place and the direction of each.
fn points(doc: &Document) -> Vec<Vec<[f64; 4]>> {
    fn of(shape: &Arc<Shape>, found: &mut Vec<Vec<[f64; 4]>>) {
        let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Connection").flat_map(|section| section.rows.iter());
        let number = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
        found.push(rows.map(|row| ["X", "Y", "DirX", "DirY"].map(|cell| number(row, cell))).collect());
        shape.children.iter().for_each(|member| of(member, found));
    }
    let mut found = Vec::new();
    doc.pages.get(0).unwrap().shapes.iter().for_each(|shape| of(shape, &mut found));
    found
}

/// Whether the two lists hold the same points, within a millionth.
fn alike(one: &[Vec<[f64; 4]>], other: &[Vec<[f64; 4]>]) -> bool {
    let near = |(a, b): (&[f64; 4], &[f64; 4])| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-6);
    one.len() == other.len() && one.iter().zip(other).all(|(one, other)| one.len() == other.len() && one.iter().zip(other).all(near))
}

/// The drawing of `bytes` through a VSDX file, whole, with the elements it had, and saved again.
#[track_caller]
fn comes_back(what: &str, bytes: &[u8]) -> Trip {
    comes_back_but_for(what, bytes, &[])
}

/// The same where the kept markup of the drawing differs from that of the file in `gone`.
#[track_caller]
fn comes_back_but_for(what: &str, bytes: &[u8], gone: &[&str]) -> Trip {
    let trip = Trip::try_of(&as_vsdx(bytes)).unwrap_or_else(|words| panic!("{what}: {words}"));
    let content = content_of(&trip.bytes());
    assert_eq!(elements(&content), elements(&content_of(bytes)), "{what}: {content}");
    assert_eq!(trip.classes(), Vec::<String>::new(), "{what}: {}", trip.said["checked"]);
    assert_eq!(differences(&trip.before, &trip.after()), gone, "{what}");
    trip.saves_again();
    assert!(alike(&points(&trip.after()), &points(&trip.before)), "{what}: {:?} and {:?}", points(&trip.after()), points(&trip.before));
    trip
}

/// A line at any slope, with words, with a point of its own, drawn backwards, turned, and in groups.
#[test]
fn a_line_is_a_line_again() {
    let own_point = r#"<draw:glue-point draw:id="4" svg:x="2cm" svg:y="1cm" draw:escape-direction="up"/>"#;
    let turned = r#"<draw:line draw:style-name="k" draw:name="a" svg:x1="0cm" svg:y1="0cm" svg:x2="5cm" svg:y2="0cm" draw:transform="rotate (0.5) translate (3cm 8cm)"/>"#;
    let lines = [
        ("level", line("a", (2.0, 3.0), (9.0, 3.0), "")),
        ("upright", line("a", (2.0, 3.0), (2.0, 9.0), "")),
        ("sloped", line("a", (2.0, 3.0), (9.0, 5.0), "")),
        ("backwards", line("a", (9.0, 5.0), (2.0, 3.0), "")),
        ("with words", line("a", (2.0, 3.0), (9.0, 5.0), "<text:p>word</text:p>")),
        ("with a point of its own", line("a", (2.0, 3.0), (9.0, 5.0), own_point)),
        ("turned", turned.to_owned()),
        ("in a group", format!("<draw:g>{}{}</draw:g>", line("a", (2.0, 3.0), (9.0, 5.0), ""), line("b", (2.0, 9.0), (9.0, 7.0), ""))),
        (
            "in a group in a group",
            format!(
                "<draw:g><draw:g>{}{}</draw:g>{}</draw:g>",
                line("a", (2.0, 3.0), (9.0, 5.0), ""),
                line("b", (2.0, 9.0), (9.0, 7.0), ""),
                line("c", (9.0, 3.0), (2.0, 7.0), "")
            ),
        ),
    ];
    for (what, shapes) in lines {
        for fill in FILLS {
            comes_back(&format!("{what},{fill}"), &drawing(&shapes, fill));
        }
    }
}

/// A connector stays glued to the point of a sloped line that it was glued to.
#[test]
fn a_connector_stays_glued_to_a_sloped_line() {
    let connector = r#"<draw:connector draw:style-name="k" draw:name="c" draw:type="line" svg:x1="5.5cm" svg:y1="4cm" svg:x2="12cm" svg:y2="10cm" draw:start-shape="a" draw:start-glue-point="0" svg:d="M5500 4000l6500 6000" svg:viewBox="0 0 6501 6001"/>"#;
    let trip = comes_back("glued", &drawing(&format!("{}{connector}", line("a", (2.0, 3.0), (9.0, 5.0), "")), ""));
    let content = content_of(&trip.bytes());
    let glued = tag(&content, "draw:connector");
    assert!(glued.contains(r#"draw:start-shape="#) && glued.contains(r#"draw:start-glue-point="0""#), "{glued}");
}

/// **A custom shape of an open path has the type, the modifiers and the handle that its file gave it**, and its path says that it has no fill, as the VSDX file did.
#[test]
fn a_custom_shape_of_an_open_path_has_its_type_and_its_handle_again() {
    let handle = r#"><draw:handle draw:handle-position="0 $0" draw:handle-range-y-minimum="0" draw:handle-range-y-maximum="21600"/>"#;
    let straight = r#"svg:viewBox="0 0 21600 21600" draw:type="mso-spt100" draw:modifiers="5400" draw:enhanced-path="M 0 $0 L 21600 $0 N""#;
    let bent = r#"svg:viewBox="0 0 21600 21600" draw:type="mso-spt100" draw:modifiers="5400" draw:enhanced-path="M 0 $0 L 10800 21600 21600 $0 N""#;
    for (what, geometry, fill) in
        [("straight", straight, FILLS[0]), ("straight", straight, FILLS[2]), ("straight", straight, FILLS[1]), ("bent", bent, FILLS[1])]
    {
        let trip = comes_back_but_for(what, &drawing(&custom("a", &format!("{geometry}{handle}")), fill), &[THE_LETTER]);
        let content = content_of(&trip.bytes());
        let element = tag(&content, "draw:enhanced-geometry");
        for said in [r#"draw:type="mso-spt100""#, r#"draw:modifiers="5400""#, r#" F N""#] {
            assert!(element.contains(said), "{what},{fill}, {said}: {element}");
        }
        assert!(tag(&content, "draw:handle").contains(r#"draw:handle-position="0 $0""#), "{what},{fill}: {content}");
    }
}

/// Of a custom shape with two paths only the open one gets the letter: the closed one is as it was.
#[test]
fn only_the_path_with_no_fill_says_so() {
    let two = r#"svg:viewBox="0 0 100 100" draw:type="mso-spt100" draw:enhanced-path="M 0 0 L 50 0 50 50 0 50 Z N M 0 100 L 50 60 100 100 N">"#;
    let trip = comes_back_but_for("a closed path and an open one", &drawing(&custom("a", two), FILLS[1]), &[THE_LETTER]);
    let content = content_of(&trip.bytes());
    let element = tag(&content, "draw:enhanced-geometry");
    assert!(element.contains(r#"draw:enhanced-path="M 0 0 L 50 0 50 50 0 50 Z N M 0 100 L 50 60 100 100 F N""#), "{element}");
    assert!(element.contains(r#"draw:type="mso-spt100""#), "{element}");
}

/// The path that a person changed is written from its rows, as it is without a VSDX file between.
#[test]
fn a_custom_shape_whose_path_was_changed_is_written_as_it_is_now() {
    let bent = r#"svg:viewBox="0 0 21600 21600" draw:type="mso-spt100" draw:modifiers="5400" draw:enhanced-path="M 0 $0 L 10800 21600 21600 $0 N">"#;
    let dir = Dir::new();
    let mut s = opened(&dir.write("between.vsdx", &as_vsdx(&drawing(&custom("a", bent), FILLS[1]))));
    run(&mut s, "sheet.set_cell", json!({ "page": 0, "id": 1, "cell": "Geometry1.Y2", "formula": "Height*0.5" }));
    let path = dir.path("saved.odg");
    let said = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    assert_eq!(check::explain_odg(s.document().unwrap(), opened(&path).document().unwrap()), Vec::<String>::new());
    let content = content_of(&dir.read("saved.odg"));
    let element = tag(&content, "draw:enhanced-geometry");
    assert!(element.contains(r#"draw:type="non-primitive""#) && element.contains("L 10800 10800"), "{element}");
}

/// The other open outlines were never taken for another shape, and are not now: a polyline, a path, an arc, an ellipse's arc, a connector of each type and one with no path.
#[test]
fn the_other_open_outlines_are_what_they_were() {
    let at = r#"draw:style-name="k" draw:name="a" svg:x="2cm" svg:y="3cm" svg:width="6cm" svg:height="4cm""#;
    let ends = r#"draw:style-name="k" draw:name="a" svg:x1="2cm" svg:y1="3cm" svg:x2="9cm" svg:y2="8cm""#;
    let route = r#"svg:d="M2000 3000h3500v5000h3500" svg:viewBox="0 0 7001 5001""#;
    let shapes = [
        ("a polyline", format!(r#"<draw:polyline {at} svg:viewBox="0 0 6000 4000" draw:points="0,0 3000,4000 6000,0"/>"#)),
        ("a straight polyline", format!(r#"<draw:polyline {at} svg:viewBox="0 0 6000 4000" draw:points="0,0 6000,4000"/>"#)),
        ("a curve", format!(r#"<draw:path {at} svg:viewBox="0 0 6000 4000" svg:d="M0 0c2000 0 4000 4000 6000 4000"/>"#)),
        ("a path of two parts", format!(r#"<draw:path {at} svg:viewBox="0 0 6000 4000" svg:d="M0 0l6000 1000M0 4000l6000-1000"/>"#)),
        ("an arc", format!(r#"<draw:ellipse {at} draw:kind="arc" draw:start-angle="20" draw:end-angle="200"/>"#)),
        ("a cut", format!(r#"<draw:ellipse {at} draw:kind="cut" draw:start-angle="20" draw:end-angle="200"/>"#)),
        ("a standard connector", format!(r#"<draw:connector {ends} {route}/>"#)),
        ("a line connector", format!(r#"<draw:connector {ends} draw:type="line" svg:d="M2000 3000l7000 5000" svg:viewBox="0 0 7001 5001"/>"#)),
        (
            "a curved connector",
            format!(r#"<draw:connector {ends} draw:type="curve" svg:d="M2000 3000c5250 0 1750 5000 7000 5000" svg:viewBox="0 0 7001 5001"/>"#),
        ),
        ("a connector with no path", format!(r#"<draw:connector {ends} draw:type="line"/>"#)),
        (
            "a path that says no fill",
            custom("a", r#"svg:viewBox="0 0 100 100" draw:type="mso-spt85" draw:enhanced-path="M 100 0 L 0 50 100 100 F N">"#),
        ),
    ];
    for (what, shape) in shapes {
        for fill in FILLS {
            comes_back(&format!("{what},{fill}"), &drawing(&shape, fill));
        }
    }
}

/// A line whose end was drawn off its frame is written as the polyline it draws. Its four points keep their directions: they face as those of the line did, and not into the box of the polyline.
#[test]
fn a_line_written_as_a_polyline_keeps_the_directions_of_its_points() {
    let between = as_vsdx(&drawing(&line("a", (2.0, 3.0), (10.0, 5.0), ""), ""));
    for off in ["0.5 in", "-0.75 in"] {
        let dir = Dir::new();
        let mut s = opened(&dir.write("between.vsdx", &between));
        run(&mut s, "sheet.set_cell", json!({ "page": 0, "id": 1, "cell": "Geometry1.Y2", "formula": off }));
        let directions = |doc: &Document| -> Vec<[f64; 2]> { points(doc).concat().iter().map(|[_, _, x, y]| [*x, *y]).collect() };
        let before = directions(s.document().unwrap());
        assert_eq!(before, [[0.0, 1.0], [-1.0, 0.0], [0.0, -1.0], [1.0, 0.0]], "{off}: the premise");
        let path = dir.path("saved.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        assert_eq!(elements(&content_of(&dir.read("saved.odg"))), ["polyline"], "{off}");
        assert_eq!(directions(opened(&path).document().unwrap()), before, "{off}");
    }
}

/// A program that knows nothing of DiaCraft's data reads the line, sloped as it was.
#[test]
fn another_program_reads_the_line() {
    let trip = comes_back("sloped", &drawing(&line("a", (2.0, 3.0), (9.0, 5.0), ""), ""));
    let bare = without_ours(&trip.bytes());
    let content = content_of(&bare);
    let element = tag(&content, "draw:line");
    for (name, want) in [("svg:x1", 2.0), ("svg:y1", 3.0), ("svg:x2", 9.0), ("svg:y2", 5.0)] {
        let from = element.find(&format!(r#"{name}=""#)).unwrap() + name.len() + 2;
        let text = &element[from..from + element[from..].find('"').unwrap()];
        let split = text.find(|c: char| c.is_ascii_alphabetic()).unwrap();
        let by = if &text[split..] == "in" { 2.54 } else { 1.0 };
        assert!((text[..split].parse::<f64>().unwrap() * by - want).abs() < 1.0e-3, "{name}: {element}");
    }
}

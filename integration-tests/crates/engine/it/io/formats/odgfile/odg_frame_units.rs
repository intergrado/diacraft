//! **A shape that came from DrawingML is stretched with its frame, and the file opened again draws what the session drew** (item 1; in
//! `docs/commands/file.md`). Its view box has a side of no size, so one unit of its outline is a hundredth of a millimetre of the frame, and its equations name the size of the frame, `logwidth` and
//! `logheight`. A resize gives the box the size that the frame had, and both words then mean the side of the box.
//!
//! Every outline is composed for the test, in a frame of 3 cm by 2 cm.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save_loose};
use crate::io::formats::odgfile::odg_page_drawn::drawn_again;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, open_drawing, rect};

/// An ellipse of four arcs, whose places along the way are long formulas.
const ELLIPSE: Outline = Outline {
    what: "an ellipse of arcs",
    is_of_the_frame: true,
    element: r#"<draw:enhanced-geometry svg:viewBox="0 0 0 0" draw:type="ooxml-ellipse" draw:enhanced-path="M 0 ?m G ?h ?m 180 90 G ?h ?m 270 90 G ?h ?m 0 90 G ?h ?m 90 90 Z N"><draw:equation draw:name="h" draw:formula="logwidth/2"/><draw:equation draw:name="m" draw:formula="logheight/2"/></draw:enhanced-geometry>"#,
};

const OUTLINES: [Outline; 9] = [
    ELLIPSE,
    Outline {
        what: "a rectangle with round corners",
        is_of_the_frame: true,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 0 0" draw:type="ooxml-roundRect" draw:modifiers="20000" draw:enhanced-path="M 0 ?r G ?r ?r 180 90 L ?x 0 G ?r ?r 270 90 L logwidth ?y G ?r ?r 0 90 L ?r logheight G ?r ?r 90 90 Z N"><draw:equation draw:name="r" draw:formula="min(logwidth,logheight)*$0/100000"/><draw:equation draw:name="x" draw:formula="logwidth-?r"/><draw:equation draw:name="y" draw:formula="logheight-?r"/></draw:enhanced-geometry>"#,
    },
    Outline {
        what: "a part of the frame",
        is_of_the_frame: true,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L 1000 0 1000 500 0 500 Z N M 0 0 L 2000 1000 N"/>"#,
    },
    Outline {
        what: "words, glue points and a handle",
        is_of_the_frame: true,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 0 0" draw:type="ooxml-homePlate" draw:modifiers="700" draw:text-areas="0 ?q logwidth ?w" draw:glue-points="?p 0 logwidth ?q" draw:enhanced-path="M 0 0 L ?p 0 logwidth ?q ?p logheight 0 logheight Z N"><draw:equation draw:name="p" draw:formula="logwidth-$0"/><draw:equation draw:name="q" draw:formula="logheight/2"/><draw:equation draw:name="w" draw:formula="logheight"/><draw:handle draw:handle-position="logwidth $0"/></draw:enhanced-geometry>"#,
    },
    Outline {
        what: "commands against their numbers",
        is_of_the_frame: true,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" draw:enhanced-path="M0 0Llogwidth 0 logwidth 500.5L0 logheight 0 0ZN"/>"#,
    },
    Outline {
        what: "a second path",
        is_of_the_frame: true,
        element: r#"<draw:enhanced-geometry xmlns:drawooo="http://openoffice.org/2010/draw" svg:viewBox="0 0 0 0" draw:type="ooxml-triangle" draw:enhanced-path="M 0 0 N" drawooo:enhanced-path="M ?logwidth 0 L logwidth logheight 0 logheight Z N"><draw:equation draw:name="logwidth" draw:formula="logwidth/2"/></draw:enhanced-geometry>"#,
    },
    Outline {
        what: "one side of the frame",
        is_of_the_frame: false,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 1500 0" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L width 0 ?x logheight 0 ?y Z N"><draw:equation draw:name="x" draw:formula="logwidth/3"/><draw:equation draw:name="y" draw:formula="logheight/4"/></draw:enhanced-geometry>"#,
    },
    Outline {
        what: "a box with a size",
        is_of_the_frame: false,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 3000 2000" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L 3000 0 ?x 2000 0 ?y Z N"><draw:equation draw:name="x" draw:formula="logwidth/3"/><draw:equation draw:name="y" draw:formula="logheight/4"/></draw:enhanced-geometry>"#,
    },
    Outline {
        what: "a type alone",
        is_of_the_frame: true,
        element: r#"<draw:enhanced-geometry svg:viewBox="0 0 0 0" draw:type="ooxml-roundRect" draw:modifiers="30000"/>"#,
    },
];

/// The geometry of one shape: what it is, whether both sides of its view box are the frame's, and its element.
struct Outline {
    what: &'static str,
    is_of_the_frame: bool,
    element: &'static str,
}

/// What a step of an edit is done to.
#[derive(Clone, Copy, Debug)]
enum Of {
    /// The shape that stands on the page itself.
    Shape,
    /// The group that holds the other one.
    Group,
    /// Both of them.
    Both,
    /// The rectangle that stands apart.
    Other,
    /// The drawing.
    Drawing,
}

type Step = (Of, &'static str, Value);

fn size(of: Of, width: f64, height: f64) -> Step {
    (of, "shape.size", json!({ "width": width, "height": height }))
}

/// The edits, each of one or more steps.
fn edits() -> Vec<(&'static str, Vec<Step>)> {
    let flip = |of, axis: &str| (of, "shape.flip", json!({ "axis": axis }));
    let turn = |of| (of, "shape.rotate", json!({ "by": 30.0 }));
    vec![
        ("wider", vec![(Of::Both, "shape.size", json!({ "width": 2.4 }))]),
        ("higher", vec![(Of::Both, "shape.size", json!({ "height": 2.0 }))]),
        ("smaller", vec![size(Of::Both, 0.6, 0.3)]),
        ("a flip after a resize", vec![size(Of::Both, 2.0, 1.0), flip(Of::Both, "horizontal")]),
        ("a flip before a resize", vec![flip(Of::Both, "vertical"), size(Of::Both, 2.0, 1.0)]),
        ("a turn before a resize", vec![turn(Of::Shape), turn(Of::Group), size(Of::Both, 2.0, 1.5)]),
        ("a save between two sizes", vec![size(Of::Both, 2.0, 1.0), (Of::Drawing, "file.save", json!({})), size(Of::Both, 1.0, 2.0)]),
        (
            "a copy of a resized shape",
            vec![size(Of::Shape, 2.0, 1.0), (Of::Shape, "edit.copy", json!({})), (Of::Drawing, "edit.paste", json!({ "x": 5.0, "y": 5.0 }))],
        ),
        (
            "a resize of a copy",
            vec![(Of::Group, "edit.copy", json!({})), (Of::Drawing, "edit.paste", json!({ "x": 5.0, "y": 5.0 })), size(Of::Group, 2.0, 1.0)],
        ),
        ("a move alone", vec![(Of::Both, "shape.move", json!({ "dx": 0.5, "dy": -0.5 }))]),
    ]
}

/// A page with the shape by itself and once more in a group with a rectangle, and a rectangle that stands apart.
fn drawing(outline: &Outline) -> Drawing {
    let shape = |name: &str, y: f64| {
        format!(
            r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="{name}" svg:x="3cm" svg:y="{y}cm" svg:width="3cm" svg:height="2cm"><text:p>Words</text:p>{}</draw:custom-shape>"#,
            outline.element
        )
    };
    let group = format!(r#"<draw:g draw:name="Group">{}{}</draw:g>"#, shape("Member", 12.0), rect("Other", (7.0, 12.0, 2.0, 1.0), ""));
    Drawing::new().page(&format!("{}{group}{}", shape("Alone", 3.0), rect("Apart", (12.0, 20.0, 2.0, 1.0), "")))
}

/// The first shape called `name` of the first page, at any depth.
pub(crate) fn named<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let page = &doc.pages.get(0).unwrap().shapes;
    let mut shapes = page.iter().flat_map(|shape| std::iter::once(&**shape).chain(shape.children.iter().map(|member| &**member)));
    shapes.find(|shape| shape.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

fn play(s: &mut Session, steps: &[Step]) {
    for (of, command, params) in steps {
        let id = |name: &str| named(s.document().unwrap(), name).id;
        let ids = match of {
            Of::Shape => vec![id("Alone")],
            Of::Group => vec![id("Group")],
            Of::Both => vec![id("Alone"), id("Group")],
            Of::Other => vec![id("Apart")],
            Of::Drawing => Vec::new(),
        };
        let mut params = params.clone();
        match (*command, ids.as_slice()) {
            (_, []) => {}
            // Words are put in one shape.
            ("shape.set_text", [id]) => params["id"] = json!(id),
            (_, ids) => params["ids"] = json!(ids),
        }
        run(s, command, params);
    }
}

/// The drawing is saved, and the file opened again draws the page that the session draws and is no edit.
#[track_caller]
pub(crate) fn assert_drawn_again(s: &mut Session, dir: &Dir, what: &str) {
    let mut again = drawn_again(s, dir, what);
    assert_saves_again_as_no_edit(dir, &mut again, "a.odg");
}

/// Where the points of the outline stand, as shares of the shape's width and height.
fn shares(shape: &Shape) -> Vec<(f64, f64)> {
    let number = |cell: Option<&diacraft_doc::Cell>| cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap();
    let (width, height) = (number(shape.sheet.cell("Width")), number(shape.sheet.cell("Height")));
    let sections = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry");
    let rows = sections.flat_map(|section| section.rows.iter()).filter(|row| row.cells.get("X").is_some());
    let is_a_share = |row: &diacraft_doc::Row| row.row_type.as_deref().is_some_and(|ty| ty.starts_with("Rel"));
    rows.map(|row| {
        let place = (number(row.cells.get("X")), number(row.cells.get("Y")));
        if is_a_share(row) { place } else { (place.0 / width, place.1 / height) }
    })
    .collect()
}

/// The file of the finding, in short: an ellipse of a group that is made wider fills its frame, in the session and in the file.
#[test]
fn an_ellipse_of_a_resized_group_fills_its_frame() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&ELLIPSE));
    let read = shares(named(s.document().unwrap(), "Member"));
    let around = [(0.0, 0.5), (0.5, 1.0), (1.0, 0.5), (0.5, 0.0), (0.0, 0.5)];
    let near = |found: &[(f64, f64)]| {
        assert!(found.len() == 5 && found.iter().zip(around).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6), "{found:?}");
    };
    near(&read);
    play(&mut s, &[(Of::Group, "shape.size", json!({ "width": 6.0 }))]);
    near(&shares(named(s.document().unwrap(), "Member")));
    save_loose(&mut s);
    let again = open_bytes_in(&dir, "again.odg", &dir.read("a.odg"));
    near(&shares(named(again.document().unwrap(), "Member")));
}

#[test]
fn a_resized_outline_is_drawn_the_same_when_the_file_is_opened_again() {
    for outline in &OUTLINES {
        for (edit, steps) in edits() {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(outline));
            play(&mut s, &steps);
            assert_drawn_again(&mut s, &dir, &format!("{}, {edit}", outline.what));
        }
    }
}

#[test]
fn a_resize_stretches_an_outline_that_counts_in_the_frame() {
    for outline in OUTLINES.iter().filter(|outline| outline.is_of_the_frame) {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(outline));
        let read = ["Alone", "Member"].map(|name| shares(named(s.document().unwrap(), name)));
        play(&mut s, &[size(Of::Both, 2.0, 2.0)]);
        for (name, read) in ["Alone", "Member"].into_iter().zip(&read) {
            let now = shares(named(s.document().unwrap(), name));
            let is_same = now.len() == read.len() && now.iter().zip(read).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
            assert!(is_same, "{}, {name}: {read:?}, resized {now:?}", outline.what);
        }
    }
}

/// An outline that is edited after a resize is written in the box that the resize gives the element.
#[test]
fn an_edited_point_of_a_resized_outline_stands_where_the_session_has_it() {
    for outline in OUTLINES.iter().filter(|outline| outline.what != "a type alone") {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(outline));
        play(&mut s, &[size(Of::Shape, 2.0, 1.0)]);
        let id = named(s.document().unwrap(), "Alone").id;
        run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Geometry1.X1", "formula": "Width*0.25" }));
        assert_drawn_again(&mut s, &dir, outline.what);
    }
}

/// The geometry elements of the file, one after the other.
fn elements(dir: &Dir) -> Vec<String> {
    let content = content_of(&dir.read("a.odg"));
    let ends = |element: &str| element.find("</draw:enhanced-geometry>").or_else(|| element.find("/>")).unwrap();
    let elements = content.split("<draw:enhanced-geometry ").skip(1);
    elements.map(|element| element[..ends(element)].to_owned()).filter(|element| element.contains("ooxml-")).collect()
}

/// Only a resize gives the box a size: after any other edit, and an edit of another shape, the element is the one of the file.
#[test]
fn an_edit_that_is_no_resize_leaves_the_geometry_as_it_is() {
    let others: [(&str, Step); 5] = [
        ("a move", (Of::Both, "shape.move", json!({ "dx": 0.5, "dy": 0.5 }))),
        ("a turn", (Of::Both, "shape.rotate", json!({ "by": 90.0 }))),
        ("words", (Of::Shape, "shape.set_text", json!({ "text": "Others" }))),
        ("a color", (Of::Both, "shape.format", json!({ "fill": "#cc0000" }))),
        ("a resize of the other shape", (Of::Other, "shape.size", json!({ "width": 1.5 }))),
    ];
    for outline in &OUTLINES {
        for (what, step) in &others {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(outline));
            let was = elements(&dir);
            assert_eq!(was.len(), 2);
            play(&mut s, std::slice::from_ref(step));
            assert_eq!(save_loose(&mut s)["edited"], true);
            assert_eq!(elements(&dir), was, "{}, {what}", outline.what);
        }
    }
}

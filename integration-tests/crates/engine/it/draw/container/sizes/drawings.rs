//! The drawings the tests of a container's size are made of, and what they compare: the size and the place of every shape of a page.

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::Dir;

/// A frame of draw.io's cloud libraries. One that holds no cell opens as a container, and one that holds some as a group.
const FRAME: &str = "outlineConnect=0;html=1;container=1;collapsible=0;recursiveResize=0;shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_vpc2;strokeColor=#8C4FFF;fillColor=none;verticalAlign=top;align=left;spacingLeft=30;";

const BOX: &str = "rounded=0;whiteSpace=wrap;html=1;";

/// The cells of [`frames`]: the label, the parent, whether it is a frame, and the box in hundredths of an inch, y down, from the parent's corner.
const CELLS: [(&str, &str, bool, [f64; 4]); 13] = [
    // A frame that a larger one with a shape in it has its middle over: all but the middle stands outside.
    ("small", "1", true, [300.0, 300.0, 190.0, 60.0]),
    ("large", "1", true, [230.0, 140.0, 330.0, 380.0]),
    ("in large", "large", false, [10.0, 10.0, 50.0, 50.0]),
    // A frame with a shape half outside.
    ("half", "1", true, [700.0, 100.0, 190.0, 60.0]),
    ("over the side", "1", false, [820.0, 110.0, 100.0, 40.0]),
    // A frame in a frame, with a shape that stands out of the inner one alone.
    ("outer", "1", true, [700.0, 300.0, 200.0, 100.0]),
    ("inner", "1", true, [760.0, 320.0, 80.0, 60.0]),
    ("tall", "1", false, [780.0, 310.0, 50.0, 80.0]),
    // A frame with a cell of its own that stands wholly outside.
    ("holder", "1", true, [100.0, 600.0, 190.0, 60.0]),
    ("held", "holder", false, [20.0, 120.0, 100.0, 60.0]),
    // An ordinary one, with a shape inside, nearer to its side than the margin of a container.
    ("ordinary", "1", true, [500.0, 600.0, 190.0, 160.0]),
    ("member", "1", false, [520.0, 650.0, 60.0, 40.0]),
    ("free", "1", false, [900.0, 650.0, 60.0, 40.0]),
];

/// The width and the height of a shape along its own sides, and the middle of it.
pub(super) type Frame = ([f64; 2], [f64; 2]);

/// A draw.io file of frames, each with what stands in it.
fn frames() -> Vec<u8> {
    let cells: String = CELLS
        .iter()
        .map(|(label, parent, is_frame, [x, y, w, h])| {
            let style = if *is_frame { FRAME } else { BOX };
            format!(
                "<mxCell id=\"{label}\" value=\"{label}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
            )
        })
        .collect();
    mxfile(&[plain_page("Page-1", &cells)]).into_bytes()
}

/// [`frames`] opened, and the folder the file is in.
pub(super) fn opened_frames() -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("frames.drawio", &frames());
    (opened(&path), dir)
}

pub(super) fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The shapes of the page `page`'s own list, in drawing order.
pub(super) fn all(d: &Document, page: u32) -> Vec<u32> {
    d.page(page).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// The size and the middle of the shape `id` of the page `page`, turned or not.
pub(super) fn frame(d: &Document, page: u32, id: u32) -> Frame {
    let [a, b, c, _] = shape_corners(d, page, id).unwrap_or_else(|| panic!("no box of shape {id}"));
    let far = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1);
    ([far(a, b), far(b, c)], [a.0.midpoint(c.0), a.1.midpoint(c.1)])
}

/// The sizes of the shapes of a page, in drawing order.
pub(super) fn sizes(s: &Session, page: u32) -> Vec<[f64; 2]> {
    all(doc(s), page).into_iter().map(|id| frame(doc(s), page, id).0).collect()
}

/// Checks each length of `got` against `want` to a millionth of an inch.
pub(super) fn same_sizes(what: &str, got: &[[f64; 2]], want: &[[f64; 2]]) {
    assert_eq!(got.len(), want.len(), "{what}: the shapes");
    for (at, (got, want)) in got.iter().zip(want).enumerate() {
        assert!(is_same(*got, *want), "{what}: the shape at {at} is {got:?} and was {want:?}");
    }
}

pub(super) fn is_same(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1.0e-6 && (a[1] - b[1]).abs() < 1.0e-6
}

/// The shape of the first page's own list whose text is `label`.
pub(super) fn labelled(s: &Session, label: &str) -> u32 {
    let says = |shape: &Shape| {
        let parts = shape.text.iter().flat_map(|text| text.parts.iter());
        parts.filter_map(|part| if let TextPart::Chars(words) = part { Some(&**words) } else { None }).collect::<String>() == label
    };
    let page = doc(s).pages.get(0).unwrap();
    page.shapes.iter().find(|shape| says(shape)).unwrap_or_else(|| panic!("no shape says {label}")).id
}

/// What `container.info` says of the shape `id` on page 1; null for one that is no container.
pub(super) fn told(s: &mut Session, id: u32) -> Json {
    run(s, "container.info", json!({"ids": [id], "page": 1}))["containers"][0].clone()
}

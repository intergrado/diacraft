//! Where the words of a shape whose frame has no height and where a figure on a connector stand after a save as `.drawio` and an open.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{boxed, geometry_at, letter, one_page, reopen, save};
use crate::run;
use crate::support::opened::Opened;

/// A millimetre in inches.
const MM: f64 = 1.0 / 25.4;

/// The number that cell `name` of shape `id` on the first page holds, `or` where it holds none.
fn number(doc: &Document, id: u32, name: &str, or: f64) -> f64 {
    let page = doc.first_foreground_page().expect("a page").id;
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number())).unwrap_or(or)
}

/// The `ID` of the one shape of the first page.
fn only_shape(doc: &Document) -> u32 {
    let shapes: Vec<u32> = doc.first_foreground_page().expect("a page").shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(shapes.len(), 1, "one shape: {shapes:?}");
    shapes[0]
}

/// The middle of the box the words of shape `id` are drawn in, on the page, in inches: its block of text less its margins. The shape is neither turned nor flipped.
fn words_middle(doc: &Document, id: u32) -> (f64, f64) {
    let n = |name: &str, or: f64| number(doc, id, name, or);
    let (w, h) = (n("Width", 0.0), n("Height", 0.0));
    let (width, height) = (n("TxtWidth", w), n("TxtHeight", h));
    let left = n("PinX", 0.0) - n("LocPinX", w * 0.5) + n("TxtPinX", w * 0.5) - n("TxtLocPinX", width * 0.5);
    let bottom = n("PinY", 0.0) - n("LocPinY", h * 0.5) + n("TxtPinY", h * 0.5) - n("TxtLocPinY", height * 0.5);
    let (from_left, from_right) = (n("LeftMargin", 0.0), n("RightMargin", 0.0));
    let (from_top, from_bottom) = (n("TopMargin", 0.0), n("BottomMargin", 0.0));
    (left + from_left + (width - from_left - from_right) * 0.5, bottom + from_bottom + (height - from_top - from_bottom) * 0.5)
}

/// A level line 40 mm long at (4, 5) with a tick that stands up at each end, so that it draws past its frame of no height, with `cells` of its own.
fn level_line(cells: &[(&str, f64)]) -> Document {
    let width = 40.0 * MM;
    let mut shape = boxed(1, 4.0, 5.0, width, 0.0).cell("FillPattern", "0").text("Forty");
    for (name, value) in cells {
        shape = shape.cell(name, &value.to_string());
    }
    let path: [(&str, &[(&str, f64)]); 4] = [
        ("MoveTo", &[("X", 0.0), ("Y", 0.4)]),
        ("LineTo", &[("X", 0.0), ("Y", 0.0)]),
        ("LineTo", &[("X", width), ("Y", 0.0)]),
        ("LineTo", &[("X", width), ("Y", 0.4)]),
    ];
    one_page(letter().shape(geometry_at(shape, 0, &path)))
}

/// Saves `doc` and opens the file, twice over: the words of its one shape stand at `want` each time, within 0.1 mm.
#[track_caller]
fn words_stay_at(doc: Document, want: (f64, f64)) {
    let mut doc = doc;
    for round in 0..=2 {
        let got = words_middle(&doc, only_shape(&doc));
        assert!((got.0 - want.0).abs() <= 0.1 * MM && (got.1 - want.1).abs() <= 0.1 * MM, "round {round}: the words are at {got:?}, not {want:?}");
        let (xml, _) = save(&doc);
        doc = reopen(&xml);
    }
}

#[test]
fn words_above_a_level_line_that_draws_past_its_frame_stay_above_it() {
    let width = 40.0 * MM;
    let above =
        [("TxtWidth", width), ("TxtHeight", 0.2), ("TxtPinX", width * 0.5), ("TxtPinY", 10.0 * MM), ("TxtLocPinX", width * 0.5), ("TxtLocPinY", 0.1)];
    words_stay_at(level_line(&above), (4.0, 5.0 + 10.0 * MM));
}

#[test]
fn words_on_a_level_line_that_draws_past_its_frame_stay_on_it() {
    words_stay_at(level_line(&[]), (4.0, 5.0));
}

/// A straight connector from (100, 100) to (500, 100) px with a figure of 60 by 30 px in the middle of it.
fn figure_on_a_connector() -> Opened {
    let cells = concat!(
        r#"<mxCell id="e" value="" style="" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="100" y="100" as="sourcePoint"/>"#,
        r#"<mxPoint x="500" y="100" as="targetPoint"/></mxGeometry></mxCell>"#,
        r#"<mxCell id="f" value="!" style="ellipse;fillColor=#ff0000;html=1;" vertex="1" connectable="0" parent="e">"#,
        r#"<mxGeometry width="60" height="30" relative="1" as="geometry"><mxPoint x="-30" y="-15" as="offset"/></mxGeometry></mxCell>"#
    );
    let file = format!(
        concat!(
            r#"<mxfile><diagram id="a" name="Page-1"><mxGraphModel page="1" pageWidth="850" pageHeight="1100"><root>"#,
            r#"<mxCell id="0"/><mxCell id="1" parent="0"/>{}</root></mxGraphModel></diagram></mxfile>"#
        ),
        cells
    );
    Opened::file("a.drawio", file.as_bytes())
}

/// The middle of the box of shape `id` on the page, in inches, where its turn and its flips take it about its pin.
fn box_middle(doc: &Document, id: u32) -> (f64, f64) {
    let n = |name: &str, or: f64| number(doc, id, name, or);
    let (w, h) = (n("Width", 0.0), n("Height", 0.0));
    let (mut across, mut up) = (w * 0.5 - n("LocPinX", w * 0.5), h * 0.5 - n("LocPinY", h * 0.5));
    if n("FlipX", 0.0) != 0.0 {
        across = -across;
    }
    if n("FlipY", 0.0) != 0.0 {
        up = -up;
    }
    let (sin, cos) = n("Angle", 0.0).sin_cos();
    (n("PinX", 0.0) + across * cos - up * sin, n("PinY", 0.0) + across * sin + up * cos)
}

/// The one shape of the first page that is no connector.
fn figure_of(doc: &Document) -> u32 {
    let page = doc.first_foreground_page().expect("a page");
    let figures: Vec<u32> = page.shapes.iter().filter(|shape| shape.sheet.cell("BeginX").is_none()).map(|shape| shape.id).collect();
    assert_eq!(figures.len(), 1, "one figure: {figures:?}");
    figures[0]
}

#[test]
fn a_figure_on_a_connector_whose_pin_is_off_its_middle_stays_where_it_is() {
    let cases: [&[(&str, &str)]; 4] = [
        &[("LocPinX", "0")],
        &[("LocPinX", "0"), ("Angle", "90 deg")],
        &[("LocPinX", "0"), ("FlipX", "1")],
        &[("LocPinX", "Width*1"), ("LocPinY", "0"), ("Angle", "30 deg"), ("FlipY", "1")],
    ];
    for cells in cases {
        let mut opened = figure_on_a_connector();
        let page = opened.doc().first_foreground_page().expect("a page").id;
        let id = figure_of(opened.doc());
        for (cell, formula) in cells {
            run(&mut opened.s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
        }
        let want = box_middle(opened.doc(), id);
        let (xml, _) = save(opened.doc());
        let again = reopen(&xml);
        let got = box_middle(&again, figure_of(&again));
        assert!((got.0 - want.0).abs() < 0.005 && (got.1 - want.1).abs() < 0.005, "{cells:?}: {got:?}, not {want:?}: {xml}");
        assert!(xml.contains(r#"relative="1""#) && xml.matches(r#"parent="s1""#).count() == 1, "still a figure of the connector: {xml}");
    }
}

//! Reverse Ends and the words of a line: the middle of the label stays where it is on the page, whichever text block cells the line holds
//! (`docs/commands/connectors.md`, "Reverse Ends").

use diacraft_doc::{CellName, Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_frame, text_block_place};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::support::odg_build::{self, Dir, Drawing, open_drawing};
use crate::{blank_session, check_session, run, snapshot};

const ID: &str = "connector.reverse_ends";

type P = (f64, f64);

/// The `ID` of the first page, which holds the shapes of a test: 1 in a new drawing, 0 in one opened from an `.odg`.
fn first_page(d: &Document) -> u32 {
    d.pages.get(0).unwrap().id
}

/// The middle of the text block of shape `id` on the first page.
fn middle(d: &Document, id: u32) -> P {
    let corners = text_block_place(d, first_page(d), id).unwrap().corners;
    (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

fn same_place(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

/// Whether shape `id` holds `TxtPinX` and `TxtPinY` itself.
fn held(d: &Document, id: u32) -> [bool; 2] {
    let shape = d.shape(&d.find_shape(Owner::Page(first_page(d)), id).unwrap()).unwrap();
    ["TxtPinX", "TxtPinY"].map(|name| shape.sheet.cells.contains_key(&CellName::new(name)))
}

/// Draws a line from `from` to `to` and gives it words.
fn line(s: &mut Session, from: P, to: P) -> u32 {
    let id = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]})));
    labelled(s, id)
}

fn labelled(s: &mut Session, id: u32) -> u32 {
    run(s, "shape.set_text", json!({"id": id, "page": 1, "text": "A long label"}));
    id
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

/// Reverses `ids` and reverses them again. Each time the middle of each label is where it was and each shape holds the pin cells it held before,
/// and one undo takes the reversal back.
fn words_stay(s: &mut Session, ids: &[u32]) {
    let places: Vec<P> = ids.iter().map(|id| middle(doc(s), *id)).collect();
    let pins: Vec<[bool; 2]> = ids.iter().map(|id| held(doc(s), *id)).collect();
    for round in 1..=2 {
        let was = snapshot(s).document;
        let page = first_page(doc(s));
        run(s, ID, json!({"ids": ids, "page": page}));
        let d = doc(s);
        for ((id, place), pins) in ids.iter().zip(&places).zip(&pins) {
            let now = middle(d, *id);
            assert!(same_place(now, *place), "shape {id} after reversal {round}: the label is at {now:?}, and was at {place:?}");
            assert_eq!(held(d, *id), *pins, "shape {id} after reversal {round}: the pin cells it holds");
        }
        run(s, "edit.undo", json!({}));
        assert_eq!(snapshot(s).document, was, "one undo takes reversal {round} back");
        run(s, "edit.redo", json!({}));
    }
    assert_eq!(check_session(s), Ok(()));
}

#[test]
fn the_label_of_a_connector_a_flat_line_a_sloping_line_an_arc_and_a_bent_line_stays_in_place() {
    let mut s = blank_session();
    let draw = |s: &mut Session, params: serde_json::Value| id_of(&run(s, "shape.draw", params));
    let a = draw(&mut s, json!({"page": 1, "tool": "rectangle", "points": [[0.5, 1.0], [1.5, 2.0]]}));
    let b = draw(&mut s, json!({"page": 1, "tool": "rectangle", "points": [[5.0, 3.0], [6.0, 4.0]]}));
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
    let connector = labelled(&mut s, connector);
    let flat = line(&mut s, (1.0, 5.0), (5.0, 5.0));
    let sloping = line(&mut s, (1.0, 6.0), (5.0, 7.0));
    let arc = draw(&mut s, json!({"page": 1, "tool": "arc", "points": [[1.0, 8.0], [5.0, 9.0]]}));
    let arc = labelled(&mut s, arc);
    let bent = draw(&mut s, json!({"page": 1, "tool": "line", "points": [[1.0, 10.0], [3.0, 10.0]]}));
    draw(&mut s, json!({"page": 1, "tool": "line", "points": [[3.0, 10.0], [5.0, 9.5]], "continue": bent}));
    let bent = labelled(&mut s, bent);
    assert!(same_place(middle(doc(&s), flat), (3.0, 5.0)), "the label of the flat line is on its middle");
    words_stay(&mut s, &[connector, flat, sloping, bent]);
    // The arc swells to one side of its chord, and a reversal turns its frame half round. The pin that follows the frame would cross the chord, so one is written.
    let place = middle(doc(&s), arc);
    for round in 1..=2 {
        run(&mut s, ID, json!({"ids": [arc], "page": 1}));
        let now = middle(doc(&s), arc);
        assert!(same_place(now, place), "the arc after reversal {round}: the label is at {now:?}, and was at {place:?}");
        assert_eq!(held(doc(&s), arc), [false, true], "the arc after reversal {round}: the pin cells it holds");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_label_of_a_turned_or_flipped_line_stays_in_place() {
    let mut s = blank_session();
    let turned = line(&mut s, (1.0, 1.0), (4.0, 2.0));
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 33, "page": 1}));
    let backwards = line(&mut s, (5.0, 3.0), (1.0, 2.0));
    let mirrored = line(&mut s, (1.0, 4.0), (4.0, 5.0));
    run(&mut s, "shape.flip", json!({"ids": [mirrored], "axis": "horizontal", "page": 1}));
    let flipped_y = line(&mut s, (1.0, 6.0), (4.0, 7.0));
    set(&mut s, flipped_y, "FlipY", "1");
    let flipped_x = line(&mut s, (5.0, 6.0), (8.0, 7.0));
    set(&mut s, flipped_x, "FlipX", "1");
    words_stay(&mut s, &[turned, backwards, mirrored, flipped_y, flipped_x]);
}

#[test]
fn the_label_of_a_line_on_a_page_with_a_drawing_scale_stays_in_place() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    let flat = line(&mut s, (10.0, 50.0), (50.0, 50.0));
    let sloping = line(&mut s, (10.0, 60.0), (50.0, 70.0));
    words_stay(&mut s, &[flat, sloping]);
}

#[test]
fn a_line_with_one_pin_of_its_own_keeps_its_label_in_place_and_gets_no_other() {
    let mut s = blank_session();
    let across = line(&mut s, (1.0, 2.0), (5.0, 2.0));
    set(&mut s, across, "TxtPinX", "0.5");
    let up = line(&mut s, (1.0, 4.0), (5.0, 4.0));
    set(&mut s, up, "TxtPinY", "0.3");
    let sloping = line(&mut s, (1.0, 6.0), (5.0, 7.0));
    set(&mut s, sloping, "TxtPinX", "0.5");
    words_stay(&mut s, &[across, up, sloping]);
    run(&mut s, ID, json!({"ids": [across, up], "page": 1}));
    let d = doc(&s);
    assert!((num(d, across, "TxtPinX") - 3.5).abs() < 1.0e-9, "the pin is as far from the new begin: {}", num(d, across, "TxtPinX"));
    assert!((num(d, up, "TxtPinY") + 0.3).abs() < 1.0e-9, "the pin is on the other side of the turned line: {}", num(d, up, "TxtPinY"));
}

#[test]
fn a_line_that_does_not_turn_about_its_middle_gets_the_pin_that_keeps_its_label_in_place() {
    let mut s = blank_session();
    let c = line(&mut s, (1.0, 2.0), (5.0, 2.0));
    set(&mut s, c, "LocPinY", "0.25");
    let place = middle(doc(&s), c);
    run(&mut s, ID, json!({"ids": [c], "page": 1}));
    let now = middle(doc(&s), c);
    assert!(same_place(now, place), "the label is at {now:?}, and was at {place:?}");
    assert_eq!(held(doc(&s), c), [false, true], "only the pin that cannot follow the frame's middle");
}

/// A master of a line with words, whose text block stands at its own place.
fn line_master() -> String {
    shape(
        4,
        r#"<Cell N="BeginX" V="0"/><Cell N="BeginY" V="0"/><Cell N="EndX" V="1"/><Cell N="EndY" V="0"/><Cell N="Width" V="1"/><Cell N="Height" V="0"/>
<Cell N="TxtPinX" V="1"/><Cell N="TxtPinY" V="0.3"/><Cell N="TxtWidth" V="1"/><Cell N="TxtHeight" V="0.25"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0" F="Height*0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="1" F="Width*1"/><Cell N="Y" V="0" F="Height*0"/></Row></Section><Text>From the master</Text>"#,
    )
}

#[test]
fn the_label_and_the_pins_a_master_holds_stay_in_place() {
    let instance = shape_with(
        11,
        r#" Master="5""#,
        r#"<Cell N="BeginX" V="2"/><Cell N="BeginY" V="4"/><Cell N="EndX" V="6"/><Cell N="EndY" V="4"/>
<Cell N="PinX" V="4" F="(BeginX+EndX)/2"/><Cell N="PinY" V="4" F="(BeginY+EndY)/2"/>
<Cell N="Width" V="4" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/>
<Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#,
    );
    let bytes =
        VsdxBuilder::new().master(MasterSpec::new(5, "Said").shapes(&line_master())).page(PageSpec::new(1, "Page-1").shapes(&instance)).build();
    let dir = Dir::new();
    let path = dir.path("master-words.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let place = middle(doc(&s), 11);
    assert!(same_place(place, (3.0, 4.3)), "the label is where the master's pin puts it: {place:?}");
    for round in 1..=2 {
        run(&mut s, ID, json!({"ids": [11], "page": 1}));
        let now = middle(doc(&s), 11);
        assert!(same_place(now, place), "after reversal {round} the label is at {now:?}, and was at {place:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// Two rectangles and a straight connector with words, glued from the right side of the first to the left side of the second, as another program writes them: the connector has
/// no text pin of its own.
fn a_labelled_connector_of_an_odg_drawing() -> Drawing {
    let rectangle = |name: &str, id: &str, (x, y): (f64, f64)| {
        format!(
            r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" svg:width="3cm" svg:height="2cm" svg:x="{x}cm" svg:y="{y}cm"><text:p/></draw:rect>"#
        )
    };
    let connector = r#"<draw:connector draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="C" draw:type="line" draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3" svg:x1="7cm" svg:y1="11cm" svg:x2="12cm" svg:y2="15cm" svg:d="M 7000 11000 L 12000 15000" svg:viewBox="0 0 12001 15001"><text:p>A long label</text:p></draw:connector>"#;
    Drawing::new().page(&format!("{}{}{connector}", rectangle("A", "a", (4.0, 10.0)), rectangle("B", "b", (12.0, 14.0))))
}

#[test]
fn the_label_of_a_straight_connector_of_an_odg_drawing_stays_in_place() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &a_labelled_connector_of_an_odg_drawing());
    let id = odg_build::id_of(doc(&s), 0, "C");
    assert_eq!(held(doc(&s), id), [false, false], "the connector holds no text pin of its own");
    let line = shape_frame(doc(&s), first_page(doc(&s)), id).unwrap();
    let place = middle(doc(&s), id);
    assert!(same_place(place, (line.pin_x, line.pin_y)), "the label is on the middle of the line: {place:?}");
    words_stay(&mut s, &[id]);
}

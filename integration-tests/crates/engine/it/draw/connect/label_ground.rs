//! A connector's label gets its white text background once: a `TextBkgnd` of the connector's own, a person's or a file's, stays when
//! the connector is routed again.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master};
use crate::{blank_session, run};

const WHITE: &str = "#FFFFFF";

/// The `TextBkgnd` of shape `id` of page 1, its own or the one it inherits.
fn ground(d: &Document, id: u32) -> Option<String> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id)?);
    let found = Resolver::new(d).resolve(&sheet, &CellAddr::direct("TextBkgnd"))?;
    found.value.cell?.value.as_ref().map(|v| v.text().to_owned())
}

fn number(d: &Document, id: u32) -> Option<f64> {
    ground(d, id).and_then(|text| text.parse().ok())
}

fn is_colour(d: &Document, id: u32, colour: &str) -> bool {
    ground(d, id).is_some_and(|text| text.eq_ignore_ascii_case(colour))
}

/// Two boxes and a connector between them with no text yet: the session, the far box and the connector.
fn linked() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    (s, b, c)
}

fn labelled() -> (Session, u32, u32) {
    let (mut s, b, c) = linked();
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    (s, b, c)
}

/// Runs `command`, which must give the connector `c` another route, so that places its label again.
fn rerouting(s: &mut Session, c: u32, command: &str, params: serde_json::Value) {
    let before = route(doc(s), c);
    run(s, command, params);
    assert_ne!(route(doc(s), c), before, "{command} routes the connector again");
}

#[test]
fn a_ground_a_person_takes_away_stays_away_while_the_connector_is_routed_again() {
    for (none, value) in [("0", 0.0), ("255", 255.0)] {
        let (mut s, b, c) = labelled();
        assert!(is_colour(doc(&s), c, WHITE), "{:?}", ground(doc(&s), c));
        let set = run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "TextBkgnd", "formula": none}));
        assert_eq!(set["changed"], json!(true), "{none}: the cell takes the write: {set}");
        assert_eq!(number(doc(&s), c), Some(value), "{none}: after the write");
        rerouting(&mut s, c, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -1.0}));
        assert_eq!(number(doc(&s), c), Some(value), "{none}: after a glued shape moved");
        rerouting(&mut s, c, "connector.style", json!({"style": "straight", "ids": [c]}));
        assert_eq!(number(doc(&s), c), Some(value), "{none}: after connector.style");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(number(doc(&s), c), Some(value), "{none}: after an undo");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(number(doc(&s), c), Some(value), "{none}: after a redo");
        // The write is a step of its own: undoing all three steps gives the white ground back, and redoing them takes it away again.
        for _ in 0..3 {
            run(&mut s, "edit.undo", json!({}));
        }
        assert!(is_colour(doc(&s), c, WHITE), "{none}: the write undone: {:?}", ground(doc(&s), c));
        for _ in 0..3 {
            run(&mut s, "edit.redo", json!({}));
        }
        assert_eq!(number(doc(&s), c), Some(value), "{none}: the write redone");
    }
}

#[test]
fn a_ground_taken_away_before_the_first_words_stays_away() {
    let (mut s, _, c) = linked();
    run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "TextBkgnd", "formula": "0"}));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    assert_eq!(number(doc(&s), c), Some(0.0), "{:?}", ground(doc(&s), c));
}

#[test]
fn a_colour_a_person_sets_stays_while_the_connector_is_routed_again() {
    let (mut s, b, c) = labelled();
    run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "TextBkgnd", "formula": "RGB(255,0,0)"}));
    rerouting(&mut s, c, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -1.0}));
    rerouting(&mut s, c, "connector.style", json!({"style": "straight", "ids": [c]}));
    assert!(is_colour(doc(&s), c, "#FF0000"), "{:?}", ground(doc(&s), c));
}

#[test]
fn a_new_connector_has_the_white_ground_and_keeps_it_when_its_words_are_taken_out_and_typed_again() {
    let (mut s, b, c) = labelled();
    assert!(is_colour(doc(&s), c, WHITE), "{:?}", ground(doc(&s), c));
    run(&mut s, "shape.set_text", json!({"id": c, "text": ""}));
    rerouting(&mut s, c, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -1.0}));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    assert!(is_colour(doc(&s), c, WHITE), "{:?}", ground(doc(&s), c));
}

/// A file of two 2 by 1 boxes and connector 20, with text, glued between their sides. `link` gives the connector a master (empty: none), and `cells`
/// is what it holds beside its frame, ends, route and text.
fn file(link: &str, cells: &str) -> Vec<u8> {
    let at = |id: u32, x: u32| shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/>"#));
    let ends = r#"<Cell N="BeginX" V="3" F="PAR(PNT(Sheet.10!Connections.X1,Sheet.10!Connections.Y1))"/>
<Cell N="BeginY" V="2" F="PAR(PNT(Sheet.10!Connections.X1,Sheet.10!Connections.Y1))"/>
<Cell N="EndX" V="7" F="PAR(PNT(Sheet.11!Connections.X2,Sheet.11!Connections.Y2))"/>
<Cell N="EndY" V="2" F="PAR(PNT(Sheet.11!Connections.X2,Sheet.11!Connections.Y2))"/>
<Cell N="PinX" V="5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="2" F="(BeginY+EndY)/2"/>
<Cell N="Width" V="4" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/>
<Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="ObjType" V="2"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="0"/></Row></Section>"#;
    let connector = shape_with(20, link, &format!("{ends}{cells}<Text>to B</Text>"));
    let connects = r#"<Connect FromSheet="20" FromCell="BeginX" FromPart="9" ToSheet="10" ToCell="Connections.X1" ToPart="100"/>
<Connect FromSheet="20" FromCell="EndX" FromPart="12" ToSheet="11" ToCell="Connections.X2" ToPart="101"/>"#;
    VsdxBuilder::new()
        .master(MasterSpec::new(7, "Box").shapes(&box_master()))
        .master(MasterSpec::new(9, "Link").shapes(&shape(4, r##"<Cell N="TextBkgnd" V="#FF0000"/>"##)))
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{}{}{connector}", at(10, 2), at(11, 8))).connects(connects))
        .build()
}

#[test]
fn a_connector_of_a_file_keeps_its_own_ground_and_the_one_it_inherits_when_it_is_routed() {
    // (the connector's master, its own ground cell, the ground it shows after the move): the last row has none and gets the white one, so the move
    // does place the label of each.
    let cases = [("", r#"<Cell N="TextBkgnd" V="0"/>"#, "0"), (r#" Master="9""#, "", "#FF0000"), ("", "", WHITE)];
    for (link, cells, expected) in cases {
        let dir = Dir::new();
        let path = dir.path("in.vsdx");
        std::fs::write(&path, file(link, cells)).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        rerouting(&mut s, 20, "shape.move", json!({"ids": [11], "dx": 0.0, "dy": 2.0}));
        let d = doc(&s);
        match expected.parse::<f64>() {
            Ok(none) => assert_eq!(number(d, 20), Some(none), "{link} {cells}: {:?}", ground(d, 20)),
            Err(_) => assert!(is_colour(d, 20, expected), "{link} {cells}: {:?}", ground(d, 20)),
        }
        if !link.is_empty() {
            let own = d.shape(&d.find_shape(Owner::Page(1), 20).unwrap()).unwrap().sheet.cell("TextBkgnd");
            assert_eq!(own, None, "an inherited ground is not copied to the connector");
        }
    }
}

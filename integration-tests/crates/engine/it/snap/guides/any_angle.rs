//! Guides at any angle: a line guide turned about its pin, moved by its pin, listed, kept by every format, holding what
//! it held while it was level, and pulling no shape. Lengths are paper inches, angles degrees.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The page part of a one-page `.vsdx` package.
const PAGE_PART: &str = concat!("/vi", "sio/pages/page1.xml");

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn near_p(a: (f64, f64), b: (f64, f64), by: f64) -> bool {
    (a.0 - b.0).abs() < by && (a.1 - b.1).abs() < by
}

fn guides_only() -> Session {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false, "alignment_box": false}));
    s
}

/// The drawing as it is, to compare with what an Undo brings back.
fn drawing(s: &Session) -> Document {
    s.document().unwrap().clone()
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(first_page(s)), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "PinX"), value(s, id, "PinY"))
}

fn degrees(s: &Session, id: u32) -> f64 {
    value(s, id, "Angle").to_degrees()
}

fn turn(s: &mut Session, id: u32, angle: f64) -> Value {
    run(s, "guide.move", json!({"id": id, "angle": angle}))
}

/// A level guide with its pin at (4.25, 5).
fn level_guide(s: &mut Session) -> u32 {
    let g = id_of(&run(s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 5.0})));
    run(s, "guide.move", json!({"id": g, "pin": {"x": 4.25}}));
    g
}

/// A rectangle 1 by 0.5 with its middle at (`x`, `y`).
fn rectangle(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y})));
    run(s, "shape.size", json!({"ids": [id], "width": 1.0, "height": 0.5}));
    run(s, "shape.place", json!({"ids": [id], "x": x, "y": y}));
    id
}

/// The rows from shape `id`: the cell, its part, the shape and the part they go to.
fn rows(s: &Session, id: u32) -> Vec<(String, u32, u32, u32)> {
    let page = s.document().unwrap().page(first_page(s)).unwrap();
    let from = page.connects.iter().filter(|c| c.from_sheet == id);
    from.map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.from_part.unwrap_or(0), c.to_sheet, c.to_part.unwrap_or(0))).collect()
}

fn last(s: &Session) -> Option<&str> {
    s.history().and_then(|h| h.next_undo_label())
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn listed(s: &mut Session) -> Value {
    let page = first_page(s);
    run(s, "guide.list", json!({"page": page}))
}

fn refused(s: &mut Session, params: &Value, words: &str) {
    let before = snapshot(s);
    let why = s.execute("guide.move", params).unwrap_err().to_string();
    assert!(why.contains(words), "{params}: {why}");
    assert_eq!(snapshot(s), before, "{params}: nothing changed");
}

/// The rectangle of V22: glued to the level guide with its middle at (5.875, 5), and the guide turned to 30 degrees. → (session, guide, rectangle).
fn held_and_turned() -> (Session, u32, u32) {
    let mut s = guides_only();
    let g = level_guide(&mut s);
    let r = rectangle(&mut s, 5.875, 5.03);
    let moved = run(&mut s, "shape.move", json!({"ids": [r], "dx": 0.0, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["held"], json!([r]), "{moved}");
    turn(&mut s, g, 30.0);
    (s, g, r)
}

#[test]
fn a_typed_angle_turns_a_guide_about_its_pin_in_one_step() {
    let mut s = guides_only();
    let g = level_guide(&mut s);
    let level = drawing(&s);
    let answer = turn(&mut s, g, 30.0);
    assert_eq!(answer, json!({"page": 1, "id": g, "turned": true}), "{answer}");
    assert!((degrees(&s, g) - 30.0).abs() < 1.0e-9 && near_p(pin(&s, g), (4.25, 5.0), 1.0e-9), "{} {:?}", degrees(&s, g), pin(&s, g));
    assert_eq!(last(&s), Some("Size & Position"));
    let list = listed(&mut s);
    let only = &list["guides"][0];
    assert_eq!((only["id"].clone(), only["orientation"].clone(), only["at"].clone()), (json!(g), json!("rotated"), Value::Null), "{list}");
    assert!((only["angle"].as_f64().unwrap() - 30.0).abs() < 1.0e-9, "{list}");
    assert_eq!((only["pin"].clone(), list["left_out"].clone()), (json!({"x": 4.25, "y": 5.0}), json!(0)), "{list}");
    let turned = steps(&s);
    assert_eq!(turn(&mut s, g, 30.0)["turned"], json!(false), "at that angle already");
    assert_eq!(steps(&s), turned, "and no step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawing(&s), level, "one Undo");
}

#[test]
fn level_and_upright_guides_are_listed_with_their_angles() {
    let mut s = guides_only();
    level_guide(&mut s);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 6.0}));
    let list = listed(&mut s);
    let facts: Vec<(Value, Value, Value)> =
        list["guides"].as_array().unwrap().iter().map(|g| (g["orientation"].clone(), g["at"].clone(), g["angle"].clone())).collect();
    assert_eq!(facts, vec![(json!("horizontal"), json!(5.0), json!(0.0)), (json!("vertical"), json!(6.0), json!(90.0))], "{list}");
}

#[test]
fn the_orientations_turn_a_slanted_guide_and_rotated_leaves_it() {
    let mut s = guides_only();
    let g = level_guide(&mut s);
    turn(&mut s, g, 30.0);
    let before = steps(&s);
    assert_eq!(run(&mut s, "guide.move", json!({"id": g, "orientation": "rotated"}))["turned"], json!(false));
    assert_eq!(steps(&s), before, "it lies so already: no step");
    run(&mut s, "guide.move", json!({"id": g, "orientation": "vertical"}));
    assert!((degrees(&s, g) - 90.0).abs() < 1.0e-9 && near_p(pin(&s, g), (4.25, 5.0), 1.0e-9));
    turn(&mut s, g, -45.0);
    run(&mut s, "guide.move", json!({"id": g, "orientation": "horizontal"}));
    assert_eq!(listed(&mut s)["guides"][0]["orientation"], json!("horizontal"));
}

#[test]
fn a_slanted_guide_moves_by_its_pin_and_keeps_its_angle() {
    let mut s = guides_only();
    let g = level_guide(&mut s);
    turn(&mut s, g, 30.0);
    // A drag puts the pin where it is let go.
    let answer = run(&mut s, "guide.move", json!({"id": g, "x": 6.0, "y": 7.0104}));
    assert_eq!((answer["moved"].clone(), last(&s)), (json!(true), Some("Move Objects")), "{answer}");
    assert!(near_p(pin(&s, g), (6.0, 7.0104), 1.0e-9) && (degrees(&s, g) - 30.0).abs() < 1.0e-9);
    // An offset, as an arrow key and a drag of several send it, moves it both ways.
    run(&mut s, "guide.move", json!({"ids": [g], "dx": 0.25, "dy": -0.5, "keys": true}));
    assert!(near_p(pin(&s, g), (6.25, 6.5104), 1.0e-9) && (degrees(&s, g) - 30.0).abs() < 1.0e-9);
    assert_eq!(last(&s), Some("Move Objects"));
    // The pane types one of the two.
    run(&mut s, "guide.move", json!({"id": g, "pin": {"y": 5.0}}));
    assert!(near_p(pin(&s, g), (6.25, 5.0), 1.0e-9));
    assert_eq!(last(&s), Some("Size & Position"));
    refused(&mut s, &json!({"id": g, "at": 4.0}), "is neither level nor upright: move it with `x` and `y`");
}

#[test]
fn bad_angles_and_locked_guides_are_refused_in_words() {
    let mut s = guides_only();
    let g = level_guide(&mut s);
    let point = id_of(&run(&mut s, "guide.add", json!({"page": 1, "x": 2.0, "y": 3.0})));
    refused(&mut s, &json!({"id": g, "angle": "steep"}), "`angle`");
    refused(&mut s, &json!({"id": g, "angle": 30.0, "pin": {"x": 1.0}}), "give one of `pin`, `orientation` and `angle` with `id`");
    refused(&mut s, &json!({"id": point, "angle": 30.0}), "is a guide point");
    run(&mut s, "sheet.set_cell", json!({"id": g, "cell": "LockRotate", "formula": "1"}));
    refused(&mut s, &json!({"id": g, "angle": 30.0}), "is locked against turning");
    run(&mut s, "sheet.set_cell", json!({"id": g, "cell": "LockRotate", "formula": "0"}));
    turn(&mut s, g, 30.0);
    run(&mut s, "sheet.set_cell", json!({"id": g, "cell": "LockMoveX", "formula": "1"}));
    let answer = run(&mut s, "guide.move", json!({"id": g, "x": 6.0, "y": 7.0}));
    assert!(near_p(pin(&s, g), (4.25, 7.0), 1.0e-9), "{:?}", pin(&s, g));
    assert_eq!(answer["locked"], json!([g]), "{answer}");
}

#[test]
fn a_shape_held_while_the_guide_was_level_stays_held_as_it_turns_and_moves() {
    let (mut s, g, r) = held_and_turned();
    assert!(near_p(pin(&s, r), (5.46875, 5.70365), 1.0e-5), "{:?}", pin(&s, r));
    assert_eq!(rows(&s, r), vec![("AlignMiddle".to_owned(), 5, g, 4)]);
    run(&mut s, "guide.move", json!({"id": g, "x": 4.625, "y": 6.203_125}));
    assert!(near_p(pin(&s, r), (5.04153, 6.44361), 1.0e-5), "{:?}", pin(&s, r));
    turn(&mut s, g, 45.0);
    assert!(near_p(pin(&s, r), (4.64844, 6.22656), 1.0e-5), "{:?}", pin(&s, r));
    run(&mut s, "guide.move", json!({"id": g, "pin": {"x": 5.625}}));
    assert!(near_p(pin(&s, r), (5.14844, 5.72656), 1.0e-5), "{:?}", pin(&s, r));
    assert_eq!(rows(&s, r), vec![("AlignMiddle".to_owned(), 5, g, 4)]);
    // Turned upright it is held too, and turned back level it is where it began along the guide.
    run(&mut s, "guide.move", json!({"id": g, "orientation": "vertical"}));
    assert!(near_p(pin(&s, r), (5.625, 5.0), 1.0e-6), "{:?}", pin(&s, r));
    run(&mut s, "guide.move", json!({"id": g, "orientation": "horizontal"}));
    assert!(near_p(pin(&s, r), (5.875, 6.203_125), 1.0e-6), "{:?}", pin(&s, r));
    assert_eq!(rows(&s, r).len(), 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn no_shape_is_pulled_to_a_slanted_guide_or_held_by_it() {
    let mut s = guides_only();
    let g = level_guide(&mut s);
    turn(&mut s, g, 30.0);
    // The middle 0.05 off the line, and then the bottom side of a shape turned like the guide 0.03 off it.
    let (cos, sin) = (30.0_f64.to_radians().cos(), 30.0_f64.to_radians().sin());
    for (angle, off) in [(0.0, 0.05), (30.0, 0.25 + 0.03)] {
        let at = (4.25 + 2.0 * cos - off * sin, 5.0 + 2.0 * sin + off * cos);
        let r = rectangle(&mut s, at.0, at.1);
        run(&mut s, "shape.rotate", json!({"ids": [r], "angle": angle}));
        let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": 0.0, "dy": 0.0, "snap": true}));
        assert_eq!((answer["snap"]["hits"].clone(), answer["snap"]["held"].clone()), (json!([]), json!([])), "{angle}: {answer}");
        assert!(near_p(pin(&s, r), at, 1.0e-9) && rows(&s, r).is_empty(), "{angle}: {:?}", pin(&s, r));
        run(&mut s, "shape.delete", json!({"ids": [r]}));
    }
    // Where it crosses a level guide, that one alone holds.
    let level = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 3.25})));
    let crossing = 4.25 - (5.0 - 3.25) * cos / sin;
    let r = rectangle(&mut s, crossing + 0.02, 3.27);
    run(&mut s, "shape.move", json!({"ids": [r], "dx": 0.0, "dy": 0.0, "snap": true}));
    assert!(near_p(pin(&s, r), (crossing + 0.02, 3.25), 1.0e-9), "{:?}", pin(&s, r));
    assert_eq!(rows(&s, r), vec![("AlignMiddle".to_owned(), 5, level, 4)]);
}

#[test]
fn a_slanted_guide_goes_with_one_delete_and_its_shapes_stay() {
    let (mut s, g, r) = held_and_turned();
    let before = drawing(&s);
    run(&mut s, "guide.delete", json!({"id": g}));
    assert!(near_p(pin(&s, r), (5.46875, 5.70365), 1.0e-5) && rows(&s, r).is_empty());
    assert_eq!((listed(&mut s)["guides"].clone(), last(&s)), (json!([]), Some("Delete")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawing(&s), before, "one Undo brings the guide and the hold back");
}

#[test]
fn every_format_keeps_the_angle_and_the_hold() {
    for extension in ["vsdx", "diacraft", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("slanted.{extension}"));
        let (mut s, g, r) = held_and_turned();
        run(&mut s, "guide.move", json!({"id": g, "x": 5.625, "y": 6.203_125}));
        turn(&mut s, g, 45.0);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let list = listed(&mut t);
        let only = &list["guides"][0];
        assert_eq!(
            (only["id"].clone(), only["orientation"].clone(), list["left_out"].clone()),
            (json!(g), json!("rotated"), json!(0)),
            "{extension}: {list}"
        );
        assert!((only["angle"].as_f64().unwrap() - 45.0).abs() < 1.0e-6, "{extension}: {list}");
        assert!(near_p(pin(&t, g), (5.625, 6.203_125), 1.0e-3), "{extension}: {:?}", pin(&t, g));
        assert!(near_p(pin(&t, r), (5.14844, 5.72656), 1.0e-3), "{extension}: {:?}", pin(&t, r));
        assert_eq!(rows(&t, r), vec![("AlignMiddle".to_owned(), 5, g, 4)], "{extension}");
        // It is still held: turned level, the rectangle is on the guide.
        let page = first_page(&t);
        run(&mut t, "guide.move", json!({"page": page, "id": g, "orientation": "horizontal"}));
        assert!(near_p(pin(&t, r), (5.875, 6.203_125), 1.0e-3), "{extension}: {:?}", pin(&t, r));
        assert_eq!(check_session(&t), Ok(()), "{extension}");
    }
}

fn page_xml(path: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let pkg = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    String::from_utf8(pkg.part(PAGE_PART).unwrap().to_vec()).unwrap()
}

#[test]
fn a_file_s_slanted_guide_counts_and_keeps_its_bytes_until_it_is_moved() {
    // A guide as wide as the page, turned about its middle, as another program writes one.
    let cells = r#"<Cell N="PinX" V="4.25"/><Cell N="PinY" V="5"/><Cell N="Width" V="8.5"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="4.25" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0.5235987755983"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="InfiniteLine" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0" F="Height*0.5"/><Cell N="A" V="8.5" F="Width*1"/><Cell N="B" V="0" F="Height*0.5"/></Row></Section>"#;
    let square = r#"<Cell N="PinX" V="7"/><Cell N="PinY" V="9"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let shapes = format!("{}{}", shape_with(7, r#" Type="Guide""#, cells), shape_with(3, "", square));
    let dir = Dir::new();
    let (path, copy) = (dir.path("file.vsdx"), dir.path("copy.vsdx"));
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes)).build()).unwrap();
    let guide_of = |xml: &str| {
        let from = xml.find(r#"<Shape ID="7""#).unwrap();
        xml[from..from + xml[from..].find("</Shape>").unwrap()].to_owned()
    };
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let list = listed(&mut s);
    assert_eq!((list["left_out"].clone(), list["guides"][0]["orientation"].clone()), (json!(0), json!("rotated")), "{list}");
    assert_eq!(list["guides"][0]["pin"], json!({"x": 4.25, "y": 5.0}), "{list}");
    run(&mut s, "shape.move", json!({"ids": [3], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save_as", json!({"path": copy}));
    assert_eq!(guide_of(&page_xml(&copy)), guide_of(&page_xml(&path)), "an unrelated edit leaves the guide's bytes");
    run(&mut s, "guide.move", json!({"id": 7, "x": 5.0, "y": 6.0}));
    run(&mut s, "file.save", json!({}));
    let saved = guide_of(&page_xml(&copy));
    assert!(
        saved.contains(r#"N="Angle" V="0.5235987755983""#) && saved.contains(r#"T="InfiniteLine""#) && saved.contains(r#"F="Width*1""#),
        "{saved}"
    );
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": copy}));
    assert!(near_p(pin(&t, 7), (5.0, 6.0), 1.0e-9) && (degrees(&t, 7) - 30.0).abs() < 1.0e-6);
}

#[test]
fn a_slanted_guide_is_left_out_of_an_exported_picture() {
    let dir = Dir::new();
    let mut s = guides_only();
    rectangle(&mut s, 5.0, 5.0);
    let write = |s: &mut Session, name: &str| {
        let path = dir.path(name);
        run(s, "file.export", json!({"path": path}));
        std::fs::read(path).unwrap()
    };
    let without = write(&mut s, "without.svg");
    let g = level_guide(&mut s);
    turn(&mut s, g, 30.0);
    assert_eq!(write(&mut s, "with.svg"), without, "the page and its extents are as they were");
}

//! The handles of the plan stencils at true size. `us_handles.tsv` holds the rows of
//! the table of the US pages.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use super::{MM_PER_INCH, Page, Put, blank, put};
use crate::draw::shapes::edit::drop_shape;
use crate::run;

/// The US places of single handles.
const HANDLES: &str = include_str!("us_handles.tsv");

/// A master, its width and its height, and the places of its first two handles, in millimetres on a metric page and in inches on a US one.
type Case = (&'static str, f64, f64, [(f64, f64); 2]);

/// The second handle of each door after its width and the thickness of its wall change: `(x, y)` from the width `w`, the thickness `t`, the thickness of a leaf `l` and the height of the door `h`.
type Leaf = fn(f64, f64, f64, f64) -> (f64, f64);

/// A finite number, or a panic naming the cell.
fn number(doc: &Document, at: &ShapeRef, name: &str) -> Option<f64> {
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number())
}

/// The shape `put` put into the drawing.
pub(super) fn id_of(s: &Session, put: &Put) -> u32 {
    s.document().and_then(|doc| doc.shape(&put.at).map(|shape| shape.id)).expect("the dropped shape")
}

/// The handle `row` as `shape.controls` tells it: local x and y in inches, and its tip.
fn handle(s: &mut Session, id: u32, row: &str) -> (f64, f64, String) {
    let answer = run(s, "shape.controls", json!({"page": 1, "id": id}));
    let found = answer["handles"]
        .as_array()
        .and_then(|handles| handles.iter().find(|handle| handle["row"] == row))
        .unwrap_or_else(|| panic!("no handle {row} in {answer}"));
    (found["local_x"].as_f64().expect("a local x"), found["local_y"].as_f64().expect("a local y"), found["tip"].as_str().unwrap_or("").to_owned())
}

/// Drops `full` (stencil and master) at the standard place and returns the new shape and what page 1 held before.
pub(super) fn drop_master(s: &mut Session, full: &str) -> Put {
    let (stencil, _) = full.split_once('.').unwrap_or_else(|| panic!("{full} is no stencil.master id"));
    put(s, stencil, full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

fn metric_scale(s: &mut Session) {
    run(s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
}

fn us_scale(s: &mut Session) {
    run(s, "page.scale", json!({"page": 1, "paper": 0.125, "paper_unit": "in", "drawing": 12.0, "drawing_unit": "in"}));
}

/// Asserts two lengths in inches are within a hundredth of a millimetre.
fn near(what: &str, got: f64, want: f64) {
    let off = (got - want).abs() * MM_PER_INCH;
    assert!(off <= 0.011, "{what}: {:.4} mm, want {:.4} mm (off {off:.4} mm)", got * MM_PER_INCH, want * MM_PER_INCH);
}

/// The handles of the metric masters of V3 stand at their places on a page of their scale and by the same shares on a blank page.
#[test]
fn walls_and_doors_handles_stand_at_their_metric_places_and_shares() {
    let cases: [Case; 4] = [
        ("walls-shell-structure.by-pass", 1800.0, 200.0, [(900.0, -395.11), (1375.0, 150.0)]),
        ("walls-shell-structure.bi-fold", 900.0, 200.0, [(450.0, -395.11), (500.0, 200.0)]),
        ("walls-shell-structure.overhead-door", 2400.0, 200.0, [(1200.0, -395.11), (2400.0, 1250.0)]),
        ("walls-shell-structure.curved-wall", 3000.0, 150.0, [(1500.0, 401.92), (1500.0, -395.11)]),
    ];
    for (master, width, height, places) in cases {
        let mut s = blank(Page::Metric);
        metric_scale(&mut s);
        let dropped = drop_master(&mut s, master);
        let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
        let doc = s.document().unwrap();
        near(&format!("{master} Width"), number(doc, &at, "Width").unwrap(), width / MM_PER_INCH);
        near(&format!("{master} Height"), number(doc, &at, "Height").unwrap(), height / MM_PER_INCH);
        for (index, (x, y)) in places.into_iter().enumerate() {
            let row = format!("Row_{}", index + 1);
            let (got_x, got_y, _) = handle(&mut s, id, &row);
            near(&format!("{master} {row} x"), got_x, x / MM_PER_INCH);
            near(&format!("{master} {row} y"), got_y, y / MM_PER_INCH);
        }
        let mut blank = blank(Page::Metric);
        let blanked = drop_master(&mut blank, master);
        let (blank_at, id) = (blanked.at.clone(), id_of(&blank, &blanked));
        let doc = blank.document().unwrap();
        let width_in = number(doc, &blank_at, "Width").unwrap();
        let height_in = number(doc, &blank_at, "Height").unwrap();
        for (index, (x, y)) in places.into_iter().enumerate() {
            let row = format!("Row_{}", index + 1);
            let (got_x, got_y, _) = handle(&mut blank, id, &row);
            near(&format!("{master} {row} blank x"), got_x, width_in * (x / width));
            near(&format!("{master} {row} blank y"), got_y, height_in * (y / height));
        }
    }
}

/// The handles of the US masters of V4 stand at their places on a page of their scale and by the same shares on a blank page.
#[test]
fn walls_and_doors_handles_stand_at_their_us_places_and_shares() {
    let cases: [Case; 4] = [
        ("walls-shell-structure.door", 30.0, 6.0, [(15.0, -11.733), (30.0, 30.0)]),
        ("walls-shell-structure.by-pass", 60.0, 6.0, [(30.0, -11.733), (46.0, 5.0)]),
        ("walls-shell-structure.wall", 96.0, 4.0, [(48.0, 10.018), (48.0, -11.733)]),
        ("walls-doors-windows.door", 30.0, 6.0, [(15.0, -14.933), (30.0, 30.0)]),
    ];
    for (master, width, height, places) in cases {
        let mut s = blank(Page::Us);
        us_scale(&mut s);
        let dropped = drop_master(&mut s, master);
        let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
        let doc = s.document().unwrap();
        near(&format!("{master} Width"), number(doc, &at, "Width").unwrap(), width);
        near(&format!("{master} Height"), number(doc, &at, "Height").unwrap(), height);
        for (index, (x, y)) in places.into_iter().enumerate() {
            let row = format!("Row_{}", index + 1);
            let (got_x, got_y, _) = handle(&mut s, id, &row);
            near(&format!("{master} {row} x"), got_x, x);
            near(&format!("{master} {row} y"), got_y, y);
        }
        let mut blank = blank(Page::Us);
        let blanked = drop_master(&mut blank, master);
        let (the_at, id) = (blanked.at.clone(), id_of(&blank, &blanked));
        let doc = blank.document().unwrap();
        let width_in = number(doc, &the_at, "Width").unwrap();
        let height_in = number(doc, &the_at, "Height").unwrap();
        for (index, (x, y)) in places.into_iter().enumerate() {
            let row = format!("Row_{}", index + 1);
            let (got_x, got_y, _) = handle(&mut blank, id, &row);
            near(&format!("{master} {row} blank x"), got_x, width_in * (x / width));
            near(&format!("{master} {row} blank y"), got_y, height_in * (y / height));
        }
    }
}

/// A metric Wall drawn 6,000 mm long has its bend handle 1,354.2 mm over the lower edge in the middle; on a blank page the share is the same.
#[test]
fn walls_bend_handle_follows_the_length_of_the_wall() {
    let mut s = blank(Page::Metric);
    metric_scale(&mut s);
    let dropped = drop_master(&mut s, "walls-shell-structure.wall");
    let (_, id) = (dropped.at.clone(), id_of(&s, &dropped));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Width", "formula": "6000 mm"}));
    let (x, y, _) = handle(&mut s, id, "Row_1");
    near("metric Wall 6000 mm bend x", x, 3000.0 / MM_PER_INCH);
    assert!(((y * MM_PER_INCH) - 1354.2).abs() <= 0.05, "metric Wall 6000 mm bend y: {:.4} mm", y * MM_PER_INCH);
    let mut unscaled = blank(Page::Metric);
    let dropped = drop_master(&mut unscaled, "walls-shell-structure.wall");
    let (at, id) = (dropped.at.clone(), id_of(&unscaled, &dropped));
    run(&mut unscaled, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Width", "formula": "60 mm"}));
    let doc = unscaled.document().unwrap();
    let height = number(doc, &at, "Height").unwrap();
    let (_, y, _) = handle(&mut unscaled, id, "Row_1");
    near("blank Wall bend share", y, height * (1354.2 / 100.0));
    // The Wall of the other stencil stands for the same radius: 291.9 mm over its lower edge on a wall 3,000 mm long.
    let mut s = blank(Page::Metric);
    metric_scale(&mut s);
    let dropped = drop_master(&mut s, "walls-doors-windows.wall");
    let id = id_of(&s, &dropped);
    let (x, y, _) = handle(&mut s, id, "Row_1");
    near("Walls, Doors and Windows Wall bend x", x, 1500.0 / MM_PER_INCH);
    assert!(((y * MM_PER_INCH) - 291.9).abs() <= 0.05, "Walls, Doors and Windows Wall bend y: {:.4} mm", y * MM_PER_INCH);
}

/// Every row of `us-handles.tsv` stands where its numbers say on a dropped US shape; a handle that moves the words takes the middle of the text block with it.
#[test]
fn every_us_handles_row_stands_on_a_dropped_us_shape() {
    let mut rows: Vec<(&str, String, f64, bool, f64, f64)> = Vec::new();
    for line in HANDLES.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let [master, handle, x, y] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("a handle row: {line}") };
        let x: f64 = x.parse().unwrap();
        let (text, paper) = match y.strip_suffix("in") {
            Some(text) => (text, true),
            None => (y, false),
        };
        // A row holds its place to the decimals it was written with, so a share stands for half a unit of its last one.
        let places = text.split_once('.').map_or(0, |(_, part)| part.len());
        let held = 0.5 * 10_f64.powi(-i32::try_from(places).unwrap());
        let y: f64 = text.parse().unwrap();
        rows.push((master, format!("Row_{handle}"), x, paper, y, held));
    }
    let masters: Vec<&str> = {
        let mut names = Vec::new();
        for row in &rows {
            if !names.contains(&row.0) {
                names.push(row.0);
            }
        }
        names
    };
    for master in masters {
        let mut s = blank(Page::Us);
        let dropped = drop_master(&mut s, master);
        let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
        let doc = s.document().unwrap();
        let width = number(doc, &at, "Width").unwrap();
        let height = number(doc, &at, "Height").unwrap();
        let mut word_handles = Vec::new();
        for (_, row, x, paper, y, held) in rows.iter().filter(|row| row.0 == master) {
            let (got_x, got_y, tip) = handle(&mut s, id, row);
            near(&format!("{master} {row} x"), got_x, x * width);
            if *paper {
                near(&format!("{master} {row} y"), got_y, *y);
            } else {
                let off = (got_y - y * height).abs();
                assert!(off <= (held * height).max(0.011 / MM_PER_INCH), "{master} {row} y: {got_y} in, want {} in", y * height);
            }
            if tip.eq_ignore_ascii_case("Reposition Text") || tip == "Move Text Block" {
                word_handles.push((row.clone(), got_x, got_y));
            }
        }
        let doc = s.document().unwrap();
        if !word_handles.is_empty()
            && let (Some(pin_x), Some(pin_y)) = (number(doc, &at, "TxtPinX"), number(doc, &at, "TxtPinY"))
        {
            let matched = word_handles.iter().any(|(_, x, y)| ((pin_x - x).abs() * MM_PER_INCH) < 0.02 && ((pin_y - y).abs() * MM_PER_INCH) < 0.02);
            assert!(
                matched,
                "{master}: the text block middle ({}, {}) stands with no words handle {word_handles:?}",
                pin_x * MM_PER_INCH,
                pin_y * MM_PER_INCH
            );
        }
    }
}

/// The two Wire connecters and the Multi urinal have their new metric and US sizes and handles.
#[test]
fn wire_connecters_and_the_multi_urinal_have_their_sizes_and_handles() {
    let cases: [(&str, bool, f64, f64, f64, f64); 6] = [
        ("electrical-telecom.wire-connecter", false, 3000.0, 508.0, 1500.0, -310.44),
        ("electrical-telecom.wire-connecter", true, 2438.4, 609.6, 1219.2, -298.03),
        ("video-surveillance.wire-connecter", false, 3000.0, 500.0, 1500.0, 310.44),
        ("video-surveillance.wire-connecter", true, 2438.4, 609.6, 1219.2, 298.03),
        ("building-core.multi-urinal", false, 610.0, 1524.0, 305.0, -352.78),
        ("building-core.multi-urinal", true, 609.6, 1524.0, 304.8, -338.67),
    ];
    for (master, us, width, height, x, y) in cases {
        let mut s = blank(if us { Page::Us } else { Page::Metric });
        if us {
            us_scale(&mut s);
        } else {
            metric_scale(&mut s);
        }
        let dropped = drop_master(&mut s, master);
        let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
        let doc = s.document().unwrap();
        near(&format!("{master} {} Width", if us { "US" } else { "metric" }), number(doc, &at, "Width").unwrap(), width / MM_PER_INCH);
        near(&format!("{master} {} Height", if us { "US" } else { "metric" }), number(doc, &at, "Height").unwrap(), height / MM_PER_INCH);
        let (got_x, got_y, _) = handle(&mut s, id, "Row_1");
        near(&format!("{master} {} handle x", if us { "US" } else { "metric" }), got_x, x / MM_PER_INCH);
        near(&format!("{master} {} handle y", if us { "US" } else { "metric" }), got_y, y / MM_PER_INCH);
    }
}

/// A US By-pass door resized to double width and one on a wall twice as thick put their handles where their formulas put them.
#[test]
fn walls_us_by_pass_handles_follow_their_resize_formulas() {
    let mut s = blank(Page::Us);
    us_scale(&mut s);
    let dropped = drop_master(&mut s, "walls-shell-structure.by-pass");
    let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 4.0, "y": 5.5, "width": 120.0 / 96.0, "height": 6.0 / 96.0}));
    let doc = s.document().unwrap();
    let height = number(doc, &at, "Height").unwrap();
    assert!(((height - 6.0).abs() * MM_PER_INCH) <= 0.01, "double width height: {height}");
    let (one_x, one_y, _) = handle(&mut s, id, "Row_1");
    let (two_x, two_y, _) = handle(&mut s, id, "Row_2");
    near("double width Row_1 x", one_x, 0.5 * 60.0);
    near("double width Row_1 y", one_y, -1.955556 * 6.0);
    near("double width Row_2 x", two_x, 120.0 - 0.5 * (60.0 - 2.0));
    near("double width Row_2 y", two_y, 3.0 + 2.0);
    let doc = s.document().unwrap();
    if let (Some(pin_x), Some(pin_y)) = (number(doc, &at, "TxtPinX"), number(doc, &at, "TxtPinY")) {
        near("double width text pin x", pin_x, one_x);
        near("double width text pin y", pin_y, one_y);
    }
    let mut s = blank(Page::Us);
    us_scale(&mut s);
    let dropped = drop_master(&mut s, "walls-shell-structure.by-pass");
    let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
    run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 4.0, "y": 5.5, "width": 60.0 / 96.0, "height": 12.0 / 96.0}));
    let doc = s.document().unwrap();
    let width = number(doc, &at, "Width").unwrap();
    let height = number(doc, &at, "Height").unwrap();
    let (one_x, one_y, _) = handle(&mut s, id, "Row_1");
    let (two_x, two_y, _) = handle(&mut s, id, "Row_2");
    near("double thickness Row_1 x", one_x, 0.5 * width);
    near("double thickness Row_1 y", one_y, -1.955556 * 6.0);
    near("double thickness Row_2 x", two_x, width - 0.5 * (0.5 * width - 2.0));
    near("double thickness Row_2 y", two_y, 0.5 * height + 2.0);
    let doc = s.document().unwrap();
    if let (Some(pin_x), Some(pin_y)) = (number(doc, &at, "TxtPinX"), number(doc, &at, "TxtPinY")) {
        near("double thickness text pin x", pin_x, one_x);
        near("double thickness text pin y", pin_y, one_y);
    }
}

/// Saved as `.vsdx`, `.odg` and `.diacraft` and opened again, the US handle places are the same.
#[test]
fn us_handles_keep_their_places_through_each_format() {
    use crate::support::odg_build::Dir;
    for extension in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let mut s = blank(Page::Us);
        us_scale(&mut s);
        let dropped = drop_master(&mut s, "walls-shell-structure.by-pass");
        let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
        let before = ["Row_1", "Row_2"].map(|row| {
            let (x, y, tip) = handle(&mut s, id, row);
            (row, x, y, tip)
        });
        let doc = s.document().unwrap();
        let pins = [number(doc, &at, "TxtPinX"), number(doc, &at, "TxtPinY")];
        let path = dir.path(&format!("x.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut read = Session::isolated();
        run(&mut read, "file.open", json!({"path": path}));
        let page = read.document().unwrap().pages.get(0).unwrap().id;
        let shape = read.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        let at = read.document().unwrap().find_shape(Owner::Page(page), shape).unwrap();
        for (row, x, y, tip) in before {
            let (got_x, got_y, got_tip) = handle(&mut read, shape, row);
            assert!(
                ((got_x - x).abs() * MM_PER_INCH) < 0.01 && ((got_y - y).abs() * MM_PER_INCH) < 0.01,
                "{extension} {row}: ({got_x}, {got_y}) not ({x}, {y})"
            );
            assert_eq!(got_tip, tip, "{extension} {row} tip");
        }
        let doc = read.document().unwrap();
        let after_pins = [number(doc, &at, "TxtPinX"), number(doc, &at, "TxtPinY")];
        assert_eq!(pins, after_pins, "{extension} text pin");
    }
}

/// A Pilaster of another stencil and a chair, which have no row in `us-handles.tsv`, keep their handles by the rules.
#[test]
fn walls_pilaster_and_a_chair_keep_the_handles_that_have_no_row() {
    let mut s = blank(Page::Us);
    us_scale(&mut s);
    let dropped = drop_master(&mut s, "walls-doors-windows.pilaster");
    let (at, id) = (dropped.at.clone(), id_of(&s, &dropped));
    let doc = s.document().unwrap();
    let width = number(doc, &at, "Width").unwrap();
    let height = number(doc, &at, "Height").unwrap();
    let (x, y, _) = handle(&mut s, id, "Row_1");
    let ratio = (3.0 / MM_PER_INCH) / (12.0 / 96.0);
    near("pilaster x", x, 0.5 * width);
    near("pilaster y", y, height * (1.0 + (2.317 - 1.0) * ratio));
    let mut half = blank(Page::Us);
    us_scale(&mut half);
    let dropped = drop_master(&mut half, "furniture.chair");
    let (at, id) = (dropped.at.clone(), id_of(&half, &dropped));
    let doc = half.document().unwrap();
    let width = number(doc, &at, "Width").unwrap();
    let height = number(doc, &at, "Height").unwrap();
    let (x, y, _) = handle(&mut half, id, "Row_1");
    let ratio = (5.33 / MM_PER_INCH) / (21.0 / 96.0);
    near("chair text x", x, 0.5 * width);
    near("chair text y", y, -0.397 * ratio * height);
}

/// Sets the cell `cell` of shape `id` of page 1 to `formula`.
pub(super) fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
}

/// A blank drawing of `page` at the scale of its floor plans.
pub(super) fn plan(page: Page) -> Session {
    let mut s = blank(page);
    match page {
        Page::Metric => metric_scale(&mut s),
        Page::Us => us_scale(&mut s),
    }
    s
}

/// A US wall drawn longer bends higher, at a radius of 10 ft, and a metric Door on a wall of 100 mm keeps its second handle as high as its leaf is wide.
#[test]
fn walls_and_doors_handles_follow_a_new_size() {
    for master in [
        "walls-shell-structure.wall",
        "walls-shell-structure.exterior-wall",
        "walls-shell-structure.curved-wall",
        "walls-doors-windows.wall",
        "walls-doors-windows.curved-wall",
    ] {
        let mut s = plan(Page::Us);
        let dropped = drop_master(&mut s, master);
        let id = id_of(&s, &dropped);
        set(&mut s, id, "Width", "192 in");
        let (x, y, _) = handle(&mut s, id, "Row_1");
        near(&format!("{master} 192 in bend x"), x, 96.0);
        near(&format!("{master} 192 in bend y"), y, 48.0);
    }
    let mut s = plan(Page::Metric);
    let wall = drop_shape(&mut s, "walls-shell-structure.wall", 4.0, 4.0);
    let door = drop_shape(&mut s, "walls-shell-structure.door", 4.0, 4.0);
    assert_ne!(wall, door);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), door).unwrap();
    near("the thickness a Door takes", number(doc, &at, "Height").unwrap(), 100.0 / MM_PER_INCH);
    let (x, y, _) = handle(&mut s, door, "Row_2");
    near("Door on a 100 mm Wall x", x, 900.0 / MM_PER_INCH);
    near("Door on a 100 mm Wall y", y, 900.0 / MM_PER_INCH);
}

#[test]
fn doors_second_handles_follow_the_width_and_the_thickness() {
    let one: Leaf = |w, _, _, _| (w, w);
    let two: Leaf = |w, _, _, _| (w, 0.5 * w);
    let sliding: Leaf = |w, t, l, _| (w - 0.5 * (0.5 * w - l), 0.5 * t + l);
    let doors: [(&str, Leaf); 15] = [
        ("walls-shell-structure.door", one),
        ("walls-shell-structure.double-hung", one),
        ("walls-doors-windows.door", one),
        ("walls-shell-structure.double", two),
        ("walls-shell-structure.opposing", two),
        ("walls-shell-structure.uneven", two),
        ("walls-doors-windows.double-door", two),
        ("walls-shell-structure.revolving", |w, t, _, _| (0.75 * w, 0.5 * t + 0.25 * w)),
        ("walls-shell-structure.by-pass", sliding),
        ("walls-shell-structure.sliding-glass", sliding),
        ("walls-shell-structure.bi-fold", |w, t, l, _| (w - 0.5 * (w - 2.0 * l), t)),
        ("walls-shell-structure.double-bi-fold", |w, t, l, _| (0.5 * w - 0.5 * (0.5 * w - 2.0 * l), t)),
        ("walls-shell-structure.overhead-door", |w, t, _, h| (w, t + 0.5 * h)),
        ("walls-shell-structure.pocket", |w, t, _, _| (0.5 * w, 0.5 * t)),
        ("walls-shell-structure.double-pocket", |w, t, _, _| (0.25 * w, 0.5 * t)),
    ];
    for (page, width, thickness, leaf, height) in
        [(Page::Metric, 2000.0 / MM_PER_INCH, 100.0 / MM_PER_INCH, 50.0 / MM_PER_INCH, 2100.0 / MM_PER_INCH), (Page::Us, 80.0, 4.0, 2.0, 80.0)]
    {
        for (master, place) in doors {
            let mut s = plan(page);
            let dropped = drop_master(&mut s, master);
            let id = id_of(&s, &dropped);
            set(&mut s, id, "Width", &format!("{width} in"));
            set(&mut s, id, "Height", &format!("{thickness} in"));
            let (x, y, _) = handle(&mut s, id, "Row_2");
            let (want_x, want_y) = place(width, thickness, leaf, height);
            near(&format!("{master} {} x", page.word()), x, want_x);
            near(&format!("{master} {} y", page.word()), y, want_y);
        }
    }
}

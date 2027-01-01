//! Copy, cut and duplicate of one part of a grouped stencil shape (`docs/commands/clipboard.md` "A part of a master's shape"): what a paste makes is one shape of the size,
//! the look and the words that the part had, with every cell its master gave it, and no master.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, ForeignData, Media, Owner, Resolver, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::draw::layers::{read_layers, shape_layers};
use diacraft_engine::draw::{shape_corners, text_view};
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, paste_step};
use crate::io::across::across::png;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

/// The cells that say how big a shape is and what it looks like, read as the calculation resolves them.
const LOOK: [&str; 15] = [
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FlipX",
    "FlipY",
    "FillForegnd",
    "FillBkgnd",
    "FillPattern",
    "LineColor",
    "LinePattern",
    "LineWeight",
    "Rounding",
    "VerticalAlign",
];

/// The parts the tests copy: a master of a stencil, and the places of the part among the members, outermost first.
const PARTS: [(&str, &[usize]); 8] = [
    ("orgchart.manager", &[0]),
    ("orgchart.manager", &[0, 0]),
    ("orgchart.manager", &[1]),
    ("orgchart-compact.manager", &[0]),
    ("charting.Bar graph 1", &[1]),
    ("statistical-infographic.Vertical Bar", &[0]),
    ("wireframe-web-containers.Container", &[0]),
    ("wireframe-web-containers.Container", &[1]),
];

/// A geometry row: its section, its name, and its cells with what they read.
type Row = (Option<u32>, String, Vec<(String, String)>);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

fn at(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on page 1"))
}

fn shape(d: &Document, id: u32) -> &Shape {
    d.shape(&at(d, id)).unwrap()
}

fn members(s: &mut Session, group: u32) -> Vec<u32> {
    let answer = run(s, "shape.members", json!({"id": group}));
    answer["members"].as_array().unwrap().iter().map(|m| u32::try_from(m["id"].as_u64().unwrap()).unwrap()).collect()
}

/// The part that `places` names below the shape `group`: its place among the members, then among its own.
fn part_of(s: &mut Session, group: u32, places: &[usize]) -> u32 {
    places.iter().fold(group, |id, place| members(s, id)[*place])
}

/// Drops `master` and gives the part of it at `places`.
fn dropped(master: &str, places: &[usize]) -> (Session, u32, u32) {
    let mut s = blank_session();
    let group = drop_shape(&mut s, master, 4.0, 5.0);
    let part = part_of(&mut s, group, places);
    (s, group, part)
}

fn ids_of(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn paste(s: &mut Session) -> u32 {
    let ids = ids_of(&run(s, "edit.paste", json!({})));
    assert_eq!(ids.len(), 1, "one shape: {ids:?}");
    ids[0]
}

/// Whether the shape and all inside it are shapes of their own: no master, no master shape, no deleted-member marker.
fn plain(shape: &Shape) -> bool {
    !shape.del && shape.master.is_none() && shape.master_shape.is_none() && shape.children.iter().all(|child| plain(child))
}

/// The cells of [`LOOK`] that the shape reads, each as its text, or as its number to six places.
fn look(d: &Document, id: u32) -> Vec<(&'static str, Option<String>)> {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(at(d, id));
    LOOK.iter()
        .map(|name| {
            let found = res.resolve(&sheet, &CellAddr::direct(name));
            let value = found.and_then(|f| f.value.cell.and_then(|c| c.value.clone()));
            (*name, value.map(|v| v.number().map_or_else(|| v.text().to_ascii_lowercase(), |n| format!("{n:.6}"))))
        })
        .collect()
}

/// Every `Geometry` row the shape draws, with the numbers its cells read.
fn geometry(d: &Document, id: u32) -> Vec<Row> {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(at(d, id));
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let cells = row
                .cells
                .iter()
                .filter_map(|(name, found)| {
                    let value = found.value.cell.and_then(|c| c.value.as_ref())?;
                    Some((name.as_str().to_owned(), value.number().map_or_else(|| value.text().to_owned(), |n| format!("{n:.6}"))))
                })
                .collect();
            out.push((key.ix, format!("{:?}", row.key), cells));
        }
    }
    out
}

/// The corners of the copy `copy` are those of `part` (read on the drawing as it was), a step right and down.
fn assert_stepped(what: &str, was: &Document, part: u32, now: &Document, copy: u32) {
    let step = paste_step(was, 1);
    let (old, new) = (shape_corners(was, 1, part).unwrap(), shape_corners(now, 1, copy).unwrap());
    for (a, b) in old.iter().zip(&new) {
        assert!(near(a.0 + step, b.0) && near(a.1 - step, b.1), "{what}: corners {old:?} against {new:?}");
    }
}

/// The corners of the copy `copy` are those of `part` (read on the drawing as it was), at the same place.
fn assert_at_place(what: &str, was: &Document, part: u32, now: &Document, copy: u32) {
    let (old, new) = (shape_corners(was, 1, part).unwrap(), shape_corners(now, 1, copy).unwrap());
    for (a, b) in old.iter().zip(&new) {
        assert!(near(a.0, b.0) && near(a.1, b.1), "{what}: corners {old:?} against {new:?}");
    }
}

fn shown_fields(d: &Document, id: u32) -> Vec<String> {
    text_view(d, 1, id).map(|v| v.fields.into_iter().map(|f| f.text).collect()).unwrap_or_default()
}

#[test]
fn a_part_of_each_kind_of_group_is_pasted_as_a_shape_of_its_own_with_the_size_and_look_it_had() {
    for (master, places) in PARTS {
        let what = format!("{master} {places:?}");
        let (mut s, _, part) = dropped(master, places);
        let was = doc(&s).clone();
        let before = snapshot(&s);
        assert_eq!(run(&mut s, "edit.copy", json!({"ids": [part]}))["copied"], json!(1), "{what}");
        assert_eq!(snapshot(&s).document, before.document, "{what}: a copy leaves the drawing as it was");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps, "{what}: a copy is no step");
        let copy = paste(&mut s);
        let d = doc(&s);
        assert!(d.page(1).unwrap().shapes.iter().any(|sh| sh.id == copy), "{what}: a shape of the page");
        assert!(plain(shape(d, copy)), "{what}: no master anywhere in it");
        assert_stepped(&what, &was, part, d, copy);
        assert_eq!(look(d, copy), look(&was, part), "{what}: size and look");
        assert_eq!(geometry(d, copy), geometry(&was, part), "{what}: geometry");
        assert_eq!(shape(d, copy).children.len(), shape(&was, part).children.iter().filter(|c| !c.del).count(), "{what}: all inside it");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_paste_of_a_part_is_one_step_that_undo_takes_back() {
    let (mut s, _, part) = dropped("orgchart.manager", &[1]);
    let before = snapshot(&s);
    run(&mut s, "edit.copy", json!({"ids": [part]}));
    paste(&mut s);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn the_picture_box_of_a_position_keeps_its_picture_and_its_box() {
    let dir = Dir::new();
    let file = dir.write("face.png", &png(90));
    let (mut s, group, frame) = dropped("orgchart.manager", &[1]);
    run(&mut s, "orgchart.picture_set", json!({"id": group, "path": file}));
    let was = doc(&s).clone();
    let held = shape(&was, frame).foreign.as_ref().and_then(|f| f.picture.clone()).expect("the frame holds the picture");
    run(&mut s, "edit.copy", json!({"ids": [frame]}));
    let copy = paste(&mut s);
    let pictured = |d: &Document, id: u32| {
        let sh = shape(d, id);
        let data = sh.foreign.as_ref().expect("a picture");
        assert_eq!(data.picture.as_ref().expect("its bytes").bytes, held.bytes);
        assert_eq!(sh.kind, ShapeType::Foreign);
    };
    let d = doc(&s);
    pictured(d, copy);
    assert!(shape(d, copy).foreign.as_ref().unwrap().rel_id.is_none(), "the relationship of the part stays with the part");
    assert!(plain(shape(d, copy)));
    assert_stepped("picture box", &was, frame, d, copy);
    let image = |d: &Document, id: u32| ["ImgWidth", "ImgHeight", "ImgOffsetX", "ImgOffsetY"].map(|c| crate::draw::shapes::edit::num(d, id, c));
    assert_eq!(image(d, copy), image(&was, frame), "the box of the picture");
    let path = dir.path("copy.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    pictured(doc(&back), copy);
    assert!(plain(shape(doc(&back), copy)));
}

#[test]
fn a_part_with_a_picture_that_only_its_master_holds_takes_it_along() {
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&png(40)[..]) };
    let picture = ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() };
    let boxed = |id: u32, x: &str| {
        let sized = ShapeBuilder::new(id).cell("Width", "1").cell("Height", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5");
        sized.cell("PinX", x).cell("PinY", "0.5")
    };
    let group = ShapeBuilder::new(1).group().cell("Width", "2").cell("Height", "1").cell("LocPinX", "1").cell("LocPinY", "0.5");
    let group = group.cell("PinX", "1").cell("PinY", "0.5").child(boxed(2, "0.5")).child(boxed(3, "1.5").foreign(picture));
    let instance = ShapeBuilder::new(10).master(1).group().cell("PinX", "4").cell("PinY", "4").child(ShapeBuilder::new(11).master_shape(2));
    let instance = instance.child(ShapeBuilder::new(12).master_shape(3).kind(ShapeType::Foreign));
    let master = MasterBuilder::new().name("Framed").shape(group);
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build());
    run(&mut s, "edit.copy", json!({"ids": [12]}));
    let copy = paste(&mut s);
    let data = shape(doc(&s), copy).foreign.clone().expect("the picture came with the part");
    assert_eq!(&*data.picture.as_ref().unwrap().bytes, &png(40)[..]);
}

#[test]
fn the_words_and_the_fields_of_a_part_stay_as_they_were_drawn() {
    let (mut s, group, name) = dropped("orgchart.manager", &[0, 0]);
    run(&mut s, "shapedata.set", json!({"id": group, "row": "Name", "value": "Ada"}));
    assert_eq!(shown_fields(doc(&s), name), ["Ada"]);
    run(&mut s, "edit.copy", json!({"ids": [name]}));
    let copy = paste(&mut s);
    assert_eq!(shown_fields(doc(&s), copy), ["Ada"]);
    // The field named the position's data: the copy has no tie to it, so it keeps what it showed.
    run(&mut s, "shapedata.set", json!({"id": group, "row": "Name", "value": "Bo"}));
    assert_eq!(shown_fields(doc(&s), name), ["Bo"]);
    assert_eq!(shown_fields(doc(&s), copy), ["Ada"]);
}

/// The master "Trio": the group 1 of 3 by 1 with the boxes 5 and 6, where the height of 5 follows the group and the width of 6 follows 5; and an instance of it, the group 10 with the members 11 and 12.
fn trio() -> Session {
    let sized = |id: u32, x: &str| {
        let part = ShapeBuilder::new(id).cell("Width", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5");
        part.cell("PinX", x).cell("PinY", "0.5")
    };
    let first = sized(5, "0.5").formula("Height", "Sheet.1!Height*0.5", "0.5");
    let second = sized(6, "1.75").cell("Height", "1").formula("Width", "Sheet.5!Width*1.5", "1.5");
    let group = ShapeBuilder::new(1).group().cell("Width", "3").cell("Height", "1").cell("LocPinX", "1.5").cell("LocPinY", "0.5");
    let master = MasterBuilder::new().name("Trio").shape(group.cell("PinX", "1.5").cell("PinY", "0.5").child(first).child(second));
    let instance = ShapeBuilder::new(10).master(1).group().cell("PinX", "4").cell("PinY", "4");
    let instance = instance.child(ShapeBuilder::new(11).master_shape(5)).child(ShapeBuilder::new(12).master_shape(6));
    session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build())
}

fn formula(d: &Document, id: u32, cell: &str) -> Option<String> {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at(d, id)), &CellAddr::direct(cell))?;
    found.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned)
}

#[test]
fn formulas_that_name_the_group_or_a_part_not_copied_are_values_and_those_between_copied_parts_follow() {
    let num = crate::draw::shapes::edit::num;
    let mut s = trio();
    run(&mut s, "edit.copy", json!({"ids": [11, 12]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    let [a, b] = ids[..] else { panic!("two shapes: {ids:?}") };
    assert_eq!(formula(doc(&s), a, "Height"), None, "it named the group");
    assert!(near(num(doc(&s), a, "Height"), 0.5));
    assert_eq!(formula(doc(&s), b, "Width").as_deref(), Some(format!("Sheet.{a}!Width*1.5").as_str()), "it named a part copied with it");
    let mut s = trio();
    run(&mut s, "edit.copy", json!({"ids": [12]}));
    let alone = paste(&mut s);
    assert_eq!(formula(doc(&s), alone, "Width"), None, "it named a part not copied");
    assert!(near(num(doc(&s), alone, "Width"), 1.5));
    check_session(&s).unwrap();
}

#[test]
fn several_parts_of_a_group_and_a_whole_shape_beside_them_are_each_copied_as_they_are() {
    let (mut s, group, first) = dropped("charting.Bar graph 1", &[1]);
    let second = members(&mut s, group)[2];
    let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let was = doc(&s).clone();
    run(&mut s, "edit.copy", json!({"ids": [first, second, beside]}));
    let ids = ids_of(&run(&mut s, "edit.paste", json!({})));
    let [a, b, c] = ids[..] else { panic!("three shapes: {ids:?}") };
    let d = doc(&s);
    for (part, copy) in [(first, a), (second, b), (beside, c)] {
        assert_stepped("several", &was, part, d, copy);
        assert_eq!(look(d, copy), look(&was, part), "{part}");
    }
    assert!(plain(shape(d, a)) && plain(shape(d, b)));
    assert_eq!(shape(d, c).master, shape(&was, beside).master, "a whole shape keeps its master");
    check_session(&s).unwrap();
}

#[test]
fn a_part_is_on_the_layers_it_was_on() {
    let (mut s, _, part) = dropped("charting.Bar graph 1", &[1]);
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [part], "layers": ["Held"]}));
    run(&mut s, "edit.copy", json!({"ids": [part]}));
    let copy = paste(&mut s);
    let d = doc(&s);
    let table = read_layers(d, 1).unwrap();
    let names: Vec<&str> = shape_layers(shape(d, copy)).iter().filter_map(|ix| table.iter().find(|l| l.ix == *ix).map(|l| l.name.as_str())).collect();
    assert_eq!(names, ["Held"]);
}

#[test]
fn a_part_that_delete_takes_out_is_cut_in_one_step() {
    let (mut s, group, part) = dropped("wireframe-web-containers.Container", &[0]);
    let was = doc(&s).clone();
    let before = snapshot(&s);
    assert_eq!(run(&mut s, "edit.cut", json!({"ids": [part]}))["cut"], json!(1));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    assert!(!members(&mut s, group).contains(&part), "the group shows it no more");
    let cut_state = shape(doc(&s), group).children.iter().filter(|m| m.del).count();
    assert_eq!(cut_state, 1, "a marker keeps the master from giving it again");
    let copy = paste(&mut s);
    let d = doc(&s);
    assert!(plain(shape(d, copy)));
    assert_at_place("cut", &was, part, d, copy);
    assert_eq!(look(d, copy), look(&was, part));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    check_session(&s).unwrap();
}

#[test]
fn a_part_that_its_locks_keep_is_copied_by_a_cut_and_stays() {
    for (master, places) in [("orgchart.manager", &[0][..]), ("orgchart.manager", &[1]), ("charting.Bar graph 1", &[1])] {
        let (mut s, _, part) = dropped(master, places);
        let was = doc(&s).clone();
        let before = snapshot(&s);
        let answer = run(&mut s, "edit.cut", json!({"ids": [part]}));
        assert_eq!((answer["cut"].clone(), answer["copied"].clone()), (json!(0), json!(1)), "{master}: {answer}");
        assert_eq!(answer["locked"], json!([part]), "{master}: {answer}");
        assert!(answer["says"].as_str().is_some_and(|words| !words.is_empty()), "{master}: {answer}");
        assert_eq!(snapshot(&s).document, before.document, "{master}: nothing is taken off");
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps, "{master}: no step");
        let copy = paste(&mut s);
        assert_stepped(master, &was, part, doc(&s), copy);
        assert!(plain(shape(doc(&s), copy)));
    }
}

#[test]
fn duplicate_makes_a_shape_of_its_own_of_a_part() {
    let (mut s, _, part) = dropped("charting.Bar graph 1", &[1]);
    let was = doc(&s).clone();
    let ids = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [part]})));
    let [copy] = ids[..] else { panic!("one shape: {ids:?}") };
    let d = doc(&s);
    assert!(plain(shape(d, copy)));
    assert_stepped("duplicate", &was, part, d, copy);
    assert_eq!(look(d, copy), look(&was, part));
    check_session(&s).unwrap();
}

#[test]
fn a_part_is_pasted_in_another_drawing_with_no_master_brought_along() {
    let (mut s, _, part) = dropped("orgchart.manager", &[0]);
    let was = doc(&s).clone();
    run(&mut s, "edit.copy", json!({"ids": [part]}));
    let made = s.clipboard_fragment().expect("the copy is written").expect("the clipboard holds shapes");
    let mut dest = blank_session();
    dest.receive_clipboard(ClipboardOffer::Shapes(&made.fragment)).expect("the shapes are read");
    let copy = paste(&mut dest);
    let d = doc(&dest);
    assert!(d.masters.is_empty(), "no master is brought: {}", d.masters.len());
    assert!(plain(shape(d, copy)));
    assert_eq!(look(d, copy), look(&was, part));
    assert_eq!(shape(d, copy).children.len(), shape(&was, part).children.len());
    check_session(&dest).unwrap();
}

#[test]
fn a_vsdx_keeps_the_pasted_part_as_it_was() {
    let dir = Dir::new();
    let (mut s, _, part) = dropped("orgchart.manager", &[0]);
    let was = doc(&s).clone();
    run(&mut s, "edit.copy", json!({"ids": [part]}));
    let copy = paste(&mut s);
    let path = dir.path("part.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    let d = doc(&back);
    assert!(plain(shape(d, copy)));
    assert_stepped("round trip", &was, part, d, copy);
    assert_eq!(look(d, copy), look(&was, part));
    assert_eq!(geometry(d, copy), geometry(&was, part));
}

/// V15 of the clipboard's rules: the master is a group 2 by 1 with a box as wide as the group and, in front of it, a bar at its left side that is as high as the group, filled and saying `Bar`; the
/// instance 10 with the members 11 and 12 is sized to 4 by 3. `locked` gives the bar `LockDelete`.
fn stretched_bar(locked: bool) -> Session {
    let group = ShapeBuilder::new(5).group().cell("Width", "2").cell("Height", "1").formula("LocPinX", "Width*0.5", "1");
    let group = group.formula("LocPinY", "Height*0.5", "0.5").cell("PinX", "1").cell("PinY", "0.5");
    let boxed = ShapeBuilder::new(6).formula("Width", "Sheet.5!Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5");
    let boxed = boxed.cell("LocPinX", "1").cell("LocPinY", "0.5");
    let bar = ShapeBuilder::new(7).cell("Width", "0.5").formula("Height", "Sheet.5!Height*1", "1").cell("PinX", "0.25").cell("PinY", "0.5");
    let bar = bar.formula("LocPinX", "Width*0.5", "0.25").formula("LocPinY", "Height*0.5", "0.5").text("Bar");
    let bar = bar.formula("FillForegnd", "RGB(200,30,30)", "#c81e1e").cell("FillPattern", "1");
    let bar = if locked { bar.cell("LockDelete", "1") } else { bar };
    let master = MasterBuilder::new().name("Barred").shape(group.child(boxed).child(bar));
    let instance = ShapeBuilder::new(10).master(1).group().cell("PinX", "4").cell("PinY", "4");
    let instance = instance.child(ShapeBuilder::new(11).master_shape(6)).child(ShapeBuilder::new(12).master_shape(7));
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build());
    run(&mut s, "shape.resize", json!({"id": 10, "x": 3.0, "y": 3.5, "width": 4.0, "height": 3.0}));
    assert!(near(crate::draw::shapes::edit::num(doc(&s), 12, "Height"), 3.0), "the bar follows its group");
    s
}

/// The one shape of `dest` is the bar as it was in its stretched group: 3 high, filled, saying `Bar`, with no master.
fn assert_the_bar(dest: &Session, copy: u32) {
    let d = doc(dest);
    assert!(plain(shape(d, copy)));
    assert!(near(crate::draw::shapes::edit::num(d, copy, "Height"), 3.0));
    assert_eq!(formula(d, copy, "Height"), None, "a number");
    assert!(look(d, copy).iter().any(|(name, value)| *name == "FillForegnd" && value.as_deref() == Some("#c81e1e")));
    assert_eq!(text_view(d, 1, copy).map(|v| v.chars), Some("Bar".to_owned()));
}

#[test]
fn a_part_of_a_stretched_group_is_pasted_in_a_new_drawing_as_high_as_it_was() {
    let mut s = stretched_bar(false);
    let before = snapshot(&s);
    run(&mut s, "edit.copy", json!({"ids": [12]}));
    assert_eq!(snapshot(&s).document, before.document, "the instance is as it was");
    let made = s.clipboard_fragment().expect("the copy is written").expect("the clipboard holds shapes");
    let mut dest = blank_session();
    dest.receive_clipboard(ClipboardOffer::Shapes(&made.fragment)).expect("the shapes are read");
    let copy = paste(&mut dest);
    assert_the_bar(&dest, copy);
}

#[test]
fn a_cut_of_a_locked_part_of_a_stretched_group_leaves_it_and_gives_the_same_shape_on_paste() {
    let mut s = stretched_bar(true);
    let before = snapshot(&s);
    let answer = run(&mut s, "edit.cut", json!({"ids": [12]}));
    assert_eq!((answer["cut"].clone(), answer["locked"].clone()), (json!(0), json!([12])), "{answer}");
    assert_eq!(snapshot(&s).document, before.document);
    let copy = paste(&mut s);
    assert_the_bar(&s, copy);
}

#[test]
fn a_part_of_a_turned_and_flipped_group_draws_as_it_did() {
    let mut s = stretched_bar(false);
    run(&mut s, "shape.rotate", json!({"ids": [10], "by": 30}));
    run(&mut s, "shape.flip", json!({"ids": [10], "axis": "horizontal"}));
    let was = doc(&s).clone();
    run(&mut s, "edit.copy", json!({"ids": [12]}));
    let copy = paste(&mut s);
    assert_stepped("turned and flipped", &was, 12, doc(&s), copy);
    check_session(&s).unwrap();
}

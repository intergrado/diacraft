//! The filled diamond of a `.drawio` file: it opens as DiaCraft's own filled diamond, the hidden master `line-end.filled-diamond` named by
//! `USE` in `BeginArrow` or `EndArrow`, and a save writes it back as a filled diamond. A hollow one stays line end 22. The size class of a diamond follows the lengths the two
//! programs give a diamond, not those of a triangle.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::{ClipboardOffer, Received};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile, plain_page};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const DIAMOND_MASTER: &str = "Filled Diamond";

/// The stroke widths, px, that the lengths of the two diamonds are compared at.
const WIDTHS: [u32; 5] = [1, 2, 3, 5, 8];
/// The base of the size classes 0 to 5, inches.
const BASES: [f64; 6] = [0.02, 0.025, 0.035, 0.045, 0.055, 0.125];

/// A free connector `id` with `style`, `y` px down.
fn edge(id: &str, style: &str, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"40\" y=\"{y}\" as=\"sourcePoint\"/><mxPoint x=\"240\" y=\"{y}\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

/// A session that has opened the page of `cells`, the folder of its file, and the result of the open.
fn opened(cells: &str) -> (Session, Dir, Value) {
    let dir = Dir::new();
    let path = dir.write("ends.drawio", mxfile(&[plain_page("Page-1", cells)]).as_bytes());
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    (s, dir, answer)
}

/// The connectors of the first page, in drawing order (a member of a group after its group).
fn connectors(d: &Document) -> Vec<u32> {
    fn walk(list: &diacraft_doc::ShapeList, out: &mut Vec<u32>) {
        for shape in list.iter() {
            if shape.sheet.cell("BeginX").is_some() {
                out.push(shape.id);
            }
            walk(&shape.children, out);
        }
    }
    let mut out = Vec::new();
    walk(&d.pages.iter().next().unwrap().shapes, &mut out);
    out
}

/// The formula and the number of the cell `name` of the shape `id` as the drawing reads it.
fn end(d: &Document, id: u32, name: &str) -> (String, f64) {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(d.pages.iter().next().unwrap().id), id).unwrap();
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).unwrap();
    let formula = found.formula.cell.and_then(|c| c.formula.text()).unwrap_or_default().to_owned();
    let number = found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
    (formula, number)
}

fn number(d: &Document, id: u32, name: &str) -> f64 {
    end(d, id, name).1
}

/// The masters of the drawing named as the filled diamond is.
fn diamonds(d: &Document) -> usize {
    d.masters.iter().filter(|m| m.name_u.as_deref() == Some(DIAMOND_MASTER)).count()
}

/// The end `name` of the shape `id` is the drawing's filled diamond.
#[track_caller]
fn is_filled(d: &Document, id: u32, name: &str) {
    let (formula, value) = end(d, id, name);
    assert_eq!((formula.as_str(), value), ("USE(\"Filled Diamond\")", 254.0), "{name} of shape {id}");
}

fn note_count(answer: &Value, class: &str) -> u64 {
    let notes = answer["imported"]["notes"].as_array().cloned().unwrap_or_default();
    notes.iter().find(|n| n["class"] == class).map_or(0, |n| n["count"].as_u64().unwrap())
}

#[test]
fn a_filled_diamond_of_a_file_is_diacrafts_own_end_and_the_drawing_holds_its_master_once() {
    let group = "<mxCell id=\"g\" value=\"\" style=\"group\" vertex=\"1\" connectable=\"0\" parent=\"1\"><mxGeometry x=\"0\" y=\"200\" width=\"300\" height=\"40\" as=\"geometry\"/></mxCell>";
    let inside = edge("in", "endArrow=diamond;endFill=1;", 20.0).replace("parent=\"1\"", "parent=\"g\"");
    let cells = [
        edge("a", "endArrow=diamond;endFill=1;", 40.0),
        edge("b", "endArrow=diamond;", 80.0),
        edge("c", "startArrow=diamondThin;startFill=1;endArrow=none;strokeColor=#CC0000;", 120.0),
        group.to_owned(),
        inside,
    ]
    .concat();
    let (s, _dir, answer) = opened(&cells);
    let d = doc(&s);
    let ids = connectors(d);
    assert_eq!(ids.len(), 4);
    is_filled(d, ids[0], "EndArrow");
    is_filled(d, ids[1], "EndArrow");
    is_filled(d, ids[2], "BeginArrow");
    is_filled(d, ids[3], "EndArrow");
    assert_eq!(number(d, ids[2], "EndArrow"), 0.0, "no mark at the other end");
    assert_eq!(diamonds(d), 1);
    assert_eq!(note_count(&answer, "drawio_arrow_approximated"), 0);
}

#[test]
fn a_hollow_diamond_stays_line_end_22_and_no_master_is_brought() {
    let (s, _dir, answer) = opened(&edge("a", "endArrow=diamond;endFill=0;endSize=6;strokeWidth=1;", 40.0));
    let d = doc(&s);
    let id = connectors(d)[0];
    assert_eq!((number(d, id, "EndArrow"), number(d, id, "EndArrowSize")), (22.0, 0.0));
    assert_eq!(diamonds(d), 0);
    assert_eq!(note_count(&answer, "drawio_arrow_approximated"), 0);
}

/// The smallest class stands for every size a file has there, draw.io's own 6 px among them, so a save says no size and draw.io draws the diamond at its own.
#[test]
fn a_diamond_of_the_smallest_class_is_saved_with_no_size() {
    let cells = [edge("a", "endArrow=diamond;endFill=0;", 40.0), edge("b", "endArrow=diamond;endFill=1;", 80.0)].concat();
    let (mut s, dir, _) = opened(&cells);
    let text = saved(&mut s, &dir, "small.drawio");
    assert!(text.contains("endArrow=diamondThin;endFill=0;") && text.contains("endArrow=diamondThin;endFill=1;"), "{text}");
    assert!(!text.contains("endSize="), "{text}");
}

#[test]
fn a_diamond_is_the_class_that_is_as_long_and_a_triangle_keeps_its_class() {
    let cells = [
        edge("a", "endArrow=diamond;endFill=1;", 40.0),
        edge("b", "endArrow=diamond;endFill=0;endSize=20;", 80.0),
        edge("c", "endArrow=diamondThin;endFill=1;endSize=20;", 120.0),
        edge("d", "endArrow=classic;endSize=6;", 160.0),
        edge("e", "startArrow=diamond;startSize=15;endArrow=none;", 200.0),
    ]
    .concat();
    let (s, _dir, _) = opened(&cells);
    let d = doc(&s);
    let ids = connectors(d);
    let sizes: Vec<f64> = ids.iter().take(4).map(|id| number(d, *id, "EndArrowSize")).collect();
    assert_eq!(sizes, [0.0, 2.0, 2.0, 1.0]);
    assert_eq!(number(d, ids[4], "BeginArrowSize"), 1.0);
}

/// Opens `text` as a Mermaid file.
fn opened_mermaid(dir: &Dir, text: &str) -> Session {
    let path = dir.write("classes.mmd", text.as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// Saves the drawing as `name` and gives the text of the file.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn a_composition_is_saved_as_a_filled_diamond_and_opens_as_one_again() {
    let dir = Dir::new();
    let mut s = opened_mermaid(&dir, "classDiagram\n  A *-- B\n  C o-- D\n");
    let marks: Vec<f64> = connectors(doc(&s)).iter().map(|id| number(doc(&s), *id, "BeginArrow")).collect();
    assert_eq!(marks, [254.0, 22.0]);
    // These lines hold no size, and an end that holds none is drawn medium (class 2), so that is the size the file has to say.
    let text = saved(&mut s, &dir, "classes.drawio");
    assert!(text.contains("startArrow=diamondThin;startFill=1;"), "{text}");
    assert!(text.contains("startArrow=diamondThin;startFill=0;"), "{text}");
    assert!(!text.contains("classic;"), "{text}");
    let mut again = Session::isolated();
    let answer = run(&mut again, "file.open", json!({ "path": dir.path("classes.drawio") }));
    assert_eq!(note_count(&answer, "drawio_arrow_approximated"), 0, "a file DiaCraft saved opens with nothing counted");
    let d = doc(&again);
    let ids = connectors(d);
    is_filled(d, ids[0], "BeginArrow");
    assert_eq!((number(d, ids[1], "BeginArrow"), diamonds(d)), (22.0, 1));
    let now: Vec<f64> = ids.iter().map(|id| number(d, *id, "BeginArrowSize")).collect();
    assert_eq!(now, [2.0, 2.0], "the ends keep the size they are drawn with");
}

/// A filled and a hollow diamond at each of [`WIDTHS`], in that order.
fn filled_and_hollow() -> String {
    WIDTHS
        .iter()
        .flat_map(|width| {
            let y = f64::from(*width) * 80.0;
            let style = |fill: u8| format!("endArrow=diamond;endFill={fill};strokeWidth={width};");
            [edge(&format!("f{width}"), &style(1), y), edge(&format!("h{width}"), &style(0), y + 40.0)]
        })
        .collect()
}

/// How many heights of its box the master that `formula` names is long, from its pin to its farthest vertex.
fn boxes(d: &Document, formula: &str) -> f64 {
    let name = formula.strip_prefix("USE(\"").and_then(|rest| rest.strip_suffix("\")")).unwrap();
    let master = d.masters.iter().find(|m| m.name_u.as_deref() == Some(name)).unwrap();
    let sheet = &master.shapes.get(0).unwrap().sheet;
    let number = |cell: Option<&Cell>| cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    let (height, pin) = (number(sheet.cell("Height")), number(sheet.cell("LocPinX")));
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    section.rows.iter().map(|row| (pin - number(row.cells.get(&diacraft_doc::CellName::new("X")))) / height).fold(0.0, f64::max)
}

/// The class of the end of the shape `id`.
fn class(d: &Document, id: u32) -> usize {
    (0..6).find(|class| (number(d, id, "EndArrowSize") - f64::from(*class)).abs() < 0.5).unwrap().try_into().unwrap()
}

/// Every filled diamond of [`filled_and_hollow`] is as long as the hollow one that follows it, within one size class of the hollow one.
#[track_caller]
fn are_as_long(d: &Document) {
    let ids = connectors(d);
    assert_eq!(ids.len(), 2 * WIDTHS.len());
    for (width, pair) in WIDTHS.iter().zip(ids.chunks(2)) {
        let (filled, hollow) = (pair[0], pair[1]);
        let weight = number(d, filled, "LineWeight");
        // An end's box is as tall as the line is heavy, times the unit of its class over the unit at Medium.
        let length = boxes(d, &end(d, filled, "EndArrow").0) * weight * (BASES[class(d, filled)] + weight) / (BASES[2] + weight);
        let at = class(d, hollow);
        let low = if at == 0 { 2.0 * BASES[0] - BASES[1] } else { BASES[at - 1] };
        let (least, most) = (4.5 * (low + weight), 4.5 * (BASES[at + 1] + weight));
        assert!(
            (least..=most).contains(&length),
            "strokeWidth {width}: the filled diamond is {length} inch long, the hollow one {}",
            4.5 * (BASES[at] + weight)
        );
    }
}

#[test]
fn a_filled_diamond_is_as_long_as_the_hollow_one_on_a_line_of_any_width() {
    let (s, _dir, answer) = opened(&filled_and_hollow());
    are_as_long(doc(&s));
    assert_eq!(note_count(&answer, "drawio_arrow_approximated"), 0);
}

#[test]
fn a_diamond_of_a_heavy_line_is_the_short_master_and_is_saved_and_opened_again_as_it_was() {
    let (mut s, dir, _) = opened(&filled_and_hollow());
    let was =
        |d: &Document| -> Vec<(String, f64)> { connectors(d).iter().map(|id| (end(d, *id, "EndArrow").0, number(d, *id, "EndArrowSize"))).collect() };
    let first = was(doc(&s));
    let names: Vec<&str> = first.iter().step_by(2).map(|end| end.0.as_str()).collect();
    let short = "USE(\"Short Filled Diamond\")";
    assert_eq!(names, ["USE(\"Filled Diamond\")", short, short, short, short], "a long one on a thin line");
    let text = saved(&mut s, &dir, "heavy.drawio");
    assert_eq!(text.matches("endArrow=diamondThin;endFill=1;").count(), WIDTHS.len(), "{text}");
    let mut again = Session::isolated();
    let answer = run(&mut again, "file.open", json!({ "path": dir.path("heavy.drawio") }));
    assert_eq!(note_count(&answer, "drawio_arrow_approximated"), 0);
    assert_eq!(was(doc(&again)), first);
    are_as_long(doc(&again));
    assert_eq!(diamonds(doc(&again)), 1, "one master of each, found by its own name");
}

#[test]
fn a_diamond_of_a_heavy_line_keeps_its_master_and_size_in_an_odg() {
    let (mut s, dir, _) = opened(&edge("a", "endArrow=diamond;endFill=1;strokeWidth=3;", 40.0));
    let was = |d: &Document| {
        let id = connectors(d)[0];
        (end(d, id, "EndArrow"), number(d, id, "EndArrowSize"))
    };
    let first = was(doc(&s));
    assert_eq!(first.0.0, "USE(\"Short Filled Diamond\")");
    let path = dir.path("heavy.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": path }));
    assert_eq!(was(doc(&again)), first);
}

/// Changes the drawing's master of the filled diamond with `change`, in one edit.
fn change_master(s: &mut Session, change: impl Fn(&mut diacraft_doc::Master)) {
    s.edit("change the master", |d| {
        let at = d.masters.iter().position(|m| m.name_u.as_deref() == Some(DIAMOND_MASTER)).unwrap();
        let mut master = (**d.masters.get(at).unwrap()).clone();
        change(&mut master);
        d.masters.set(at, Arc::new(master)).unwrap();
        Ok(())
    })
    .unwrap();
}

/// Moves the second vertex of the diamond, so that the master looks otherwise.
fn redraw(master: &mut diacraft_doc::Master) {
    let top: &mut Arc<Shape> = master.shapes.get_mut(0).unwrap();
    let sheet = Arc::make_mut(&mut Arc::make_mut(top).sheet);
    let addr = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "Y");
    sheet.set_cell(&addr, Cell::number(0.4)).unwrap();
}

#[test]
fn a_persons_own_end_of_that_name_is_saved_as_before_and_one_with_the_same_picture_is_the_diamond() {
    let cells = edge("a", "endArrow=diamond;endFill=1;", 40.0);
    let (mut s, dir, _) = opened(&cells);
    // No identity of ours is left, the name and the picture are.
    change_master(&mut s, |m| {
        m.raw = diacraft_doc::RawAttrs::new();
        m.unique_id = None;
    });
    let same = saved(&mut s, &dir, "same.drawio");
    assert!(same.contains("endArrow=diamondThin;endFill=1;"), "{same}");
    change_master(&mut s, redraw);
    let other = saved(&mut s, &dir, "other.drawio");
    assert!(other.contains("endArrow=classic;") && !other.contains("diamond"), "{other}");
}

#[test]
fn a_copy_as_a_diagram_pasted_back_is_the_filled_diamond_with_one_master_and_one_undo_step() {
    let cells = edge("a", "endArrow=diamond;endFill=1;", 40.0);
    let xml = format!(
        "<mxGraphModel><root>{ROOT_CELLS}{cells}{}</root></mxGraphModel>",
        edge("b", "startArrow=diamondThin;startFill=1;endArrow=none;", 120.0)
    );
    let Ok(Read::Content(content)) = external::read(Kind::Text, xml.as_bytes()) else { panic!("the model is read") };
    let content = Arc::from(content);
    let mut s = blank_session();
    let mut paste = || {
        assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
        run(&mut s, "edit.paste_external", json!({}));
    };
    paste();
    paste();
    let d = doc(&s);
    let ids = connectors(d);
    assert_eq!(ids.len(), 4);
    is_filled(d, ids[0], "EndArrow");
    is_filled(d, ids[1], "BeginArrow");
    is_filled(d, ids[2], "EndArrow");
    assert_eq!(diamonds(d), 1);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert!(connectors(doc(&s)).is_empty());
    assert_eq!(diamonds(doc(&s)), 0, "the undo takes the master too");
}

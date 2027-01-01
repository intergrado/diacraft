//! A member whose master has a formula for its turn, turned by another program: its turn is its own, so a move of the group, which works the formulas out, leaves it.
//! The group and its two members are those of the reader's tests, written by hand.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, FormulaSlot, Shape, Value};
use diacraft_engine::Session;
use diacraft_odg::{Limits, WriteOptions, read, write_with};
use serde_json::json;

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, part_of};

/// The turn that the formula of the master's shape 7 gives.
const MASTERS: f64 = 0.4;

/// A cell of the master's sheet in DiaCraft's document file.
fn cell(name: &str, value: &str, formula: &str) -> String {
    format!(r#"<diacraft:Cell N="{name}" V="{value}" F="{formula}"/>"#)
}

/// DiaCraft's document file: the master 1, a group of the shapes 6 and 7, and the group 9 of the page as its instance.
fn document_file() -> String {
    let frame = |values: [(&str, &str, &str); 6]| values.map(|(name, value, formula)| cell(name, value, formula)).concat();
    let six = frame([
        ("PinX", "1", "Sheet.5!Width*0.5"),
        ("PinY", "0.5", "Sheet.5!Height*0.5"),
        ("LocPinX", "1", "Width*0.5"),
        ("LocPinY", "0.5", "Height*0.5"),
        ("Width", "2", "Sheet.5!Width*1"),
        ("Height", "1", "Sheet.5!Height*1"),
    ]);
    let seven = frame([
        ("PinX", "1.7", "Sheet.6!Width-0.3"),
        ("PinY", "0.7", "Sheet.5!Height-0.3"),
        ("LocPinX", "0", "Width*0"),
        ("LocPinY", "0", "Height*0"),
        ("Width", "0.2", "GUARD(0.2)"),
        ("Height", "0.2", "GUARD(0.2)"),
    ]);
    let shape = |id: u32, cells: &str| format!(r#"<diacraft:shape id="{id}" type="Shape"><diacraft:sheet>{cells}</diacraft:sheet></diacraft:shape>"#);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><diacraft:document xmlns:diacraft="{urn}" version="2"><diacraft:master id="1" name="Box"><diacraft:shape id="5" type="Group"><diacraft:sheet><diacraft:Cell N="Width" V="2"/><diacraft:Cell N="Height" V="1"/></diacraft:sheet>{six}{seven}</diacraft:shape></diacraft:master><diacraft:group page="page1" name="Box" id="9" master="1"/></diacraft:document>"#,
        urn = diacraft_doc::DIACRAFT_URN,
        six = shape(6, &six),
        seven = shape(7, &seven),
    )
}

/// The drawing: the members 10 and 11 of the group 9, each with the item that says which cells of its frame are the master's.
fn drawing() -> Vec<u8> {
    let members = [
        (10, 6, "1 m.707816b5fb20f405 c.PinX=1 c.PinY=0.5 c.LocPinX=1 c.LocPinY=0.5 c.Width=2 c.Height=1", [7.62, 6.35, 5.08, 2.54]),
        (11, 7, "1 m.91efb0fdd3648ba6 c.PinX=1.7 c.PinY=0.7 c.LocPinX=0 c.LocPinY=0 c.Width=0.2 c.Height=0.2", [11.938, 6.604, 0.508, 0.508]),
    ];
    let (mut styles, mut shapes) = (String::new(), String::new());
    for (id, of, item, [x, y, w, h]) in members {
        styles.push_str(&format!(
            r#"<style:style style:name="gr{id}" style:family="graphic"><style:graphic-properties xmlns:diacraft="{urn}" draw:fill="none" diacraft:version="1" diacraft:id="{id}" diacraft:master-shape="{of}" diacraft:frame-as-master="{item}"/></style:style>"#,
            urn = diacraft_doc::DIACRAFT_URN
        ));
        shapes.push_str(&format!(
            r#"<draw:custom-shape draw:style-name="gr{id}" svg:x="{x}cm" svg:y="{y}cm" svg:width="{w}cm" svg:height="{h}cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 L 21600 21600 L 0 21600 Z N"/></draw:custom-shape>"#
        ));
    }
    let mut drawing = Drawing::new().page(&format!(r#"<draw:g draw:name="Box">{shapes}</draw:g>"#));
    drawing.auto = styles;
    drawing.files.push(("DiaCraft/document.xml".to_owned(), document_file().into_bytes()));
    drawing.bytes()
}

fn give(shape: &mut Shape, formula: &str) {
    let cell = Cell::read(Some(formula), Some("0.4"), None, None, &mut 1_000);
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Angle"), cell);
}

/// A file that DiaCraft wrote, whose master's shape 7 has a turn by a formula, which member 11 takes.
fn made() -> Vec<u8> {
    let mut doc = read(&drawing(), &Limits::default()).expect("the drawing reads").0;
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let of_master = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    // It reads the group's pin, so that a move of the group works it out again.
    give(Arc::make_mut(of_master.children.get_mut(1).unwrap()), "GUARD(IF(Sheet.5!PinX>0,0.4 rad,0.4 rad))");
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    give(Arc::make_mut(group.children.get_mut(1).unwrap()), "Inh");
    write_with(&doc, None, &WriteOptions::default()).expect("the file").bytes
}

/// The formula (`Inh` for one that inherits, `""` for none) and the value of the turn of member 11.
fn turn_of(s: &Session) -> (String, f64) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let member = page.shapes.get(0).unwrap().children.get(1).unwrap();
    let cell = member.sheet.cells.get("Angle").expect("a turn");
    let formula = match &cell.formula {
        FormulaSlot::Inherit => "Inh".to_owned(),
        other => other.text().unwrap_or_default().to_owned(),
    };
    (formula, (cell.value.as_ref().and_then(Value::number).unwrap_or(f64::NAN) * 1e6).round() / 1e6)
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

fn move_group(s: &mut Session) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(s, "shape.move", json!({ "ids": [9], "page": page, "dx": 0.5, "dy": 0.25 }));
}

#[test]
fn a_member_that_another_program_turned_keeps_its_turn_when_the_group_moves() {
    let made = made();
    let content = part_of(&made, "content.xml");
    assert_eq!(content.matches("rotate (0.4)").count(), 1, "{content}");
    let dir = Dir::new();
    dir.write("made.odg", &made);
    dir.write("other.odg", &with_content(&made, &content.replace("rotate (0.4)", "rotate (1.1)")));
    // As DiaCraft wrote it, the turn is the formula's.
    let mut s = opened(&dir, "made.odg");
    move_group(&mut s);
    assert_eq!(turn_of(&s), ("Inh".to_owned(), MASTERS));
    let mut s = opened(&dir, "other.odg");
    assert_eq!(turn_of(&s).1, 1.1, "the file's turn");
    move_group(&mut s);
    assert_eq!(turn_of(&s), (String::new(), 1.1), "after the move");
    run(&mut s, "file.save", json!({}));
    let mut again = opened(&dir, "other.odg");
    assert_eq!(turn_of(&again), (String::new(), 1.1), "read again");
    move_group(&mut again);
    run(&mut again, "file.save", json!({}));
    assert_eq!(turn_of(&opened(&dir, "other.odg")), (String::new(), 1.1), "after a second move and save");
}

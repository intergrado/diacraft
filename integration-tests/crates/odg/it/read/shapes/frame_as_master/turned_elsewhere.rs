//! A member whose master has a formula for its turn or its mirror, turned or mirrored by another program: the markup's number stands as the member's own, with no formula of the
//! master, so that the next reckoning keeps it. Where the file's turn is the one the formula gives, the formula stays.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Shape, Value};
use diacraft_odg::{WriteOptions, write_with};

use super::two_members::{Form, TwoMembers, member};
use crate::ext::carry::repack;
use crate::support::drawing::shape;
use crate::write::plan::write_core::{Open, move_by, open, open_bytes, real, shape_mut};

/// The turn that the formula of the master's shape 7 gives.
const MASTERS: f64 = 0.4;

/// Half a turn: a member turned by it takes up the points it took up, so that the kept frame of the group round it still fits.
const HALF: f64 = std::f64::consts::PI;

fn give(shape: &mut Shape, name: &str, formula: &str, value: &str) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::read(Some(formula), Some(value), None, None, &mut 1_000));
}

/// A new file of V207 whose shape 7 of the master has a turn of 0.4 rad and no mirror by formulas, which member 11 takes, in the group 9 turned by `group` radians.
fn made(group: f64) -> Vec<u8> {
    let mut doc = open(&TwoMembers::new().drawing(Form::Item)).doc;
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let of_master = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    let seven = Arc::make_mut(of_master.children.get_mut(1).unwrap());
    give(seven, "Angle", "GUARD(0.4 rad)", "0.4");
    give(seven, "FlipX", "GUARD(FALSE)", "0");
    let nine = shape_mut(&mut doc, 0, 9);
    Arc::make_mut(&mut nine.sheet).cells.insert(CellName::new("Angle"), Cell::constant(Value::from_number(group).unwrap()));
    let eleven = Arc::make_mut(nine.children.get_mut(1).unwrap());
    give(eleven, "Angle", "Inh", "0.4");
    give(eleven, "FlipX", "Inh", "0");
    write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// The file with the turn `was` of one element said as `now`, as a program that turns a shape writes it.
fn turned(bytes: &[u8], was: f64, now: f64) -> Vec<u8> {
    repack(bytes, "content.xml", |content| {
        let mut parts = content.split("rotate (");
        let mut out = parts.next().unwrap().to_owned();
        let mut found = 0;
        for part in parts {
            let (number, rest) = part.split_once(')').unwrap();
            let is_it = number.trim().parse::<f64>().is_ok_and(|n| (n - was).abs() < 1e-6);
            found += usize::from(is_it);
            let said = if is_it { now.to_string() } else { number.to_owned() };
            out = format!("{out}rotate ({said}){rest}");
        }
        assert_eq!(found, 1, "one element turned by {was}: {content}");
        out
    })
}

/// The file with the one element turned by `was` turned half a turn more about the middle of its frame, as a program that turns a shape writes it: `rotate` turns about the frame's corner, so the
/// move is written too, and the element covers what it covered.
fn turned_over(bytes: &[u8], was: f64) -> Vec<u8> {
    repack(bytes, "content.xml", |content| {
        let is_it = |said: &str| said.split_once(')').and_then(|(number, _)| number.parse::<f64>().ok()).is_some_and(|n| (n - was).abs() < 1e-6);
        let (at, _) = content.match_indices("rotate (").find(|(at, open)| is_it(&content[at + open.len()..])).expect("the turned element");
        let tag = &content[content[..at].rfind('<').unwrap()..];
        let tag = &tag[..tag.find('>').unwrap()];
        let attribute = |name: &str| {
            tag.split_once(&format!(r#" {name}=""#)).and_then(|(_, rest)| rest.split_once('"')).unwrap_or_else(|| panic!("no {name} in {tag}")).0
        };
        let transform = attribute("draw:transform");
        assert!(transform.starts_with("rotate ("), "{transform}");
        let (_, moved) = transform.split_once("translate (").expect("a move");
        let (x, y) = moved.trim_end_matches(')').split_once(' ').expect("two lengths");
        let (w, h) = (centimetres(attribute("svg:width")), centimetres(attribute("svg:height")));
        let (s, c) = was.sin_cos();
        let now = format!("rotate ({}) translate ({}cm {}cm)", was + HALF, centimetres(x) + w * c + h * s, centimetres(y) - w * s + h * c);
        content.replacen(transform, &now, 1)
    })
}

fn centimetres(length: &str) -> f64 {
    length.strip_suffix("cm").and_then(|number| number.parse().ok()).unwrap_or_else(|| panic!("not a length in cm: {length}"))
}

/// The file with the second geometry, that of member 11, mirrored.
fn mirrored(bytes: &[u8]) -> Vec<u8> {
    repack(bytes, "content.xml", |content| {
        let (at, _) = content.match_indices("<draw:enhanced-geometry").nth(1).expect("two geometries");
        let (before, after) = content.split_at(at + "<draw:enhanced-geometry".len());
        format!(r#"{before} draw:mirror-horizontal="true"{after}"#)
    })
}

/// The formula (`Inh` for one that inherits, `""` for none) and the value of the cell of member 11.
fn of_eleven(doc: &Document, name: &str) -> (String, f64) {
    let cell = member(doc, 1).sheet.cells.get(name).unwrap_or_else(|| panic!("no cell {name}"));
    let formula = match &cell.formula {
        FormulaSlot::Inherit => "Inh".to_owned(),
        other => other.text().unwrap_or_default().to_owned(),
    };
    (formula, (cell.value.as_ref().and_then(Value::number).unwrap_or(f64::NAN) * 1e6).round() / 1e6)
}

#[track_caller]
fn assert_eleven(doc: &Document, name: &str, formula: &str, value: f64) {
    assert_eq!(of_eleven(doc, name), (formula.to_owned(), value), "{name}");
}

/// The file of `o` saved after a move of the group, and read again.
fn moved_and_reopened(o: &Open) -> Open {
    let mut doc = o.doc.clone();
    move_by(&mut doc, 0, 9, 2.54, 0.0);
    let written = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    open_bytes(written.bytes)
}

/// **A file as DiaCraft wrote it is read as it was**: the turn agrees with the formula, in a group that is turned as well.
#[test]
fn a_turn_that_is_the_formulas_keeps_the_formula() {
    for group in [0.0, 0.25] {
        let read = open_bytes(made(group));
        assert_eleven(&read.doc, "Angle", "Inh", MASTERS);
        assert_eleven(&read.doc, "FlipX", "Inh", 0.0);
        let again = real(&read.doc, &read.bytes, &read.index).unwrap();
        assert!(!again.edited && again.bytes == read.bytes, "a save with no edit, group turned {group}");
        let after = moved_and_reopened(&read);
        assert_eleven(&after.doc, "Angle", "Inh", MASTERS);
    }
}

/// The turn of the group round the members, 0 for one that stands upright.
fn of_group(doc: &Document) -> f64 {
    shape(doc, 0, 0).sheet.cells.get("Angle").and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0)
}

/// **A turn that another program gave is the member's own**, in the group's frame, and the saves after it keep it.
#[test]
fn a_turn_that_another_program_gave_has_no_formula() {
    // The second: in a group that stays turned, where the member is turned about its middle.
    let upright = turned(&made(0.0), MASTERS, 1.1);
    let in_a_turned_group = turned_over(&made(0.25), 0.25 + MASTERS);
    for (bytes, group, wanted) in [(upright, 0.0, 1.1), (in_a_turned_group, 0.25, -2.741593)] {
        let other = open_bytes(bytes);
        assert!((of_group(&other.doc) - group).abs() < 1e-6, "the group keeps its turn {group}");
        assert_eleven(&other.doc, "Angle", "", wanted);
        // Nothing else of the frame is the member's own for that.
        assert_eleven(&other.doc, "FlipX", "Inh", 0.0);
        let untouched = real(&other.doc, &other.bytes, &other.index).unwrap();
        assert!(!untouched.edited && untouched.bytes == other.bytes, "a save with no edit");
        let once = moved_and_reopened(&other);
        assert_eleven(&once.doc, "Angle", "", wanted);
        let twice = moved_and_reopened(&once);
        assert_eleven(&twice.doc, "Angle", "", wanted);
    }
}

/// **A group that is read without its kept turn** (another program turned the member beside this one, whose points the kept frame does not fit) has its members at the page's turn, and one that the
/// master's formula does not give is the member's own.
#[test]
fn a_member_of_a_group_that_loses_its_turn_has_no_formula() {
    let other = open_bytes(turned(&made(0.25), 0.25, 1.0));
    assert!(of_group(&other.doc).abs() < 1e-6, "the group stands upright");
    assert_eleven(&other.doc, "Angle", "", 0.65);
    assert_eleven(&other.doc, "FlipX", "Inh", 0.0);
    let once = moved_and_reopened(&other);
    assert_eleven(&once.doc, "Angle", "", 0.65);
}

/// A mirror that another program gave is the member's own too.
#[test]
fn a_mirror_that_another_program_gave_has_no_formula() {
    let other = open_bytes(mirrored(&made(0.0)));
    assert_eleven(&other.doc, "FlipX", "", 1.0);
    let once = moved_and_reopened(&other);
    assert_eleven(&once.doc, "FlipX", "", 1.0);
}

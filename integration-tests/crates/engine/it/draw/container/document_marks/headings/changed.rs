//! What another program made of the member of a part, and lanes that another program put into a flowchart of DiaCraft's: they are that program's, and are kept.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, RowKey, Section, Shape, ShapeType, Text, TextPart, Value};
use serde_json::json;

use super::reading::assert_single;
use super::{assert_heading, assert_law, heading, titled};
use crate::draw::container::document_marks::masters::file;
use crate::draw::container::document_marks::parts::{Parts, flowchart, shape};
use crate::draw::container::document_marks::save_as;
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::container::lanes::swimlane_cells::{opened, shape_at};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::odg_build::Dir;

/// A change of a shape and what it is called.
type Change = (&'static str, fn(&mut Shape));

/// A flowchart as its file holds it.
fn saved(dir: &Dir) -> (Document, Parts) {
    let (mut s, parts) = flowchart("us", "horizontal");
    let path = dir.path("ours.vsdx");
    save_as(&mut s, &path);
    (file(&path), parts)
}

/// Changes the part `id` of the page as another program would.
fn change(d: &mut Document, id: u32, how: impl FnOnce(&mut Shape)) {
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    how(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
}

fn member(part: &mut Shape) -> &mut Shape {
    Arc::make_mut(part.children.get_mut(0).unwrap())
}

fn put(shape: &mut Shape, name: &str, text: &str) {
    Arc::make_mut(&mut shape.sheet).cells.put(name, Cell::constant(Value::from_text(text)));
}

fn words(text: &str) -> Option<Arc<Text>> {
    Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() }))
}

#[test]
fn a_member_that_another_program_changed_is_kept_and_shown_and_its_part_gets_no_second() {
    let dir = Dir::new();
    let (held, parts) = saved(&dir);
    let lane = parts.lanes[0];
    let changes: [Change; 6] = [
        ("words", |part| member(part).text = words("Sales")),
        ("a figure", |part| {
            let figure = shape_at(1, (0.0, 0.0, 1.0, 1.0)).sheet.sections.first().unwrap().clone();
            Arc::make_mut(&mut member(part).sheet).sections.push(figure);
        }),
        ("another place", |part| put(member(part), "PinX", "2")),
        ("another length", |part| put(member(part), "Width", "0.75")),
        ("a fill", |part| put(member(part), "FillPattern", "1")),
        ("a member of its own", |part| member(part).children.push(Arc::new(shape_at(90, (0.0, 0.0, 0.1, 0.1))))),
    ];
    for (what, how) in changes {
        let mut d = held.clone();
        change(&mut d, lane, how);
        let theirs = heading(shape(&d, lane)).clone();
        let (mut s, _dir, _path) = opened(&d);
        let kept = |d: &Document| {
            let part = shape(d, lane);
            assert_eq!((part.kind.clone(), part.children.len()), (ShapeType::Group, 1), "{what}");
            assert_eq!(heading(part).text, theirs.text, "{what}");
            assert_eq!(heading(part).sheet.cells, theirs.sheet.cells, "{what}");
            assert_eq!(heading(part).children.len(), theirs.children.len(), "{what}");
        };
        kept(doc(&s));
        for id in titled(&parts).into_iter().filter(|id| *id != lane) {
            assert_eq!((shape(doc(&s), id).kind.clone(), shape(doc(&s), id).children.len()), (ShapeType::Shape, 0), "{what}: shape {id}");
        }
        let path = dir.path("again.vsdx");
        save_as(&mut s, &path);
        let d = file(&path);
        kept(&d);
        for id in titled(&parts).into_iter().filter(|id| *id != lane) {
            assert_heading(&d, id, what);
        }
        assert_eq!(structure(&mut s)["lanes"].as_array().unwrap().len(), 2, "{what}");
    }
}

/// A connector that another program glued to the member keeps it in the drawing, and one that was deleted stays deleted.
#[test]
fn a_member_that_is_joined_or_was_deleted_is_as_the_other_program_left_it() {
    let dir = Dir::new();
    let (held, parts) = saved(&dir);
    let lane = parts.lanes[0];
    let mut joined = held.clone();
    let id = heading(shape(&held, lane)).id;
    let page = Arc::make_mut(joined.pages.get_mut(0).unwrap());
    page.shapes.push(Arc::new(shape_at(80, (6.0, 1.0, 7.0, 2.0))));
    page.connects = Connects::from_vec(vec![Connect { from_sheet: 80, to_sheet: id, ..Connect::default() }]);
    let (s, _dir, _path) = opened(&joined);
    assert_eq!(heading(shape(doc(&s), lane)).id, id);
    let mut deleted = held.clone();
    change(&mut deleted, lane, |part| {
        let mark = Shape { del: true, master_shape: Some(6), ..Shape::new(id) };
        *part.children.get_mut(0).unwrap() = Arc::new(mark);
    });
    let (mut s, _dir, _path) = opened(&deleted);
    save_as(&mut s, &dir.path("deleted.vsdx"));
    let d = file(&dir.path("deleted.vsdx"));
    assert_eq!(shape_children(&d, lane), [(id, true)]);
}

fn shape_children(d: &Document, id: u32) -> Vec<(u32, bool)> {
    shape(d, id).children.iter().map(|member| (member.id, member.del)).collect()
}

/// What another program adds beside the member is in the drawing, and the member is not: a save puts it back where it was.
#[test]
fn a_shape_that_another_program_put_beside_the_member_is_the_one_a_person_sees() {
    let dir = Dir::new();
    let (mut d, parts) = saved(&dir);
    let lane = parts.lanes[0];
    let id = heading(shape(&d, lane)).id;
    change(&mut d, lane, |part| part.children.push(Arc::new(shape_at(70, (1.0, 0.2, 2.0, 0.8)))));
    let (mut s, _dir, _path) = opened(&d);
    assert_eq!((shape(doc(&s), lane).kind.clone(), shape_children(doc(&s), lane)), (ShapeType::Group, vec![(70, false)]));
    save_as(&mut s, &dir.path("beside.vsdx"));
    let again = file(&dir.path("beside.vsdx"));
    assert_eq!(shape_children(&again, lane), [(id, false), (70, false)]);
    assert_eq!(shape(&again, lane), shape(&d, lane));
}

/// A member whose place another program wrote as plain numbers, where the title is, follows its group again after a save.
#[test]
fn a_member_whose_place_became_plain_numbers_is_given_its_formulas() {
    let dir = Dir::new();
    let (mut d, parts) = saved(&dir);
    for id in titled(&parts) {
        change(&mut d, id, |part| {
            let member = member(part);
            for name in ["PinX", "PinY", "Width"] {
                let value = member.sheet.cell(name).and_then(|cell| cell.value.clone()).unwrap();
                put(member, name, value.text());
            }
        });
    }
    let (mut s, _dir, _path) = opened(&d);
    assert_single(doc(&s), "the members are where the titles are");
    save_as(&mut s, &dir.path("plain.vsdx"));
    assert_eq!(assert_law(&file(&dir.path("plain.vsdx")), "plain numbers"), 5 + 3);
    titled(&parts).into_iter().for_each(|id| _ = assert_heading(&file(&dir.path("plain.vsdx")), id, "plain numbers"));
}

/// Lanes of both programs in one flowchart: another program makes a lane from the master of the file, as a group with its words in the heading member. A lane added here leaves it as it is.
#[test]
fn a_flowchart_that_holds_lanes_of_both_programs_keeps_each_in_its_own_form() {
    let dir = Dir::new();
    let (mut d, parts) = saved(&dir);
    let (ours, theirs) = (parts.lanes[0], parts.lanes[1]);
    change(&mut d, theirs, |part| {
        let sheet = Arc::make_mut(&mut part.sheet);
        for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "User") {
            Arc::make_mut(section).retain_rows(|row| !row.name.as_deref().unwrap_or("").starts_with("DiaCraft"));
        }
        part.text = None;
        member(part).text = words("Theirs");
    });
    let as_read = shape(&d, theirs).clone();
    let (mut s, _dir, _path) = opened(&d);
    assert_eq!(structure(&mut s)["lanes"][1]["text"], json!("Theirs"));
    let new = u32::try_from(run(&mut s, "swimlane.insert", json!({"lane": ours}))["id"].as_u64().unwrap()).unwrap();
    let path = dir.path("both.vsdx");
    save_as(&mut s, &path);
    let d = file(&path);
    let kept = shape(&d, theirs);
    assert_eq!((kept.kind.clone(), kept.master, kept.children.len()), (ShapeType::Group, as_read.master, 1));
    assert_eq!((&heading(kept).text, heading(kept).master_shape), (&heading(&as_read).text, Some(6)));
    for id in [ours, new, parts.frame, parts.phases[0], parts.phases[1]] {
        assert_heading(&d, id, "a lane, a phase or the frame of ours");
    }
    assert_eq!(shape(&d, new).master, as_read.master, "one master for the lanes of both");
    let mut back = super::super::reopened(&path);
    let labels: Vec<String> =
        structure(&mut back)["lanes"].as_array().unwrap().iter().map(|lane| lane["text"].as_str().unwrap_or("").to_owned()).collect();
    assert_eq!((labels.len(), labels[2].as_str()), (3, "Theirs"));
}

/// A lane that another program left as an instance of its master, with its rows the master's: the member is no more in the drawing than any other's, and comes back with the save.
#[test]
fn a_lane_that_stays_an_instance_of_its_master_shows_no_member_either() {
    let dir = Dir::new();
    let (mut d, parts) = saved(&dir);
    change(&mut d, parts.lanes[1], |part| {
        let address = CellAddr::in_row("User", None, RowKey::name("DiaCraftSwimlane"), "Value");
        assert!(part.counted_sheet().remove_cell(&address).is_some());
        let row = |section: &Section| section.rows.iter().any(|row| row.name.as_deref() == Some("DiaCraftSwimlane") && row.cells.is_empty());
        for section in Arc::make_mut(&mut part.sheet).sections.iter_mut().filter(|section| row(section)) {
            Arc::make_mut(section).retain_rows(|row| row.name.as_deref() != Some("DiaCraftSwimlane"));
        }
    });
    let (mut s, _dir, _path) = opened(&d);
    assert_single(doc(&s), "a lane by its master");
    assert!(shape(doc(&s), parts.lanes[1]).master.is_some());
    save_as(&mut s, &dir.path("instance.vsdx"));
    assert_eq!(shape(&file(&dir.path("instance.vsdx")), parts.lanes[1]), shape(&d, parts.lanes[1]));
}

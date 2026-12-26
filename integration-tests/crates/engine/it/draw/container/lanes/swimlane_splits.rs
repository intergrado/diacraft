//! Where a phase is split and what draws its line: a new phase is the part before its line, the middle of the first phase
//! is counted from the lanes' edge, the line is solid and at the far edge of its phase, and a structure of an older version takes these when its lanes are next laid out. Numbers are paper
//! inches on a page of the default scale.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Sheet, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{assert_box, boxed, near};
use crate::draw::container::lanes::swimlane::{cell_text, geometry_flag, ids, structure, user_text};
use crate::draw::container::lanes::swimlane_cells::{opened, sample};
use crate::draw::container::lanes::swimlane_sizes::geometry;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// The section of a phase that is its line: the one after its heading.
const LINE: u32 = 1;

/// A phase of a swimlane: its `ID`, its label and its box.
type Phase = (u32, String, (f64, f64, f64, f64));

/// Lanes 10.5 in long from x = 0.25, two of them with the top one at y = 8, one phase named `Old`: the reference's new flowchart.
fn flowchart() -> (Session, Json) {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 0.25, "y": 8.0, "length": 10.5, "lanes": 2, "phases": 1, "phase_label": "Old"}));
    (s, r)
}

fn one(r: &Json, key: &str) -> u32 {
    u32::try_from(r[key].as_u64().unwrap_or_else(|| panic!("no {key} in {r}"))).unwrap()
}

/// The phases in the order of their list: each one's `ID`, label and box.
fn phases(s: &mut Session) -> Vec<Phase> {
    let st = structure(s);
    let found = st["phases"].as_array().unwrap().clone();
    found.iter().map(|p| (one(p, "id"), p["text"].as_str().unwrap().to_owned(), boxed(doc(s), one(p, "id")))).collect()
}

/// The centre and width of each phase along x.
fn along(s: &mut Session) -> Vec<(f64, f64)> {
    phases(s).iter().map(|(_, _, b)| (b.0.midpoint(b.2), b.2 - b.0)).collect()
}

fn assert_along(what: &str, got: &[(f64, f64)], want: &[(f64, f64)]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!(near(g.0, w.0) && near(g.1, w.1), "{what}: got {got:?}, want {want:?}");
    }
}

#[test]
fn a_separator_with_no_point_splits_the_first_phase_in_the_middle_from_the_lanes_edge_as_the_census_read_it() {
    let (mut s, _r) = flowchart();
    run(&mut s, "swimlane.insert_phase", json!({}));
    assert_along("left to right", &along(&mut s), &[(3.125, 4.75), (8.125, 5.25)]);
    run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
    assert_along("right to left", &along(&mut s), &[(7.875, 4.75), (2.875, 5.25)]);
}

#[test]
fn a_new_phase_is_the_part_before_the_line() {
    let (mut s, r) = flowchart();
    let old = ids(&r["phases"])[0];
    let added = drop_shape(&mut s, "xfunc.separator", 5.5, 7.0);
    let found = phases(&mut s);
    assert_eq!((found[0].0, found[0].1.as_str()), (added, "Phase"), "the new phase is first and takes the usual label: {found:?}");
    assert_eq!((found[1].0, found[1].1.as_str()), (old, "Old"), "the old one keeps its ID and its words behind the line");
    assert_box("the new one", found[0].2, (0.75, 5.5, 5.5, 8.25));
    assert_box("the old one", found[1].2, (5.5, 5.5, 10.75, 8.25));
    check_session(&s).unwrap();
}

#[test]
fn a_separator_a_command_puts_in_answers_the_new_phase_and_its_place() {
    let (mut s, _r) = flowchart();
    let added = run(&mut s, "swimlane.insert_phase", json!({"at": 5.5}));
    assert_eq!(added["index"], 0, "{added}");
    assert_eq!(phases(&mut s)[0].0, id_of(&added));
    let (mut s, r) = flowchart();
    let old_after = ids(&r["phases"])[0];
    let added = run(&mut s, "swimlane.insert_phase", json!({"at": 5.5, "where": "after"}));
    assert_eq!(added["index"], 1, "`after` is still a program's to ask for: {added}");
    let found = phases(&mut s);
    assert_eq!((found[0].0, found[1].0), (old_after, id_of(&added)));
    assert_box("the new one is the second", found[1].2, (5.5, 5.5, 10.75, 8.25));
}

#[test]
fn a_new_phase_of_a_flowchart_from_right_to_left_is_the_right_part_and_of_standing_lanes_the_upper_one() {
    let (mut s, _r) = flowchart();
    run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
    let added = drop_shape(&mut s, "xfunc.separator", 5.5, 7.0);
    let found = phases(&mut s);
    assert_eq!(found[0].0, added);
    assert_box("nearer to the start, which is at the right", found[0].2, (5.5, 5.5, 10.25, 8.25));
    let mut s = blank_session();
    let r = run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 7.5, "thickness": 1.25, "lanes": 2, "phases": 1, "orientation": "vertical"}),
    );
    let old = ids(&r["phases"])[0];
    let added = run(&mut s, "swimlane.insert_phase", json!({"at": 4.0}));
    let found = phases(&mut s);
    assert_eq!((found[0].0, found[1].0), (id_of(&added), old));
    assert_box("the upper part", found[0].2, (0.75, 4.0, 3.5, 7.5));
}

#[test]
fn two_separators_with_no_point_split_the_first_phase_and_then_the_last() {
    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({"x": 9.628, "y": 8.0, "length": 10.0, "lanes": 1, "phases": 1}));
    run(&mut s, "swimlane.insert_phase", json!({}));
    run(&mut s, "swimlane.insert_phase", json!({}));
    assert_along("The flowchart", &along(&mut s), &[(12.378, 4.5), (15.878, 2.5), (18.378, 2.5)]);
}

#[test]
fn the_line_is_solid_and_at_the_far_edge_of_its_phase() {
    let (mut s, _r) = flowchart();
    run(&mut s, "swimlane.insert_phase", json!({}));
    for (id, _, b) in phases(&mut s) {
        let d = doc(&s);
        assert!(near(num(d, id, "LinePattern"), 1.0), "phase {id}: solid");
        let width = b.2 - b.0;
        assert!(near(geometry(d, id, LINE, 1, "X"), width) && near(geometry(d, id, LINE, 2, "X"), width), "phase {id}: the right edge");
    }
    let mut s = blank_session();
    let r = run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.25, "lanes": 2, "phases": 2, "orientation": "vertical"}),
    );
    for id in ids(&r["phases"]) {
        let d = doc(&s);
        assert!(near(geometry(d, id, LINE, 1, "Y"), 0.0) && near(geometry(d, id, LINE, 2, "Y"), 0.0), "phase {id}: the bottom edge");
    }
}

#[test]
fn a_separator_in_a_files_flowchart_puts_ours_before_the_files_phase_and_as_deep() {
    let (mut s, _dir, _path) = opened(&sample(true));
    let added = drop_shape(&mut s, "xfunc.separator", 2.5, 6.5);
    let st = structure(&mut s);
    let order: Vec<u32> = st["phases"].as_array().unwrap().iter().map(|p| one(p, "id")).collect();
    assert_eq!(order, [added, 7, 8]);
    let d = doc(&s);
    assert_box("ours is as deep as the file's", boxed(d, added), (1.0, 5.0, 2.5, 8.5));
    assert!(near(geometry(d, added, 0, 1, "X"), 1.5), "its line, all that a phase of a file's flowchart draws, lies between the two");
    assert_box("the file's phase keeps its right side", boxed(d, 7), (2.5, 5.0, 4.0, 8.5));
    for id in [1, 2, 3, 4, 5, 6, 7, 8] {
        assert_eq!(user_text(d, id, "DiaCraftSwimlane"), "", "no row of ours in shape {id}");
    }
}

#[test]
fn a_lane_that_was_given_a_fill_fills_its_title_alone_so_that_the_line_shows_through() {
    let (mut s, r) = flowchart();
    let lane = ids(&r["lanes"])[0];
    run(&mut s, "shape.format", json!({"ids": [lane], "fill": "#FF0000"}));
    let d = doc(&s);
    assert_eq!(cell_text(d, lane, "FillForegnd"), "#FF0000");
    assert_eq!(
        (geometry_flag(d, lane, 0, "NoFill"), geometry_flag(d, lane, 1, "NoFill")),
        ("0".to_owned(), "1".to_owned()),
        "the title is filled and the body is not"
    );
}

fn text(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}")))
}

/// Puts the box of the sheet from `left` across to `left + width`, its pin in its middle.
fn across(sheet: &mut Sheet, left: f64, width: f64) {
    sheet.set_cell(&CellAddr::direct("Width"), text(width)).unwrap();
    sheet.set_cell(&CellAddr::direct("PinX"), text(left + width / 2.0)).unwrap();
    let half = Cell::with_formula("Width*0.5", Some(Value::from_text(&format!("{}", width / 2.0))));
    sheet.set_cell(&CellAddr::direct("LocPinX"), half).unwrap();
}

/// Gives the lanes of `r` what a drawing of 0.3.0 holds: a frame with its edge band to the left, phases from the lanes' edge with a dashed line at their near edge, and no row that says
/// the band.
fn made_older(s: &mut Session, r: &Json) {
    let (list, frame) = (one(r, "phase_list"), one(r, "frame"));
    let phases = ids(&r["phases"]);
    let edge = boxed(doc(s), one(r, "lane_list")).0;
    let (first, framed) = (boxed(doc(s), phases[0]), boxed(doc(s), frame));
    s.edit("Make it older", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.edit_shapes(|shapes| {
            for at in 0..shapes.len() {
                let shape = Arc::make_mut(shapes.get_mut(at).unwrap());
                let id = shape.id;
                let sheet = Arc::make_mut(&mut shape.sheet);
                if id == phases[0] {
                    across(sheet, edge, first.2 - edge);
                }
                if id == frame {
                    across(sheet, framed.0 - 0.5 / 3.0, framed.2 - framed.0 + 0.5 / 3.0);
                }
                if phases.contains(&id) {
                    // An earlier look: the line alone, and no heading that a theme fills.
                    sheet.remove_sections(|section| section.name.as_str() == "Geometry" && section.ix == Some(0));
                    sheet.sections.iter_mut().filter(|sec| sec.name.as_str() == "Geometry").for_each(|sec| Arc::make_mut(sec).ix = Some(0));
                    let look = CellAddr::in_row("User", None, RowKey::name("DiaCraftContainerStyle"), "Value");
                    sheet.set_cell(&look, Cell::constant(Value::from_text("phase"))).unwrap();
                    sheet.set_cell(&CellAddr::direct("FillPattern"), text(0.0)).unwrap();
                    sheet.set_cell(&CellAddr::direct("LinePattern"), text(2.0)).unwrap();
                    for row in [1, 2] {
                        sheet.set_cell(&CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), "X"), text(0.0)).unwrap();
                    }
                }
                if id == list {
                    for section in sheet.sections.iter_mut().filter(|sec| sec.name.as_str() == "User") {
                        Arc::make_mut(section).retain_rows(|row| row.name.as_deref() != Some("DiaCraftPhaseBand"));
                    }
                }
            }
        });
        Ok(())
    })
    .unwrap();
}

/// The three phases of a flowchart of lanes from x = 1, 6 in long, as an older version drew it.
fn older() -> (Session, Json) {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 3, "phase_band": 0.35}));
    made_older(&mut s, &r);
    (s, r)
}

#[test]
fn an_older_structure_is_as_it_was_until_its_lanes_are_laid_out_and_then_takes_the_new_sizes_and_lines() {
    let (mut s, r) = older();
    let ids_of_phases = ids(&r["phases"]);
    let was: Vec<_> = ids_of_phases.iter().map(|id| boxed(doc(&s), *id)).collect();
    let dir = Dir::new();
    let path = dir.path("older.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    for (id, was) in ids_of_phases.iter().zip(&was) {
        assert_box("opened, nothing changes", boxed(doc(&back), *id), *was);
        assert!(near(num(doc(&back), *id, "LinePattern"), 2.0));
    }
    run(&mut back, "swimlane.insert", json!({}));
    let st = structure(&mut back);
    let top = boxed(doc(&back), one(&st, "lane_list")).3;
    assert_box("the first phase begins after the titles", boxed(doc(&back), ids_of_phases[0]), (1.5, top - 4.5, 3.0, top + 0.25));
    assert_box("the second line stays", boxed(doc(&back), ids_of_phases[1]), (3.0, top - 4.5, 5.0, top + 0.25));
    assert_box("the frame ends where its lanes end", boxed(doc(&back), one(&r, "frame")), (1.0, top - 4.5, 7.0, top + 0.75));
    for id in &ids_of_phases {
        let d = doc(&back);
        assert!(near(num(d, *id, "LinePattern"), 1.0), "phase {id}: solid");
        assert!(near(geometry(d, *id, 0, 1, "X"), num(d, *id, "Width")), "phase {id}: the line is at its far edge");
    }
}

#[test]
fn deleting_the_middle_phase_of_an_older_structure_leaves_a_line_between_the_two_that_stay() {
    let (mut s, r) = older();
    let found = ids(&r["phases"]);
    run(&mut s, "shape.delete", json!({"ids": [found[1]]}));
    let d = doc(&s);
    assert!(near(num(d, found[0], "LinePattern"), 1.0));
    assert!(near(geometry(d, found[0], 0, 1, "X"), num(d, found[0], "Width")), "a line at the far edge of the first");
    assert_box("the first", boxed(d, found[0]), (1.5, boxed(d, found[0]).1, 3.0, boxed(d, found[0]).3));
    assert!(near(boxed(d, found[2]).0, 3.0), "the last follows it");
}

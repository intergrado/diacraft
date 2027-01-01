//! A file of ours as another program saves it: each shape of a page holds what differs from its master alone, and each master has another `UniqueID`. The headings of a flowchart, of a pool, of a list and
//! of a container are found by the master, are not in the drawing, and are in the file again.

use std::sync::Arc;

use diacraft_doc::{Cells, Document, FormulaSlot, Master, Section, Shape, ShapeType};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use serde_json::{Value as Json, json};

use super::masters::{file, row};
use super::parts::shape;
use super::{reopened, save_as};
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::odg_build::Dir;

/// The frame, two lanes and two phases, the frame and the lane of the pool, the class, the entity, the component and four containers. Each has its heading once.
const HEADINGS: usize = 14;

/// The numbers of the shapes that the tests change: a lane of the flowchart, a lane of the pool and a rectangle in no container.
struct Made {
    lane: u32,
    pool_lane: u32,
    rectangle: u32,
}

/// A flowchart with a title, two lanes and two phases, a pool, a class, an entity, a component, and a container with its title at each side.
fn drawing() -> (Session, Made) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = |made: &Json| u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let flowchart = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 30.0, "length": 5.0, "lanes": 2, "phases": 2}));
    let pool = id(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 15.0, "y": 28.0})));
    for (master, x) in [("uml-class.class", 2.0), ("crows-foot.entity", 7.0), ("uml-component.component", 12.0)] {
        run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": 20.0}));
    }
    for (side, x) in [("top", 2.0), ("right", 7.0), ("bottom", 12.0), ("left", 17.0)] {
        let container = id(&run(&mut s, "container.add", json!({"page": 1, "style": "strip", "heading": "Title", "x": x, "y": 12.0})));
        run(&mut s, "container.heading", json!({"page": 1, "ids": [container], "side": side}));
    }
    let rectangle = id(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})));
    let lane = u32::try_from(flowchart["lanes"][0].as_u64().unwrap()).unwrap();
    // (The lane of a pool comes after its frame and its list.)
    (s, Made { lane, pool_lane: pool + 2, rectangle })
}

/// The formula with the shape `from` called `to`.
fn renamed(formula: &FormulaSlot, from: u32, to: u32) -> Option<String> {
    formula.text().map(|text| text.replace(&format!("Sheet.{from}!"), &format!("Sheet.{to}!")))
}

/// Takes out of `own` each cell that `held` has with the same value and formula, the group `group` of the one standing for the group `of` of the other.
fn thin_cells(own: &mut Cells, held: &Cells, (group, of): (u32, u32)) {
    let same = |name: &str| {
        own.get(name)
            .zip(held.get(name))
            .is_some_and(|(a, b)| a.value == b.value && renamed(&a.formula, group, of) == b.formula.text().map(str::to_owned))
    };
    let gone: Vec<String> = own.keys().map(|name| name.as_str().to_owned()).filter(|name| same(name)).collect();
    for name in gone {
        own.remove(name.as_str());
    }
}

fn thin_section(own: &mut Section, held: &Section, groups: (u32, u32)) {
    thin_cells(&mut own.cells, &held.cells, groups);
    let of = |name: Option<&str>, ix: Option<u32>| held.rows.iter().find(|row| row.name.as_deref() == name && row.ix == ix);
    for row in own.rows.iter_mut() {
        if let Some(theirs) = of(row.name.as_deref(), row.ix) {
            thin_cells(&mut Arc::make_mut(row).cells, &theirs.cells, groups);
        }
    }
    own.retain_rows(|row| !row.cells.is_empty() || of(row.name.as_deref(), row.ix).is_none());
}

/// Takes out of `own` what it inherits from `held`, and the same of each member that stands for one of `held`'s.
fn thin(own: &mut Shape, held: &Shape, groups: (u32, u32)) {
    let sheet = Arc::make_mut(&mut own.sheet);
    thin_cells(&mut sheet.cells, &held.sheet.cells, groups);
    let of = |section: &Section| held.sheet.sections.iter().find(|theirs| theirs.name == section.name && theirs.ix == section.ix);
    for section in &mut sheet.sections {
        if let Some(theirs) = of(section) {
            thin_section(Arc::make_mut(section), theirs, groups);
        }
    }
    sheet.sections.retain(|section| !section.rows.is_empty() || !section.cells.is_empty() || of(section).is_none());
    if own.text == held.text {
        own.text = None;
    }
    let group = own.id;
    for at in 0..own.children.len() {
        let named = own.children.get(at).and_then(|member| member.master_shape);
        if let Some(theirs) = named.and_then(|id| held.children.iter().find(|theirs| theirs.id == id)) {
            thin(Arc::make_mut(own.children.get_mut(at).unwrap()), theirs, (group, held.id));
        }
    }
}

/// `d` as another program saves it.
fn as_another_program_saves(d: &Document) -> Document {
    let mut out = d.clone();
    for at in 0..out.masters.len() {
        let master: &mut Master = Arc::make_mut(out.masters.get_mut(at).unwrap());
        master.unique_id = Some(format!("{{7A5C0E11-2222-4333-8444-{:012X}}}", master.id).into());
    }
    let page = Arc::make_mut(out.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = page.shapes.get_mut(at).unwrap();
        if let Some(held) = shape.master.and_then(|id| d.master(id)).and_then(|master| master.shapes.get(0)) {
            let groups = (shape.id, held.id);
            thin(Arc::make_mut(shape), held, groups);
        }
    }
    out
}

/// Whether the shape says itself that it is a heading: by a formula, as an added member does, or by a value, as the band of a class does.
fn is_heading(member: &Shape) -> bool {
    row(member, "msvStructureType").trim_matches('"') == "Heading"
}

/// The members on the first page that say, themselves or by their master, that they are a heading: the shape each is in.
fn headed(d: &Document) -> Vec<u32> {
    let mut out = Vec::new();
    for part in d.page(1).unwrap().shapes.iter() {
        let held = part.master.and_then(|id| d.master(id)).and_then(|master| master.shapes.get(0));
        for member in part.children.iter() {
            let theirs = member.master_shape.and_then(|id| held?.children.iter().find(|theirs| theirs.id == id));
            if [Some(&**member), theirs.map(Arc::as_ref)].into_iter().flatten().any(is_heading) {
                assert_eq!(part.kind, ShapeType::Group, "shape {}", part.id);
                out.push(part.id);
            }
        }
    }
    out.sort_unstable();
    out
}

/// How many members of the masters say that they are a heading.
fn in_masters(d: &Document) -> usize {
    let members = d.masters.iter().flat_map(|master| master.shapes.iter()).flat_map(|shape| shape.children.iter());
    members.filter(|member| is_heading(member)).count()
}

fn count(d: &Document) -> usize {
    d.page(1).unwrap().shapes.walk().count()
}

/// Every part of the package at `path`, by its name.
fn parts_of(path: &str) -> Vec<(String, Vec<u8>)> {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// Our file, the file as another program saves it, and the drawing they were made from.
fn both(dir: &Dir) -> (Document, Document, Session, Made) {
    let (mut s, made) = drawing();
    let path = dir.path("ours.vsdx");
    save_as(&mut s, &path);
    let ours = file(&path);
    let theirs = as_another_program_saves(&ours);
    assert_eq!(headed(&theirs), headed(&ours), "the fixture");
    let rows = |d: &Document| row(shape(d, made.lane), "DiaCraftSwimlane");
    assert_eq!((rows(&ours).as_str(), rows(&theirs).as_str()), ("\"lane\"", ""), "the fixture: a lane says by its master what it is");
    (ours, theirs, s, made)
}

#[test]
fn a_file_that_another_program_saved_opens_without_the_headings_and_is_saved_with_them() {
    let dir = Dir::new();
    let (ours, theirs, made_from, _) = both(&dir);
    assert_eq!(headed(&ours).len(), HEADINGS);
    let (mut s, _dir, path) = opened(&theirs);
    assert_eq!(count(doc(&s)), count(doc(&made_from)), "no member that is not seen is in the drawing");
    assert_eq!(in_masters(doc(&s)), 0, "nor in a master that stays in it");
    // With no edit the file keeps every part.
    let was = parts_of(&path);
    run(&mut s, "file.save", json!({"force": true}));
    let differ: Vec<String> = parts_of(&path).into_iter().zip(&was).filter(|(is, was)| is != *was).map(|((name, _), _)| name).collect();
    assert_eq!(differ, Vec::<String>::new(), "a save with no edit");
    // Another file, and the same after one more round.
    for (n, round) in ["once", "twice"].into_iter().enumerate() {
        let path = dir.path(&format!("again-{n}.vsdx"));
        save_as(&mut s, &path);
        let held = file(&path);
        assert_eq!((headed(&held), count(&held), in_masters(&held)), (headed(&ours), count(&ours), in_masters(&ours)), "{round}");
        s = reopened(&path);
        assert_eq!((count(doc(&s)), in_masters(doc(&s))), (count(doc(&made_from)), 0), "{round}: opened");
    }
}

#[test]
fn the_headings_are_there_after_an_edit_of_a_file_that_another_program_saved() {
    let dir = Dir::new();
    let (ours, theirs, made_from, made) = both(&dir);
    let edits: [(&str, &str, Json); 4] = [
        ("a shape moved", "shape.move", json!({"ids": [made.rectangle], "page": 1, "dx": 0.5, "dy": 0.0})),
        ("the caption of a lane", "shape.set_text", json!({"page": 1, "id": made.lane, "text": "Sales"})),
        ("the caption of a pool's lane", "shape.set_text", json!({"page": 1, "id": made.pool_lane, "text": "Stock"})),
        ("a wider lane", "swimlane.resize", json!({"id": made.lane, "size": 2.0})),
    ];
    for (what, command, params) in edits {
        let (mut s, _dir, path) = opened(&theirs);
        run(&mut s, command, params);
        run(&mut s, "file.save", json!({}));
        let held = file(&path);
        assert_eq!((headed(&held), count(&held), in_masters(&held)), (headed(&ours), count(&ours), in_masters(&ours)), "{what}");
        let mut back = reopened(&path);
        assert_eq!((count(doc(&back)), in_masters(doc(&back))), (count(doc(&made_from)), 0), "{what}: opened again");
        run(&mut back, "shape.move", json!({"ids": [made.rectangle], "page": 1, "dx": 0.0, "dy": 0.5}));
        run(&mut back, "file.save", json!({}));
        assert_eq!(headed(&file(&path)), headed(&ours), "{what}: and once more");
    }
}

/// A drawing kept in our own format in between holds no heading, and a file that is written from it has them again.
#[test]
fn the_headings_come_back_from_a_drawing_that_was_kept_in_our_own_format() {
    let dir = Dir::new();
    let (ours, theirs, _, _) = both(&dir);
    let (mut s, _dir, _path) = opened(&theirs);
    run(&mut s, "file.save_as", json!({"path": dir.path("kept.diacraft")}));
    let mut kept = reopened(&dir.path("kept.diacraft"));
    assert_eq!(in_masters(doc(&kept)), 0);
    save_as(&mut kept, &dir.path("back.vsdx"));
    assert_eq!(headed(&file(&dir.path("back.vsdx"))), headed(&ours));
}

//! **Which master of the drawing a drop from a built-in stencil takes**: the one with the stencil's `BaseID` while nobody changed it, which the third group of its `UniqueID` tells. A changed
//! one stays as it is, and the stencil's master comes in beside it. What DiaCraft brings in by itself, the items of a list or a line end, is the drawing's own, changed or not.
//!
//! Each test names the wrong result it catches.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::json;

use super::which_master::{BLUE, GREEN, OTHER_BASE, digit, groups, look, master_of, names, paint, rewrite_master, set_base, set_unique, unique};
use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::stencil::store::stencil_open::{Dir, open};
use crate::support::native_common::{Dir as FileDir, opened};
use crate::{blank_session, check_session, run};

/// Three `UniqueID`s no stencil has: of a master nobody changed, of one that DiaCraft changed and of one another program changed.
const UNCHANGED: &str = "{12345678-9ABC-4DEF-8000-000000000001}";
const CHANGED: &str = "{12345678-9ABC-8DEF-8000-000000000001}";
const CHANGED_ELSEWHERE: &str = "{12345678-0005-0000-8E40-00608CF305B2}";

const DRAWING: &[u8] = include_bytes!("dropped-by-0.3.0.diacraft");

/// A drawing with one Rectangle, whose master has this `UniqueID`.
fn with_rectangle(held: Option<&str>) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    rewrite_master(&mut s, 0, |m| set_unique(m, held));
    (s, id)
}

/// The masters the shapes of the first page are instances of, each once, by their names in the order they come.
fn used(s: &Session) -> Vec<String> {
    let page = doc(s).page(1).unwrap();
    let mut found: Vec<String> = Vec::new();
    for shape in page.shapes.iter() {
        let name = master_of(s, shape.id);
        if !found.contains(&name) {
            found.push(name);
        }
    }
    found
}

/// The names of the masters of the shapes that a drop of `master` adds to the first page.
fn dropped(s: &mut Session, master: &str) -> Vec<String> {
    let before: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(s, "shape.drop", json!({"master": master, "page": 1, "x": 5.0, "y": 5.0}));
    assert_eq!(check_session(s), Ok(()));
    let new: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| !before.contains(id)).collect();
    let mut found = Vec::new();
    for id in new {
        let name = master_of(s, id);
        if !found.contains(&name) {
            found.push(name);
        }
    }
    found.sort();
    found
}

/// Catches a drop that goes by the `BaseID` alone, one that asks for the very `UniqueID` and so brings a second master after each new version, and one that takes the first of two though it was changed.
#[test]
fn a_built_in_master_is_found_by_its_base_id_while_nobody_changed_it() {
    for held in [Some(UNCHANGED), None] {
        let (mut s, _) = with_rectangle(held);
        drop_shape(&mut s, "rectangle", 5.0, 5.0);
        assert_eq!(names(&s), ["Rectangle"], "{held:?}");
    }
    for held in [CHANGED, CHANGED_ELSEWHERE] {
        let (mut s, first) = with_rectangle(Some(held));
        let second = drop_shape(&mut s, "rectangle", 5.0, 5.0);
        assert_eq!(names(&s), ["Rectangle", "Rectangle.1"], "{held}");
        assert_eq!((master_of(&s, first).as_str(), master_of(&s, second).as_str()), ("Rectangle", "Rectangle.1"), "{held}");
        // The one that came is the unchanged one of the two, so it is found from now on.
        rewrite_master(&mut s, 1, |m| set_unique(m, Some(UNCHANGED)));
        let third = drop_shape(&mut s, "rectangle", 5.0, 3.0);
        assert_eq!((master_of(&s, third).as_str(), names(&s).len()), ("Rectangle.1", 2), "{held}");
    }
}

/// The whole of it by commands. Catches a changed built-in master that the next drop goes on taking.
#[test]
fn a_built_in_master_edited_in_the_drawing_stays_and_a_drop_brings_the_stencils() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    paint(&mut s, 0, GREEN);
    let second = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    assert_eq!((master_of(&s, first).as_str(), master_of(&s, second).as_str()), ("Rectangle", "Rectangle.1"));
    assert_eq!(look(&s, first), "green");
    drop_shape(&mut s, "rectangle", 5.0, 3.0);
    assert_eq!(names(&s).len(), 2, "a further drop adds none");
    // With the box Match master by name on drop ticked, the drawing's own is the one to take, whatever its ids.
    run(&mut s, "master.properties", json!({"master": "Rectangle", "match_by_name": true}));
    for base in [None, Some(OTHER_BASE)] {
        if let Some(base) = base {
            rewrite_master(&mut s, 0, |m| set_base(m, base));
        }
        let next = drop_shape(&mut s, "rectangle", 5.0, 1.0);
        assert_eq!((look(&s, next), names(&s).len()), ("green", 2), "{base:?}");
    }
}

/// AutoConnect, Change Shape and a connector drawn with a stencil's master are a person's choice of a master, as a drop is. Catches one of them that goes on by the `BaseID`.
#[test]
fn autoconnect_change_shape_and_a_drawn_connector_bring_the_stencils_master_too() {
    let (mut s, first) = with_rectangle(Some(CHANGED));
    run(&mut s, "connector.autoconnect", json!({"from": first, "direction": "right", "master": "rectangle"}));
    assert_eq!(names(&s).iter().filter(|name| name.starts_with("Rectangle")).count(), 2, "AutoConnect: {:?}", names(&s));

    let (mut s, _) = with_rectangle(Some(CHANGED));
    let ellipse = drop_shape(&mut s, "ellipse", 5.0, 5.0);
    let answer = run(&mut s, "shape.change", json!({"ids": [ellipse], "master": "rectangle"}));
    assert_eq!(names(&s), ["Rectangle", "Ellipse", "Rectangle.1"], "Change Shape: {answer}");

    let mut s = blank_session();
    let line = json!({"from": {"x": 1.0, "y": 1.0}, "to": {"x": 3.0, "y": 1.0}, "stencil": "uml-class", "master": "uml-class.association"});
    run(&mut s, "connector.add", line.clone());
    let at = names(&s).iter().position(|name| name == "Association").expect("an Association");
    rewrite_master(&mut s, at, |m| set_unique(m, Some(CHANGED)));
    run(&mut s, "connector.add", line);
    assert_eq!(names(&s).iter().filter(|name| name.starts_with("Association")).count(), 2, "a drawn connector: {:?}", names(&s));
}

/// Catches a file's master that is matched as a built-in one, since it has the same `BaseID`.
#[test]
fn a_master_of_a_copy_of_a_built_in_stencil_goes_by_its_unique_id() {
    let dir = Dir::new();
    let path = dir.path("copy.vssx");
    let mut maker = blank_session();
    run(&mut maker, "stencil.save_as", json!({"stencil": "basic", "path": path}));
    let (mut s, _) = with_rectangle(Some(UNCHANGED));
    let base = doc(&s).masters.get(0).unwrap().raw.get("BaseID").unwrap().to_owned();
    let stencil = open(&mut s, &path)["id"].clone();
    // The copy has the metric or the US master of the name: the drawing's is given the `BaseID` of the one in the file.
    let probe = {
        let mut other = blank_session();
        let stencil = open(&mut other, &path)["id"].clone();
        run(&mut other, "shape.drop", json!({"master": "Rectangle", "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0}));
        doc(&other).masters.get(0).unwrap().raw.get("BaseID").unwrap().to_owned()
    };
    assert!(base.starts_with("{D1AC") && probe.starts_with("{D1AC"), "{base} {probe}");
    rewrite_master(&mut s, 0, |m| set_base(m, &probe));
    for _ in 0..2 {
        run(&mut s, "shape.drop", json!({"master": "Rectangle", "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0}));
        assert_eq!(names(&s), ["Rectangle", "Rectangle.2"]);
    }
}

/// Catches a paste that gives the shapes the look of the target's changed master, and one that brings a second master of an unchanged pair.
#[test]
fn a_paste_takes_the_targets_master_only_where_nobody_changed_either() {
    for (theirs, ours, expected) in [
        (UNCHANGED, "{87654321-9ABC-4DEF-8000-000000000001}", vec!["Rectangle"]),
        (CHANGED, "{87654321-9ABC-4DEF-8000-000000000001}", vec!["Rectangle", "Rectangle.2"]),
        (UNCHANGED, "{87654321-9ABC-8DEF-8000-000000000001}", vec!["Rectangle", "Rectangle.2"]),
        (CHANGED_ELSEWHERE, UNCHANGED, vec!["Rectangle", "Rectangle.2"]),
        (UNCHANGED, CHANGED_ELSEWHERE, vec!["Rectangle", "Rectangle.2"]),
        (CHANGED, CHANGED, vec!["Rectangle"]),
    ] {
        let (mut source, id) = with_rectangle(Some(theirs));
        run(&mut source, "edit.copy", json!({"ids": [id]}));
        let (mut target, _) = with_rectangle(Some(ours));
        let bytes = fragment_of(&source);
        paste_from(&mut target, &bytes);
        paste_from(&mut target, &bytes);
        assert_eq!(names(&target), expected, "{theirs} into {ours}");
        assert_eq!(check_session(&target), Ok(()));
    }
}

/// The colours a person gave each of two drawings' own Rectangles. Catches a paste that repaints the shapes.
#[test]
fn a_shape_pasted_beside_a_changed_master_of_its_name_keeps_its_look() {
    let painted = |colour: &str| {
        let mut s = blank_session();
        let id = drop_shape(&mut s, "rectangle", 2.0, 8.0);
        paint(&mut s, 0, colour);
        (s, id)
    };
    let (mut source, id) = painted(GREEN);
    run(&mut source, "edit.copy", json!({"ids": [id]}));
    let (mut target, own) = painted(BLUE);
    let answer = paste_from(&mut target, &fragment_of(&source));
    let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!((look(&target, own), look(&target, pasted)), ("blue", "green"));
    assert_eq!(names(&target), ["Rectangle", "Rectangle.2"]);
}

/// Only the dropped master is judged: the items a list makes are of the drawing's own masters. Catches a second Member, or a Class that stays the changed one.
#[test]
fn the_items_of_a_dropped_list_are_the_drawings_own_changed_or_not() {
    let class = || {
        let mut s = blank_session();
        assert_eq!(dropped(&mut s, "uml-class.class"), ["Class", "Member", "Separator"]);
        let at = |s: &Session, name: &str| names(s).iter().position(|held| held == name).unwrap();
        let (class, member) = (at(&s, "Class"), at(&s, "Member"));
        (s, class, member)
    };
    let three = ["Class", "Member", "Separator"];

    let (mut s, at, _) = class();
    paint(&mut s, at, GREEN);
    assert_eq!(dropped(&mut s, "uml-class.class"), ["Class.1", "Member", "Separator"], "the Class changed");
    assert_eq!(names(&s).len(), 4);

    let (mut s, _, member) = class();
    paint(&mut s, member, GREEN);
    assert_eq!(dropped(&mut s, "uml-class.class"), three, "the Member changed");
    assert_eq!(names(&s).len(), 3);
    assert_eq!(used(&s).len(), 3);

    let (mut s, at, member) = class();
    paint(&mut s, at, GREEN);
    paint(&mut s, member, GREEN);
    for _ in 0..2 {
        assert_eq!(dropped(&mut s, "uml-class.class"), ["Class.1", "Member", "Separator"], "both changed");
        assert_eq!(names(&s).len(), 4);
    }
}

/// A line end is brought in by the command that names it. Catches one that is judged as a drop is, and a line that has the end nobody changed.
#[test]
fn a_changed_line_end_is_the_one_the_next_line_gets() {
    let mut s = blank_session();
    let line = |s: &mut Session, y: f64| {
        let id = id_of(&run(s, "connector.add", json!({"from": {"x": 1.0, "y": y}, "to": {"x": 4.0, "y": y}})));
        run(s, "shape.format", json!({"ids": [id], "end_marker": "reed-spear"}));
        let d = doc(s);
        let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        shape.sheet.cell("EndArrow").and_then(|cell| cell.formula.text().map(str::to_owned)).expect("a named end")
    };
    let first = line(&mut s, 2.0);
    let count = names(&s).len();
    let at = doc(&s).masters.iter().position(|m| m.pattern_flags.is_some()).expect("the end's master");
    let master = doc(&s).masters.get(at).unwrap();
    let (id, shape) = (master.id, master.shapes.get(0).unwrap().id);
    let before = unique(&s, at);
    run(&mut s, "sheet.set_cell", json!({"master": id, "id": shape, "cell": "LineWeight", "formula": "5 pt"}));
    assert_ne!(groups(&unique(&s, at)), groups(&before), "its ShapeSheet was changed by hand");
    let second = line(&mut s, 3.0);
    assert_eq!((second, names(&s).len()), (first, count));
}

/// A drawing that 0.3.0 saved (`dropped-by-0.3.0.diacraft`, made by that program from `dropped-by-0.3.0-steps.jsonl`): a Rectangle, a UML Class, a Note and an Association, whose masters have
/// another `BaseID` now, and the Member and the Separator of the Class, which have the `BaseID` of then and another `UniqueID`. Catches a second Member after an update of the app, and a redrawn master
/// that is taken for the one of then.
#[test]
fn a_drawing_of_an_earlier_version_gets_a_second_master_only_where_the_base_id_is_another() {
    let dir = FileDir::new();
    let mut s = opened(&dir.write("old.diacraft", DRAWING));
    let of_then = ["Rectangle", "Class", "Member", "Separator", "Note", "Association"];
    assert_eq!(names(&s), of_then);
    let held: Vec<String> = (0..of_then.len()).map(|at| unique(&s, at)).collect();
    assert!(held.iter().all(|guid| digit(guid, 2) == '4'), "{held:?}");
    for (master, expected) in [
        ("uml-class.note", vec!["Note.1"]),
        ("uml-class.association", vec!["Association.1"]),
        ("rectangle", vec!["Rectangle.1"]),
        ("uml-class.class", vec!["Class.1", "Member", "Separator"]),
    ] {
        for round in 0..2 {
            assert_eq!(dropped(&mut s, master), expected, "{master}, round {round}");
        }
    }
    let mut all = of_then.map(str::to_owned).to_vec();
    all.extend(["Note.1", "Association.1", "Rectangle.1", "Class.1"].map(str::to_owned));
    assert_eq!(names(&s), all);
    assert_eq!((0..of_then.len()).map(|at| unique(&s, at)).collect::<Vec<_>>(), held, "a master the drawing holds keeps its ids");
}

/// Makes a master of the drawing named `name`, made of one rectangle, and ticks Match master by name on drop.
fn own_master(s: &mut Session, name: &str) -> u32 {
    let sample = drop_shape(s, "rectangle", 2.0, 2.0);
    let made = run(s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [sample], "name": name}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(s, "master.properties", json!({"master": name, "match_by_name": true}));
    id
}

#[test]
fn a_master_matched_by_name_is_dropped_in_place_of_a_special_master() {
    let cases = [("Pool", "bpmn.pool", false), ("Lane", "bpmn.lane", true), ("Equipment list", "pe-annotations.equipment-list", false)];
    for (name, builtin, with_pool) in cases {
        let mut s = blank_session();
        if with_pool {
            drop_shape(&mut s, "bpmn.pool", 6.0, 5.0);
        }
        let own = own_master(&mut s, name);
        let answer = run(&mut s, "shape.drop", json!({"master": builtin, "page": 1, "x": 6.0, "y": 5.0}));
        assert_eq!(answer["master"], json!(own), "{builtin}: the answer names the drawing's master");
        let dropped = id_of(&answer);
        let d = doc(&s);
        let at = d.find_shape(Owner::Page(1), dropped).unwrap_or_else(|| panic!("{builtin}: no shape {dropped} was dropped"));
        assert_eq!(d.shape(&at).and_then(|shape| shape.master), Some(own), "{builtin}: the shape dropped names the drawing's master");
        assert_eq!(check_session(&s), Ok(()), "{builtin}");
    }
}

//! Protect Document in a drawing that has an OpenDocument file already: each box, and all of them, put on, taken off and put on again, with a save into the file after each step. DiaCraft's own data in
//! the file carries the boxes with the rest of the settings. In a drawing made from a built-in template too, and there the print header and footer with them: the file holds them and none of the
//! template's own package data.

use std::sync::Arc;

use diacraft_doc::{Document, Format, Placed, RawAttrs, RawElement, RawNode};
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_file::{assert_saves_again_as_no_edit, four, save};
use crate::support::native_common::opened_itself;
use crate::support::odg_build::{DRAWING, Dir};
use crate::{blank_session, run};

const BOXES: [&str; 5] = ["styles", "shapes", "preview", "backgrounds", "masters"];

/// Every box but Preview, which is a cell of the drawing and has no place in a flat file.
const SETTINGS: [&str; 4] = ["styles", "shapes", "backgrounds", "masters"];

/// A drawing made from a blank template, and one from a template that puts shapes and a background page on the sheet.
const TEMPLATES: [&str; 2] = ["blank_drawing", "c4_diagram"];

fn protect(s: &mut Session, boxes: &[&str], on: bool) {
    let params = boxes.iter().map(|name| ((*name).to_owned(), json!(on))).collect();
    let answer = run(s, "document.protect", Value::Object(params));
    assert_eq!(answer["changed"], true, "{boxes:?} {on}: {answer}");
}

fn boxes_on(s: &mut Session) -> Vec<&'static str> {
    let answer = run(s, "document.protection", json!({}));
    BOXES.into_iter().filter(|name| answer[name] == true).collect()
}

/// The page's shapes and the settings of the drawing, which no box is to change.
fn drawn(doc: &Document) -> (usize, usize, usize) {
    (doc.pages.iter().map(|page| page.shapes.len()).sum(), doc.styles.len(), doc.masters.len())
}

/// Puts `boxes` on, takes them off and puts them on again. After each step the drawing is saved into its file `name`, and the file opened again holds the same boxes and the same drawing.
#[track_caller]
fn on_off_and_on(s: &mut Session, dir: &Dir, name: &str, boxes: &[&'static str]) {
    for on in [true, false, true] {
        protect(s, boxes, on);
        let saved = save(s);
        assert_eq!((&saved["edited"], &saved["dirty"]), (&json!(true), &json!(false)), "{name} {boxes:?} {on}: {saved}");
        let mut back = opened_itself(&dir.path(name));
        let wanted = if on { boxes.to_vec() } else { Vec::new() };
        assert_eq!((boxes_on(s), boxes_on(&mut back)), (wanted.clone(), wanted), "{name} {boxes:?} {on}");
        assert_eq!(drawn(back.document().unwrap()), drawn(s.document().unwrap()), "{name} {boxes:?} {on}");
        assert_saves_again_as_no_edit(dir, s, name);
        // A copy of the file, opened and saved with no edit, is the bytes it was.
        let (written, copy) = (dir.read(name), format!("copy-{name}"));
        assert_eq!(save(&mut opened_itself(&dir.write(&copy, &written)))["edited"], false, "{name} {boxes:?} {on}: opened again");
        assert!(dir.read(&copy) == written, "{name} {boxes:?} {on}: opened again");
    }
}

/// A drawing of one rectangle and one shape of a stencil, saved under `name`.
fn saved(dir: &Dir, name: &str) -> Session {
    saved_from(blank_session(), dir, name)
}

/// [`saved`], drawn in `s`.
fn saved_from(mut s: Session, dir: &Dir, name: &str) -> Session {
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}));
    run(&mut s, "shape.drop", json!({"master": "timeline.block-timeline", "page": 1, "x": 5.0, "y": 4.0}));
    run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
    s
}

#[test]
fn each_box_and_all_of_them_are_saved_into_a_package() {
    for name in ["plan.odg", "plan.otg"] {
        for boxes in BOXES.iter().map(std::slice::from_ref).chain([&BOXES[..]]) {
            let dir = Dir::new();
            let mut s = saved(&dir, name);
            on_off_and_on(&mut s, &dir, name, boxes);
            // And in the drawing opened from the file, which has the boxes on.
            let mut s = opened_itself(&dir.path(name));
            protect(&mut s, boxes, false);
            save(&mut s);
            on_off_and_on(&mut s, &dir, name, boxes);
        }
    }
}

#[test]
fn each_box_of_the_settings_and_all_of_them_are_saved_into_a_flat_file() {
    for boxes in SETTINGS.iter().map(std::slice::from_ref).chain([&SETTINGS[..]]) {
        let dir = Dir::new();
        let mut s = opened_itself(&dir.write("plan.fodg", four().flat_xml(DRAWING).as_bytes()));
        on_off_and_on(&mut s, &dir, "plan.fodg", boxes);
    }
}

/// The step taken back leaves no box and no settings, in the file too.
#[test]
fn a_box_taken_back_with_undo_is_taken_out_of_the_file() {
    let dir = Dir::new();
    let mut s = saved(&dir, "plan.odg");
    let before = s.document().unwrap().passthrough.clone();
    protect(&mut s, &["shapes"], true);
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    let mut back = opened_itself(&dir.path("plan.odg"));
    assert_eq!(boxes_on(&mut back), Vec::<&str>::new());
    assert_eq!((&s.document().unwrap().passthrough, &back.document().unwrap().passthrough), (&before, &before));
}

/// The settings of the drawing: the attribute `TopPage`, and each element's name and text.
fn settings_of(s: &Session) -> (Option<String>, Vec<(String, String)>) {
    let doc = s.document().unwrap();
    let held = doc.passthrough.iter().find_map(|placed| match &placed.node {
        RawNode::Element(el) if &*el.name == "DocumentSettings" => Some(el),
        _ => None,
    });
    let held = held.unwrap();
    let element = |node: &RawNode| if let RawNode::Element(el) = node { Some((el.name.to_string(), el.text().to_owned())) } else { None };
    (held.attrs.get("TopPage").map(str::to_owned), held.children.iter().filter_map(element).collect())
}

/// The settings that a file of another format gave the drawing keep their attributes, their elements and their order round a box that is changed. The words of Snap & Glue have a place of their own
/// in DiaCraft's data, so they come last once the file is opened, before a box is changed too.
#[test]
fn the_other_settings_of_the_drawing_stay_beside_a_changed_box() {
    let dir = Dir::new();
    let element = |name: &str, text: &str| {
        RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(text))] })
    };
    let mut attrs = RawAttrs::new();
    attrs.push("TopPage", "0");
    let children = vec![element("GlueSettings", "9"), element("ProtectStyles", "0"), element("ProtectShapes", "0"), element("Other", "x")];
    let settings = RawElement { name: Arc::from("DocumentSettings"), attrs, children };
    let mut s = blank_session();
    s.edit("test: the settings of a file", |doc| {
        doc.passthrough.nodes_mut().insert(0, Placed { after: 0, node: RawNode::Element(settings) });
        Ok(())
    })
    .unwrap();
    saved_from(s, &dir, "other.odg");
    let mut s = opened_itself(&dir.path("other.odg"));
    let before = settings_of(&s);
    on_off_and_on(&mut s, &dir, "other.odg", &["shapes", "masters"]);
    let pairs = |texts: &[(&str, &str)]| texts.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect::<Vec<_>>();
    let after = [("ProtectStyles", "0"), ("ProtectShapes", "1"), ("Other", "x"), ("ProtectMasters", "1"), ("GlueSettings", "9")];
    assert_eq!(before, (Some("0".to_owned()), pairs(&[("ProtectStyles", "0"), ("ProtectShapes", "0"), ("Other", "x"), ("GlueSettings", "9")])));
    assert_eq!(settings_of(&opened_itself(&dir.path("other.odg"))), (Some("0".to_owned()), pairs(&after)));
}

/// A drawing made from the built-in template `id`, with the shapes of [`saved`] on it.
fn started_from(id: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": id }));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}));
    s
}

/// Saves the drawing into its file `name`; the file opened again holds the boxes `wanted` and the header `left`, and none of a template's package data.
#[track_caller]
fn saves_with(s: &mut Session, dir: &Dir, name: &str, wanted: &[&str], left: &str) {
    assert_eq!(save(s)["dirty"], false, "{name}");
    let mut back = opened_itself(&dir.path(name));
    assert_eq!((boxes_on(s), boxes_on(&mut back)), (wanted.to_vec(), wanted.to_vec()), "{name}");
    let (held, read) = (s.document().unwrap(), back.document().unwrap());
    assert_eq!(read.print_header_footer(), held.print_header_footer(), "{name}");
    assert_eq!(read.print_header_footer().text[0][0], left, "{name}");
    assert_eq!((drawn(read), read.snap_words()), (drawn(held), held.snap_words()), "{name}");
    let packages = (read.parts.iter().any(|part| part.format == Format::Vsdx), read.vsdx.as_deref().is_some_and(|held| !held.rels.is_empty()));
    assert_eq!((packages, read.passthrough_but_carried_settings().len()), ((false, false), 0), "{name}: the template's package data");
    assert_saves_again_as_no_edit(dir, s, name);
}

/// Protects the drawing `s`, which has the file `name`, box by box, and gives it a header, with a save after each step.
#[track_caller]
fn protected_step_by_step(s: &mut Session, dir: &Dir, name: &str) {
    protect(s, &["shapes", "styles"], true);
    saves_with(s, dir, name, &["styles", "shapes"], "");
    protect(s, &["backgrounds"], true);
    saves_with(s, dir, name, &["styles", "shapes", "backgrounds"], "");
    run(s, "file.set_print_header_footer", json!({"header_left": "Plan", "header_margin": 0.5}));
    saves_with(s, dir, name, &["styles", "shapes", "backgrounds"], "Plan");
    protect(s, &["shapes"], false);
    saves_with(s, dir, name, &["styles", "backgrounds"], "Plan");
}

#[test]
fn a_drawing_made_from_a_template_is_protected_after_its_first_save() {
    for id in TEMPLATES {
        let dir = Dir::new();
        let mut s = started_from(id);
        run(&mut s, "file.save_as", json!({"path": dir.path("plan.odg")}));
        protected_step_by_step(&mut s, &dir, "plan.odg");
        // Every step taken back leaves the drawing without a box and without a header, in the file too.
        for _ in 0..4 {
            run(&mut s, "edit.undo", json!({}));
        }
        saves_with(&mut s, &dir, "plan.odg", &[], "");
        on_off_and_on(&mut s, &dir, "plan.odg", &BOXES);
    }
}

#[test]
fn a_drawing_made_from_a_template_is_protected_before_its_first_save() {
    for id in TEMPLATES {
        let dir = Dir::new();
        let mut s = started_from(id);
        protect(&mut s, &["masters"], true);
        run(&mut s, "file.set_print_header_footer", json!({"header_left": "Draft"}));
        run(&mut s, "file.save_as", json!({"path": dir.path("plan.odg")}));
        saves_with(&mut s, &dir, "plan.odg", &["masters"], "Draft");
        protect(&mut s, &["masters"], false);
        run(&mut s, "file.set_print_header_footer", json!({"header_left": ""}));
        saves_with(&mut s, &dir, "plan.odg", &[], "");
        protected_step_by_step(&mut s, &dir, "plan.odg");
    }
}

/// A `.diacraft` file keeps the template's package data, so the drawing opened from one and saved as an `.odg` stands where a new one does.
#[test]
fn a_drawing_made_from_a_template_is_protected_after_a_way_through_our_own_format() {
    for id in TEMPLATES {
        let dir = Dir::new();
        run(&mut started_from(id), "file.save_as", json!({"path": dir.path("plan.diacraft")}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": dir.path("plan.diacraft")}));
        run(&mut s, "file.save_as", json!({"path": dir.path("plan.odg")}));
        protected_step_by_step(&mut s, &dir, "plan.odg");
    }
}
